//! El planificador semanal de comidas y la lista de la compra.
//!
//! El plan se guarda en `esc_plan_comidas` (local del escritorio). La lista se
//! deriva del plan cada vez que se pide: suma los gramos de cada ingrediente de
//! todas las recetas de la semana, descuenta lo marcado en la despensa y estima
//! el costo con el precio por kilo que la persona haya anotado. Donde no anotó
//! ninguno, usa el que publica NB Capital en su puente de solo lectura
//! ([`crate::precios_capital`]), si existe: el anotado siempre manda.

use std::collections::BTreeMap;

use chrono::Datelike;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use crate::cocina::{self, CategoriaCompra};
use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::{fechas, formulas};

const MOMENTOS: [&str; 4] = ["breakfast", "lunch", "dinner", "snack"];

/// Una comida planificada.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ComidaPlan {
    pub momento: String,
    pub receta: String,
    pub nombre: String,
    pub raciones: f64,
    pub kcal: f64,
    pub proteina: f64,
}

/// Un día del plan.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct DiaPlan {
    pub dia: String,
    pub comidas: Vec<ComidaPlan>,
    pub kcal: f64,
}

/// El lunes de la semana de `dia`, o de la actual si no se da.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si la fecha no es `YYYY-MM-DD`.
pub fn lunes_de(dia: Option<&str>) -> ScResult<chrono::NaiveDate> {
    let d = match dia {
        Some(d) => fechas::de_clave(d).ok_or(ScError::InvalidInput)?,
        None => fechas::hoy(),
    };
    Ok(fechas::mas_dias(
        d,
        -i64::from(d.weekday().num_days_from_monday()),
    ))
}

fn semana(lunes: chrono::NaiveDate) -> Vec<String> {
    (0..7)
        .map(|n| fechas::clave(fechas::mas_dias(lunes, n)))
        .collect()
}

/// El plan de la semana que empieza en `lunes`.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn plan(db: &BaseDeDatos, lunes: chrono::NaiveDate) -> ScResult<Vec<DiaPlan>> {
    let dias = semana(lunes);
    let conn = db.conexion()?;
    let mut st = conn
        .prepare(
            "SELECT fecha, momento, receta, raciones FROM esc_plan_comidas
             WHERE fecha >= ?1 AND fecha <= ?2",
        )
        .map_err(fallo)?;
    let filas: Vec<(String, String, String, f64)> = st
        .query_map(params![dias[0], dias[6]], |f| {
            Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?))
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    Ok(dias
        .into_iter()
        .map(|dia| {
            let mut comidas: Vec<ComidaPlan> = filas
                .iter()
                .filter(|f| f.0 == dia)
                .filter_map(|(_, momento, receta, raciones)| {
                    let r = cocina::resumen(receta).ok()?;
                    Some(ComidaPlan {
                        momento: momento.clone(),
                        nombre: r.nombre,
                        kcal: formulas::fijo(r.kcal * raciones, 0),
                        proteina: formulas::fijo(r.proteina * raciones, 1),
                        receta: receta.clone(),
                        raciones: *raciones,
                    })
                })
                .collect();
            comidas.sort_by_key(|c| MOMENTOS.iter().position(|m| *m == c.momento));
            DiaPlan {
                kcal: formulas::fijo(comidas.iter().map(|c| c.kcal).sum(), 0),
                dia,
                comidas,
            }
        })
        .collect())
}

/// Pone (o cambia) la receta de un día y momento.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con un momento, fecha o raciones fuera de rango;
/// [`ScError::NotFound`] si la receta no existe.
pub fn poner(
    db: &BaseDeDatos,
    dia: &str,
    momento: &str,
    receta: &str,
    raciones: f64,
) -> ScResult<()> {
    if !MOMENTOS.contains(&momento)
        || fechas::de_clave(dia).is_none()
        || !(0.5..=12.0).contains(&raciones)
    {
        return Err(ScError::InvalidInput);
    }
    cocina::resumen(receta)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    escribir_plan(&tx, dia, momento, receta, raciones)?;
    tx.commit().map_err(fallo)
}

