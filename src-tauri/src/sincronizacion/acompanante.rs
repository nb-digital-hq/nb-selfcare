//! Lo que el teléfono lleva consigo sin que sea historial compartido: la lista de la
//! compra, para marcarla en la tienda, y las rutinas, para hacerlas en cualquier sitio.
//!
//! El escritorio planifica y calcula; el teléfono enseña y marca. Por eso no son entidades
//! del diario de sincronización: se entregan enteras cada vez y lo único que vuelve son
//! las casillas marcadas.
use crate::cocina::{self, CategoriaCompra, TresIdiomas};
use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::{fechas, planificador, rutinas};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION: u32 = 1;
const MAX_MARCAS: usize = 400;

/// Una casilla que el teléfono marcó o desmarcó.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Marca {
    pub semana: String,
    pub clave: String,
    pub comprado: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Peticion {
    pub version: u32,
    pub marcas: Vec<Marca>,
}

/// Un producto con su nombre en los tres idiomas: el teléfono puede hablar otro.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Producto {
    pub clave: String,
    pub nombre: TresIdiomas,
    pub categoria: CategoriaCompra,
    pub gramos: f64,
    pub unidades: Option<u32>,
    pub liquido: bool,
    pub comprado: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compra {
    pub semana: String,
    pub productos: Vec<Producto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EjercicioCompartido {
    pub nombre: TresIdiomas,
    pub por_tiempo: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RutinaCompartida {
    pub id: i64,
    pub nombre: String,
    pub bloques: Vec<rutinas::Bloque>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Respuesta {
    pub version: u32,
    /// Casillas que cambiaron algo en este equipo.
    pub aplicadas: u32,
    pub compras: Vec<Compra>,
    pub rutinas: Vec<RutinaCompartida>,
    /// Los ejercicios que usan esas rutinas, una vez cada uno.
    pub ejercicios: BTreeMap<String, EjercicioCompartido>,
}

/// La compra de la semana de `hoy` y de la siguiente. Una semana sin plan no viaja.
fn compras(db: &BaseDeDatos, hoy: chrono::NaiveDate) -> ScResult<Vec<Compra>> {
    let lunes = planificador::lunes_de(Some(&fechas::clave(hoy)))?;
    let mut salida = Vec::with_capacity(2);
    for lunes in [lunes, fechas::mas_dias(lunes, 7)] {
        let lista = planificador::lista_con(db, lunes, None)?;
        let productos: Vec<Producto> = lista
            .productos
            .into_iter()
            .filter(|p| !p.en_despensa)
            .map(|p| Producto {
                nombre: cocina::tres_nombres_en_tienda(&p.clave),
                categoria: p.categoria,
                gramos: p.gramos,
                unidades: p.unidades,
                liquido: p.liquido,
                comprado: p.comprado,
                clave: p.clave,
            })
            .collect();
        if !productos.is_empty() {
            salida.push(Compra {
                semana: lista.semana,
                productos,
            });
        }
    }
    Ok(salida)
}

/// Aplica las casillas del teléfono y devuelve lo que debe enseñar.
///
/// Una casilla de algo que ya no está en la lista se ignora: el plan pudo cambiar
/// mientras la persona compraba.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con otra versión o demasiadas casillas; los de almacenamiento.
pub fn atender(db: &BaseDeDatos, peticion: &Peticion) -> ScResult<Respuesta> {
    if peticion.version != VERSION || peticion.marcas.len() > MAX_MARCAS {
        return Err(ScError::InvalidInput);
    }
    let hoy = fechas::hoy();
    let mut listas = compras(db, hoy)?;
    let mut aplicadas = 0;
    for m in &peticion.marcas {
        let producto = listas
            .iter_mut()
            .find(|l| l.semana == m.semana)
            .and_then(|l| l.productos.iter_mut().find(|p| p.clave == m.clave));
        if let Some(p) = producto.filter(|p| p.comprado != m.comprado) {
            planificador::marcar_comprado(db, &m.semana, &m.clave, m.comprado)?;
            p.comprado = m.comprado;
            aplicadas += 1;
        }
    }
    let mut ejercicios = BTreeMap::new();
    let mut compartidas = Vec::new();
    for r in rutinas::rutinas(db)? {
        for b in &r.bloques {
            if !ejercicios.contains_key(&b.bloque.ejercicio) {
                let (nombre, por_tiempo) = rutinas::tres_nombres(&b.bloque.ejercicio)?;
                ejercicios.insert(
                    b.bloque.ejercicio.clone(),
                    EjercicioCompartido { nombre, por_tiempo },
                );
            }
        }
        compartidas.push(RutinaCompartida {
            id: r.id,
            nombre: r.nombre,
            bloques: r.bloques.into_iter().map(|b| b.bloque).collect(),
        });
    }
    Ok(Respuesta {
        version: VERSION,
        aplicadas,
        compras: listas,
        rutinas: compartidas,
        ejercicios,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    fn sin_marcas() -> Peticion {
        Peticion {
            version: VERSION,
            marcas: Vec::new(),
        }
    }

    #[test]
    fn el_telefono_recibe_la_compra_en_tres_idiomas_y_sus_casillas_vuelven() {
        let db = base_con_perfil();
        let hoy = fechas::clave(fechas::hoy());
        planificador::poner(&db, &hoy, "lunch", "pollo_arroz_brocoli", 2.0).unwrap();
        cocina::marcar(&db, "Garlic", true).unwrap();
        let r = atender(&db, &sin_marcas()).unwrap();
        assert_eq!(r.compras.len(), 1, "la semana siguiente no tiene plan");
        let semana = r.compras[0].semana.clone();
        let arroz = r.compras[0]
            .productos
            .iter()
            .find(|p| p.clave == "Cooked white rice")
            .unwrap();
        assert_eq!(arroz.nombre.es, "Arroz blanco");
        assert_ne!(arroz.nombre.en, arroz.nombre.es);
        assert!(!arroz.comprado);
        assert!(
            r.compras[0].productos.iter().all(|p| p.clave != "Garlic"),
            "lo que hay en casa no se compra"
        );

        let marca = |clave: &str, comprado| Marca {
            semana: semana.clone(),
            clave: clave.to_owned(),
            comprado,
        };
        let r = atender(
            &db,
            &Peticion {
                version: VERSION,
                marcas: vec![
                    marca("Cooked white rice", true),
                    marca("Cooked white rice", true),
                    marca("no existe", true),
                ],
            },
        )
        .unwrap();
        assert_eq!(
            r.aplicadas, 1,
            "repetir no cambia nada y lo ajeno se ignora"
        );
        let lunes = planificador::lunes_de(Some(&hoy)).unwrap();
        let l = planificador::lista_con(&db, lunes, None).unwrap();
        assert!(
            l.productos
                .iter()
                .find(|p| p.clave == "Cooked white rice")
                .unwrap()
                .comprado
        );
    }

    #[test]
    fn las_rutinas_viajan_con_sus_ejercicios_una_vez() {
        let db = base_con_perfil();
        let bloque = |dia| rutinas::Bloque {
            ejercicio: "Plank".into(),
            dia,
            series: 2,
            repeticiones: 30,
            descanso_s: 45,
        };
        rutinas::guardar(&db, None, "En casa", "casa", &[bloque(1), bloque(3)]).unwrap();
        let r = atender(&db, &sin_marcas()).unwrap();
        assert_eq!(r.rutinas.len(), 1);
        assert_eq!(r.rutinas[0].bloques.len(), 2);
        assert_eq!(r.ejercicios.len(), 1);
        assert!(r.ejercicios["Plank"].por_tiempo);
    }

    #[test]
    fn otra_version_o_un_aluvion_de_casillas_se_rechaza() {
        let db = base_con_perfil();
        let mala = Peticion {
            version: 2,
            marcas: Vec::new(),
        };
        assert_eq!(atender(&db, &mala).err(), Some(ScError::InvalidInput));
        let muchas = Peticion {
            version: VERSION,
            marcas: (0..=MAX_MARCAS)
                .map(|i| Marca {
                    semana: "2026-03-02".into(),
                    clave: i.to_string(),
                    comprado: true,
                })
                .collect(),
        };
        assert_eq!(atender(&db, &muchas).err(), Some(ScError::InvalidInput));
    }
}