fn escribir_plan(
    tx: &rusqlite::Transaction<'_>,
    dia: &str,
    momento: &str,
    receta: &str,
    raciones: f64,
) -> ScResult<()> {
    tx.execute(
        "INSERT INTO esc_plan_comidas (fecha, momento, receta, raciones) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (fecha, momento) DO UPDATE SET receta = excluded.receta, raciones = excluded.raciones",
        params![dia, momento, receta, raciones],
    )
    .map_err(fallo)?;
    Ok(())
}

/// Quita la comida planificada de un día y momento.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn quitar(db: &BaseDeDatos, dia: &str, momento: &str) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "DELETE FROM esc_plan_comidas WHERE fecha = ?1 AND momento = ?2",
        [dia, momento],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

/// Rellena los huecos de desayuno, comida y cena de la semana con el menú
/// sugerido. No toca lo que ya está planificado. Devuelve cuántos puso.
///
/// # Errors
///
/// [`ScError::NotFound`] sin perfil.
pub fn rellenar(db: &BaseDeDatos, lunes: chrono::NaiveDate) -> ScResult<u32> {
    let actual = plan(db, lunes)?;
    let todas = cocina::recetas(db, &cocina::FiltroRecetas::default())?;
    let metas = {
        let conn = db.conexion()?;
        crate::perfil::exigir(&conn)?;
        crate::comida::metas_del_dia(&conn, &fechas::clave(fechas::hoy()))?
    };
    // Lo que ya está en la semana cuenta para la variedad, sea del usuario o de este relleno.
    let mut usos: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for c in actual.iter().flat_map(|d| &d.comidas) {
        *usos.entry(c.receta.clone()).or_default() += 1;
    }
    // Se eligen primero y se escriben todas en una sola transacción (antes, una
    // `BEGIN IMMEDIATE` por cada una de las hasta 21 comidas).
    let mut nuevas: Vec<(String, String, String)> = Vec::new();
    for (n, dia) in actual.iter().enumerate() {
        let menu = cocina::elegir_menu_variado(
            &todas,
            metas.kcal as f64,
            metas.proteina_g,
            u64::try_from(n * 5 + 1).unwrap_or(1),
            &|id| usos.get(id).copied().unwrap_or(0),
        );
        for r in menu.iter().filter(|r| r.momento != "snack") {
            if dia.comidas.iter().any(|c| c.momento == r.momento) {
                continue;
            }
            nuevas.push((dia.dia.clone(), r.momento.clone(), r.id.clone()));
            *usos.entry(r.id.clone()).or_default() += 1;
        }
    }
    if nuevas.is_empty() {
        return Ok(0);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    for (dia, momento, receta) in &nuevas {
        escribir_plan(&tx, dia, momento, receta, 1.0)?;
    }
    tx.commit().map_err(fallo)?;
    Ok(u32::try_from(nuevas.len()).unwrap_or(u32::MAX))
}

/// Un producto de la lista de la compra.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ProductoCompra {
    pub clave: String,
    pub nombre: String,
    pub categoria: CategoriaCompra,
    /// Lo que hay que comprar para todas las recetas de la semana: en crudo, con
    /// lo que se pierde al limpiar y redondeado a lo que se vende.
    pub gramos: f64,
    /// Cuántas piezas son, si se compra por unidades («5 huevos»).
    pub unidades: Option<u32>,
    /// La cantidad es en mililitros y no en gramos.
    pub liquido: bool,
    /// Ya está en casa (marcado en la despensa).
    pub en_despensa: bool,
    pub precio_kg: Option<f64>,
    /// De dónde sale el precio: `anotado` (por la persona) o `capital` (NB Capital).
    pub origen_precio: Option<OrigenPrecio>,
    pub costo: Option<f64>,
    pub comprado: bool,
}

/// El origen del precio de un producto de la lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum OrigenPrecio {
    Anotado,
    Capital,
}

/// El costo estimado de una categoría.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CostoCategoria {
    pub categoria: CategoriaCompra,
    pub costo: f64,
}

/// La lista de la compra de una semana.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ListaCompra {
    pub semana: String,
    pub productos: Vec<ProductoCompra>,
    pub por_categoria: Vec<CostoCategoria>,
    /// Solo de lo que hay que comprar y tiene precio.
    pub total: f64,
    /// Productos sin precio anotado: el total no los cuenta.
    pub sin_precio: u32,
    /// Productos cuyo precio viene de NB Capital.
    pub de_capital: u32,
    /// Moneda de los precios de NB Capital (ISO 4217), si se usó alguno.
    pub moneda_capital: Option<String>,
}

/// Suma los gramos por ingrediente de una lista de (receta, raciones).
///
/// # Errors
///
/// [`ScError::NotFound`] si una receta no existe.
pub fn consolidar(comidas: &[(String, f64)]) -> ScResult<BTreeMap<String, f64>> {
    let mut suma: BTreeMap<String, f64> = BTreeMap::new();
    for (receta, raciones) in comidas {
        for (k, g) in cocina::gramos_para(receta, *raciones)? {
            *suma.entry(k).or_default() += g;
        }
    }
    Ok(suma)
}

/// La lista de la semana que empieza en `lunes`.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn lista(db: &BaseDeDatos, lunes: chrono::NaiveDate) -> ScResult<ListaCompra> {
    // Solo si la persona lo encendió y NB Capital está instalada (Ajustes → NB Hub).
    let capital = crate::puentes::activo(db, crate::puentes::Puente::PreciosCapital)
        .then(crate::precios_capital::leer)
        .flatten();
    lista_con(db, lunes, capital.as_deref())
}

/// [`lista`] con un índice de NB Capital concreto (o ninguno).
///
/// # Errors
///
/// Los de almacenamiento.
pub fn lista_con(
    db: &BaseDeDatos,
    lunes: chrono::NaiveDate,
    capital: Option<&crate::precios_capital::Indice>,
) -> ScResult<ListaCompra> {
    let semana_clave = fechas::clave(lunes);
    let comidas: Vec<(String, f64)> = plan(db, lunes)?
        .into_iter()
        .flat_map(|d| d.comidas.into_iter().map(|c| (c.receta, c.raciones)))
        .collect();
    let suma = consolidar(&comidas)?;
    let conn = db.conexion()?;
    let mut productos = Vec::with_capacity(suma.len());
    for (clave, gramos) in suma {
        let en_despensa: bool = conn
            .query_row(
                "SELECT 1 FROM esc_despensa WHERE ingrediente = ?1",
                [&clave],
                |_| Ok(true),
            )
            .optional()
            .map_err(fallo)?
            .unwrap_or(false);
        let anotado: Option<f64> = conn
            .query_row(
                "SELECT precio_por_unidad FROM esc_precios WHERE ingrediente = ?1",
                [&clave],
                |f| f.get(0),
            )
            .optional()
            .map_err(fallo)?;
        let (precio_kg, origen_precio) = match anotado {
            Some(p) => (Some(p), Some(OrigenPrecio::Anotado)),
            None => capital
                .and_then(|i| {
                    let nombres = cocina::nombres_de_ingrediente(&clave);
                    let refs: Vec<&str> = nombres.iter().map(String::as_str).collect();
                    crate::precios_capital::precio_de(i, &refs)
                })
                .map_or((None, None), |p| {
                    (Some(p.precio), Some(OrigenPrecio::Capital))
                }),
        };
        let comprado: bool = conn
            .query_row(
                "SELECT 1 FROM esc_compra_hecha WHERE semana = ?1 AND ingrediente = ?2",
                [&semana_clave, &clave],
                |_| Ok(true),
            )
            .optional()
            .map_err(fallo)?
            .unwrap_or(false);
        let compra = cocina::en_tienda(&clave, gramos);
        productos.push(ProductoCompra {
            categoria: cocina::categoria(&clave),
            costo: precio_kg.map(|p| formulas::fijo(p * compra.gramos / 1000.0, 2)),
            nombre: compra.nombre,
            gramos: compra.gramos,
            unidades: compra.unidades,
            liquido: compra.liquido,
            precio_kg,
            origen_precio,
            en_despensa,
            comprado,
            clave,
        });
    }
    productos.sort_by(|a, b| a.categoria.cmp(&b.categoria).then(a.nombre.cmp(&b.nombre)));
    let mut por: BTreeMap<CategoriaCompra, f64> = BTreeMap::new();
    let mut sin_precio = 0;
    for p in productos.iter().filter(|p| !p.en_despensa) {
        match p.costo {
            Some(c) => *por.entry(p.categoria).or_default() += c,
            None => sin_precio += 1,
        }
    }
    let de_capital = productos
        .iter()
        .filter(|p| p.origen_precio == Some(OrigenPrecio::Capital))
        .count();
    Ok(ListaCompra {
        de_capital: u32::try_from(de_capital).unwrap_or(u32::MAX),
        moneda_capital: (de_capital > 0)
            .then(|| capital.and_then(|i| i.moneda.clone()))
            .flatten(),
        semana: semana_clave,
        total: formulas::fijo(por.values().sum::<f64>() + 0.0, 2) + 0.0,
        por_categoria: por
            .into_iter()
            .map(|(categoria, costo)| CostoCategoria {
                categoria,
                costo: formulas::fijo(costo, 2),
            })
            .collect(),
        productos,
        sin_precio,
    })
}

/// Anota el precio por kilo de un ingrediente; `None` lo borra.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con un precio negativo o absurdo.
pub fn fijar_precio(db: &BaseDeDatos, clave: &str, precio_kg: Option<f64>) -> ScResult<()> {
    if clave.is_empty() || clave.len() > 80 {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    match precio_kg {
        Some(p) if (0.0..=1_000_000.0).contains(&p) => {
            tx.execute(
                "INSERT INTO esc_precios (ingrediente, precio_por_unidad, actualizado_en) VALUES (?1, ?2, ?3)
                 ON CONFLICT (ingrediente) DO UPDATE SET precio_por_unidad = excluded.precio_por_unidad,
                     actualizado_en = excluded.actualizado_en",
                params![clave, p, fechas::texto(fechas::ahora())],
            )
            .map_err(fallo)?;
        }
        Some(_) => return Err(ScError::InvalidInput),
        None => {
            tx.execute("DELETE FROM esc_precios WHERE ingrediente = ?1", [clave])
                .map_err(fallo)?;
        }
    }
    tx.commit().map_err(fallo)
}

/// Marca un producto de la lista de una semana como comprado o no.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn marcar_comprado(db: &BaseDeDatos, semana: &str, clave: &str, si: bool) -> ScResult<()> {
    if fechas::de_clave(semana).is_none() || clave.len() > 80 {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    if si {
        tx.execute(
            "INSERT OR IGNORE INTO esc_compra_hecha (semana, ingrediente) VALUES (?1, ?2)",
            [semana, clave],
        )
    } else {
        tx.execute(
            "DELETE FROM esc_compra_hecha WHERE semana = ?1 AND ingrediente = ?2",
            [semana, clave],
        )
    }
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

/// La lista como texto plano para llevarla al teléfono: lo que hay que comprar,
/// agrupado, con casillas que cualquier aplicación de notas entiende.
#[must_use]
pub fn como_texto(
    l: &ListaCompra,
    titulo: &str,
    nombres_categoria: &dyn Fn(CategoriaCompra) -> String,
) -> String {
    let mut salida = format!("{titulo}\n");
    let mut actual: Option<CategoriaCompra> = None;
    for p in l.productos.iter().filter(|p| !p.en_despensa) {
        if actual != Some(p.categoria) {
            salida.push_str(&format!("\n{}\n", nombres_categoria(p.categoria)));
            actual = Some(p.categoria);
        }
        let marca = if p.comprado { "[x]" } else { "[ ]" };
        let cuanto = match p.unidades {
            Some(n) => format!("× {n}"),
            None if p.liquido => format!("{} ml", p.gramos),
            None => format!("{} g", p.gramos),
        };
        salida.push_str(&format!("{marca} {} — {cuanto}\n", p.nombre));
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    #[test]
    fn la_lista_suma_ingredientes_repetidos_y_descuenta_la_despensa() {
        let db = base_con_perfil();
        let lunes = lunes_de(Some("2026-03-02")).unwrap();
        assert_eq!(fechas::clave(lunes), "2026-03-02");
        poner(&db, "2026-03-02", "lunch", "pollo_arroz_brocoli", 2.0).unwrap();
        poner(&db, "2026-03-03", "dinner", "camarones_ajo_arroz", 2.0).unwrap();
        cocina::marcar(&db, "Garlic", true).unwrap();
        fijar_precio(&db, "Cooked white rice", Some(4.0)).unwrap();
        let l = lista_con(&db, lunes, None).unwrap();
        let arroz = l
            .productos
            .iter()
            .find(|p| p.clave == "Cooked white rice")
            .unwrap();
        assert_eq!(arroz.nombre, "Arroz blanco", "se compra crudo");
        assert_eq!(arroz.gramos, 220.0, "300 g cocidos de cada receta");
        assert_eq!(arroz.costo, Some(0.88));
        let ajo = l.productos.iter().find(|p| p.clave == "Garlic").unwrap();
        assert!(ajo.en_despensa);
        assert_eq!(l.total, 0.88);
        assert!(l.sin_precio > 0);
        let texto = como_texto(&l, "Lista", &|c| format!("{c:?}"));
        assert!(texto.contains("[ ]") && !texto.contains("Garlic"));
    }

    #[test]
    fn nb_capital_llena_los_precios_que_faltan_y_el_anotado_manda() {
        let db = base_con_perfil();
        let lunes = lunes_de(Some("2026-03-02")).unwrap();
        poner(&db, "2026-03-02", "lunch", "pollo_arroz_brocoli", 2.0).unwrap();
        let indice = crate::precios_capital::interpretar(
            br#"{"esquema":1,"propietario":"nb.capital","generado":"2026-03-01T00:00:00Z","productos":[
                {"nombre":"Cooked white rice","clave":"cooked white rice","unidad":"kg","precio":5,"moneda":"COP","observado":"2026-03-01"}]}"#,
        )
        .unwrap();
        let l = lista_con(&db, lunes, Some(&indice)).unwrap();
        let arroz = l
            .productos
            .iter()
            .find(|p| p.clave == "Cooked white rice")
            .unwrap();
        assert_eq!(arroz.origen_precio, Some(OrigenPrecio::Capital));
        assert_eq!(arroz.costo, Some(0.55), "110 g crudos a 5 por kilo");
        assert_eq!(
            (l.de_capital, l.moneda_capital.as_deref()),
            (1, Some("COP"))
        );
        fijar_precio(&db, "Cooked white rice", Some(4.0)).unwrap();
        let l = lista_con(&db, lunes, Some(&indice)).unwrap();
        let arroz = l
            .productos
            .iter()
            .find(|p| p.clave == "Cooked white rice")
            .unwrap();
        assert_eq!(arroz.origen_precio, Some(OrigenPrecio::Anotado));
        assert_eq!((l.de_capital, l.moneda_capital), (0, None));
        // Sin el puente la lista funciona igual: solo con lo anotado.
        assert_eq!(lista_con(&db, lunes, None).unwrap().total, 0.44);
    }

    #[test]
    fn el_plan_rechaza_momentos_y_raciones_fuera_de_rango_y_rellena_huecos() {
        let db = base_con_perfil();
        assert_eq!(
            poner(&db, "2026-03-02", "brunch", "pollo_arroz_brocoli", 1.0),
            Err(ScError::InvalidInput)
        );
        assert_eq!(
            poner(&db, "2026-03-02", "lunch", "no_existe", 1.0),
            Err(ScError::NotFound)
        );
        let lunes = lunes_de(Some("2026-03-04")).unwrap();
        poner(&db, "2026-03-02", "lunch", "lentejas_guisadas", 1.0).unwrap();
        let puestos = rellenar(&db, lunes).unwrap();
        assert_eq!(puestos, 20, "7 días × 3 momentos menos el ya planificado");
        let p = plan(&db, lunes).unwrap();
        assert_eq!(
            p[0].comidas
                .iter()
                .find(|c| c.momento == "lunch")
                .unwrap()
                .receta,
            "lentejas_guisadas"
        );
        marcar_comprado(&db, "2026-03-02", "Garlic", true).unwrap();
        quitar(&db, "2026-03-02", "lunch").unwrap();
    }

    #[test]
    fn completar_huecos_no_repite_el_mismo_menu_toda_la_semana() {
        let db = base_con_perfil();
        let lunes = lunes_de(Some("2026-03-02")).unwrap();
        rellenar(&db, lunes).unwrap();
        let p = plan(&db, lunes).unwrap();
        for momento in ["breakfast", "lunch", "dinner"] {
            let distintas: std::collections::HashSet<&str> = p
                .iter()
                .flat_map(|d| d.comidas.iter())
                .filter(|c| c.momento == momento)
                .map(|c| c.receta.as_str())
                .collect();
            assert!(
                distintas.len() >= 3,
                "{momento}: solo {} recetas distintas en siete días",
                distintas.len()
            );
        }
    }
}
