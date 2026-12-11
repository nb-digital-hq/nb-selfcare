//! Tu carpeta médica: análisis y chequeos, preguntas para la consulta y la hoja
//! de una página que se lleva al médico.
//!
//! Los rangos son orientativos para adultos y vienen de valores de referencia
//! habituales; cada laboratorio tiene los suyos y manda el del informe. Por eso
//! la interfaz habla de «dentro», «por debajo» o «por encima» del rango
//! orientativo y nunca de «normal» ni de un diagnóstico.
//!
//! La referencia a NB Vault es solo un texto que la persona escribe (el nombre
//! con el que guardó el documento allí): no es una ruta, ni se abre, ni se
//! comprueba. Así no hace falta ningún acceso a archivos ni a otra aplicación.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::{cuidado, fechas, formulas, perfil};

/// Un marcador del catálogo: clave, unidad y rango orientativo de adultos.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Marcador {
    pub clave: &'static str,
    pub unidad: &'static str,
    pub minimo: Option<f64>,
    pub maximo: Option<f64>,
}

/// El catálogo de marcadores que se pueden anotar.
pub const MARCADORES: [Marcador; 18] = [
    m("glucosaAyunas", "mg/dL", Some(70.0), Some(99.0)),
    m("hba1c", "%", Some(4.0), Some(5.6)),
    m("colesterolTotal", "mg/dL", None, Some(200.0)),
    m("ldl", "mg/dL", None, Some(130.0)),
    m("hdl", "mg/dL", Some(40.0), None),
    m("trigliceridos", "mg/dL", None, Some(150.0)),
    m("tsh", "mUI/L", Some(0.4), Some(4.0)),
    m("vitaminaD", "ng/mL", Some(30.0), Some(100.0)),
    m("vitaminaB12", "pg/mL", Some(200.0), Some(900.0)),
    m("ferritina", "ng/mL", Some(30.0), Some(300.0)),
    m("hemoglobina", "g/dL", Some(12.0), Some(17.5)),
    m("creatinina", "mg/dL", Some(0.6), Some(1.3)),
    m("acidoUrico", "mg/dL", Some(3.5), Some(7.2)),
    m("alt", "U/L", None, Some(40.0)),
    m("ast", "U/L", None, Some(40.0)),
    m("pcr", "mg/L", None, Some(5.0)),
    m("sodio", "mmol/L", Some(135.0), Some(145.0)),
    m("potasio", "mmol/L", Some(3.5), Some(5.1)),
];

const fn m(
    clave: &'static str,
    unidad: &'static str,
    minimo: Option<f64>,
    maximo: Option<f64>,
) -> Marcador {
    Marcador {
        clave,
        unidad,
        minimo,
        maximo,
    }
}

/// Dónde cae un valor respecto del rango orientativo.
#[must_use]
pub fn posicion(clave: &str, valor: f64) -> &'static str {
    let Some(m) = MARCADORES.iter().find(|m| m.clave == clave) else {
        return "sinRango";
    };
    if m.minimo.is_some_and(|x| valor < x) {
        "debajo"
    } else if m.maximo.is_some_and(|x| valor > x) {
        "encima"
    } else {
        "dentro"
    }
}

/// Un resultado anotado.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Resultado {
    pub id: i64,
    pub dia: String,
    pub marcador: String,
    pub valor: f64,
    pub nota: Option<String>,
    pub referencia_vault: Option<String>,
    /// `dentro`, `debajo`, `encima` o `sinRango`.
    pub posicion: String,
}

/// Un resultado nuevo.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoResultado {
    pub dia: String,
    pub marcador: String,
    pub valor: f64,
    pub nota: Option<String>,
    pub referencia_vault: Option<String>,
}

/// La carpeta: el catálogo, los resultados y las preguntas pendientes.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Carpeta {
    pub marcadores: Vec<Marcador>,
    /// Del más reciente al más antiguo. Cota: 400.
    pub resultados: Vec<Resultado>,
    pub preguntas: Vec<Pregunta>,
}

/// Una pregunta para la próxima consulta.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Pregunta {
    pub id: i64,
    pub texto: String,
    pub resuelta: bool,
}

fn limpio(texto: Option<&str>, maximo: usize) -> ScResult<Option<String>> {
    match texto.map(str::trim) {
        None | Some("") => Ok(None),
        Some(t) if t.chars().count() <= maximo && !t.chars().any(char::is_control) => {
            Ok(Some(t.to_owned()))
        }
        Some(_) => Err(ScError::InvalidInput),
    }
}

/// # Errors
///
/// Los de almacenamiento.
pub fn carpeta(db: &BaseDeDatos) -> ScResult<Carpeta> {
    let mut conn = db.conexion()?;
    let tx = db::lectura_coherente(&mut conn)?;
    let resultados = {
        let mut st = tx
            .prepare(
                "SELECT id, fecha, marcador, valor, nota, referencia_vault FROM esc_analiticas
                 ORDER BY fecha DESC, id DESC LIMIT 400",
            )
            .map_err(fallo)?;
        let v = st
            .query_map([], |f| {
                let marcador: String = f.get(2)?;
                let valor: f64 = f.get(3)?;
                Ok(Resultado {
                    id: f.get(0)?,
                    dia: f.get(1)?,
                    posicion: posicion(&marcador, valor).to_owned(),
                    marcador,
                    valor,
                    nota: f.get(4)?,
                    referencia_vault: f.get(5)?,
                })
            })
            .map_err(fallo)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(fallo)?;
        v
    };
    let preguntas = {
        let mut st = tx
            .prepare(
                "SELECT id, texto, resuelta FROM esc_preguntas_consulta
                 ORDER BY resuelta, creada_en DESC LIMIT 100",
            )
            .map_err(fallo)?;
        let v = st
            .query_map([], |f| {
                Ok(Pregunta {
                    id: f.get(0)?,
                    texto: f.get(1)?,
                    resuelta: f.get(2)?,
                })
            })
            .map_err(fallo)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(fallo)?;
        v
    };
    Ok(Carpeta {
        marcadores: MARCADORES.to_vec(),
        resultados,
        preguntas,
    })
}

/// Anota un resultado.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con un marcador desconocido, una fecha futura o no
/// válida, un valor fuera de 0–100 000 o textos demasiado largos.
pub fn anotar(db: &BaseDeDatos, n: &NuevoResultado) -> ScResult<i64> {
    let dia = fechas::de_clave(&n.dia).ok_or(ScError::InvalidInput)?;
    if dia > fechas::hoy()
        || !MARCADORES.iter().any(|m| m.clave == n.marcador)
        || !(0.0..=100_000.0).contains(&n.valor)
    {
        return Err(ScError::InvalidInput);
    }
    let nota = limpio(n.nota.as_deref(), 300)?;
    let vault = limpio(n.referencia_vault.as_deref(), 120)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO esc_analiticas (fecha, marcador, valor, nota, referencia_vault) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![n.dia, n.marcador, n.valor, nota, vault],
    )
    .map_err(fallo)?;
    let id = tx.last_insert_rowid();
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// # Errors
///
/// Los de almacenamiento.
pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute("DELETE FROM esc_analiticas WHERE id = ?1", [id])
        .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

/// Anota una pregunta para la consulta.
///
/// Una pregunta idéntica que sigue pendiente no se duplica: se devuelve la que ya
/// estaba. Un doble envío o una importación repetida dejaban la misma pregunta
/// dos veces en la hoja de la consulta.
///
/// # Errors
///
/// [`ScError::InvalidInput`] vacía o de más de 300 caracteres.
pub fn preguntar(db: &BaseDeDatos, texto: &str) -> ScResult<i64> {
    let texto = limpio(Some(texto), 300)?.ok_or(ScError::InvalidInput)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let existente: Option<i64> = tx
        .query_row(
            "SELECT id FROM esc_preguntas_consulta
             WHERE resuelta = 0 AND lower(trim(texto)) = lower(?1) LIMIT 1",
            [&texto],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    if let Some(id) = existente {
        return Ok(id);
    }
    tx.execute(
        "INSERT INTO esc_preguntas_consulta (texto, creada_en) VALUES (?1, ?2)",
        params![texto, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    let id = tx.last_insert_rowid();
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// Marca una pregunta como resuelta (o la reabre), o la borra.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn pregunta_estado(db: &BaseDeDatos, id: i64, resuelta: Option<bool>) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    match resuelta {
        Some(r) => tx.execute(
            "UPDATE esc_preguntas_consulta SET resuelta = ?1 WHERE id = ?2",
            params![r, id],
        ),
        None => tx.execute("DELETE FROM esc_preguntas_consulta WHERE id = ?1", [id]),
    }
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

/// Los textos de la hoja, en el idioma de la interfaz. Vienen del webview, que
/// tiene los diccionarios: el runtime solo maqueta y pone las cifras.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TextosHoja {
    pub titulo: String,
    pub generado: String,
    pub persona: String,
    pub tratamientos: String,
    pub sin_tratamientos: String,
    pub signos: String,
    pub sin_signos: String,
    pub tendencias: String,
    pub peso: String,
    pub analisis: String,
    pub sin_analisis: String,
    pub preguntas: String,
    pub sin_preguntas: String,
    pub aviso: String,
    /// Nombre visible de cada marcador y cada tipo de signo vital, por clave.
    pub nombres: std::collections::BTreeMap<String, String>,
    /// `dentro`, `debajo`, `encima`.
    pub posiciones: std::collections::BTreeMap<String, String>,
}

fn nombre<'a>(t: &'a TextosHoja, clave: &'a str) -> &'a str {
    t.nombres.get(clave).map_or(clave, String::as_str)
}

/// La hoja de una página para la consulta médica.
///
/// # Errors
///
/// [`ScError::NotFound`] sin perfil; [`ScError::InvalidInput`] con textos
/// desmesurados.
pub fn hoja_consulta(db: &BaseDeDatos, t: &TextosHoja) -> ScResult<Vec<u8>> {
    if t.nombres.len() > 80 || serde_json::to_string(t).map_or(0, |s| s.len()) > 20_000 {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::lectura_coherente(&mut conn)?;
    let ficha = perfil::exigir(&tx)?;
    let tratamientos: Vec<cuidado::Tratamiento> = cuidado::tratamientos(&tx)?
        .into_iter()
        .filter(|x| x.activo)
        .collect();
    let lecturas = cuidado::lecturas(&tx)?;
    let pesos: Vec<(String, f64)> = {
        let mut st = tx
            .prepare(
                "SELECT date_key, trend_weight_kg FROM body_measurements
                 WHERE source != 'manual_navy_tape' AND date_key >= ?1 ORDER BY measured_at",
            )
            .map_err(fallo)?;
        let desde = fechas::clave(fechas::mas_dias(fechas::hoy(), -90));
        let v = st
            .query_map([desde], |f| Ok((f.get(0)?, f.get(1)?)))
            .map_err(fallo)?
            .collect::<Result<_, _>>()
            .map_err(fallo)?;
        v
    };
    drop(tx);
    let c = carpeta(db)?;

    let mut d = crate::pdf::Documento::nuevo();
    d.titulo(&t.titulo).subtitulo(&format!(
        "{} · {} · {} {}",
        t.generado,
        fechas::clave(fechas::hoy()),
        t.persona,
        ficha.perfil.edad
    ));

    d.seccion(&t.tratamientos);
    if tratamientos.is_empty() {
        d.texto(&t.sin_tratamientos);
    }
    for x in tratamientos.iter().take(12) {
        let horas: Vec<String> = x
            .horas
            .iter()
            .map(|m| format!("{:02}:{:02}", m / 60, m % 60))
            .collect();
        d.fila(&x.nombre, &format!("{} · {}", x.dosis, horas.join(", ")));
    }

    d.seccion(&t.signos);
    let mut vistos = std::collections::BTreeSet::new();
    for l in lecturas
        .iter()
        .filter(|l| vistos.insert(l.tipo.clone()))
        .take(6)
    {
        let valor = match l.secundario {
            Some(s) => format!("{}/{} · {}", l.principal, s, l.dia),
            None => format!("{} · {}", l.principal, l.dia),
        };
        d.fila(nombre(t, &l.tipo), &valor);
    }
    if vistos.is_empty() {
        d.texto(&t.sin_signos);
    }

    d.seccion(&t.tendencias);
    if let (Some(primero), Some(ultimo)) = (pesos.first(), pesos.last()) {
        d.fila(
            &t.peso,
            &format!(
                "{} kg ({}) → {} kg ({})",
                formulas::fijo(primero.1, 1),
                primero.0,
                formulas::fijo(ultimo.1, 1),
                ultimo.0
            ),
        );
    }

    d.seccion(&t.analisis);
    let mut por_marcador = std::collections::BTreeSet::new();
    let recientes: Vec<&Resultado> = c
        .resultados
        .iter()
        .filter(|r| por_marcador.insert(r.marcador.clone()))
        .take(10)
        .collect();
    if recientes.is_empty() {
        d.texto(&t.sin_analisis);
    }
    for r in recientes {
        let unidad = MARCADORES
            .iter()
            .find(|m| m.clave == r.marcador)
            .map_or("", |m| m.unidad);
        let pos = t.posiciones.get(&r.posicion).cloned().unwrap_or_default();
        d.fila(
            nombre(t, &r.marcador),
            &format!("{} {unidad} · {} · {pos}", r.valor, r.dia),
        );
    }

    d.seccion(&t.preguntas);
    let abiertas: Vec<&Pregunta> = c.preguntas.iter().filter(|p| !p.resuelta).take(8).collect();
    if abiertas.is_empty() {
        d.texto(&t.sin_preguntas);
    }
    for p in abiertas {
        d.texto(&format!("• {}", p.texto));
    }
    d.aviso(&t.aviso);
    Ok(d.escribir())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    fn textos() -> TextosHoja {
        TextosHoja {
            titulo: "Resumen para la consulta".into(),
            generado: "Generado".into(),
            persona: "Edad".into(),
            tratamientos: "Tratamientos".into(),
            sin_tratamientos: "Sin tratamientos".into(),
            signos: "Signos".into(),
            sin_signos: "Sin signos".into(),
            tendencias: "Tendencias".into(),
            peso: "Peso".into(),
            analisis: "Análisis".into(),
            sin_analisis: "Sin análisis".into(),
            preguntas: "Preguntas".into(),
            sin_preguntas: "Sin preguntas".into(),
            aviso: "No es un diagnóstico.".into(),
            nombres: [("glucosaAyunas".to_owned(), "Glucosa".to_owned())].into(),
            posiciones: [("encima".to_owned(), "Por encima".to_owned())].into(),
        }
    }

    #[test]
    fn una_pregunta_pendiente_identica_no_se_duplica() {
        let db = base_con_perfil();
        let a = preguntar(&db, "¿Debo repetir la analítica?").unwrap();
        let b = preguntar(&db, "  ¿debo repetir la analítica?").unwrap();
        assert_eq!(a, b);
        assert_eq!(carpeta(&db).unwrap().preguntas.len(), 1);
        // Resuelta, la misma pregunta puede volver a anotarse para otra consulta.
        pregunta_estado(&db, a, Some(true)).unwrap();
        let c = preguntar(&db, "¿Debo repetir la analítica?").unwrap();
        assert_ne!(a, c);
    }

    #[test]
    fn el_rango_es_orientativo_y_un_marcador_desconocido_no_se_anota() {
        assert_eq!(posicion("hdl", 35.0), "debajo");
        assert_eq!(posicion("ldl", 160.0), "encima");
        assert_eq!(posicion("tsh", 2.0), "dentro");
        let db = BaseDeDatos::en_memoria().unwrap();
        let n = |marcador: &str, dia: &str| NuevoResultado {
            dia: dia.into(),
            marcador: marcador.into(),
            valor: 100.0,
            nota: None,
            referencia_vault: Some("Analítica marzo".into()),
        };
        anotar(&db, &n("glucosaAyunas", "2026-01-10")).unwrap();
        assert_eq!(
            anotar(&db, &n("inventado", "2026-01-10")),
            Err(ScError::InvalidInput)
        );
        assert_eq!(
            anotar(&db, &n("hdl", "2999-01-01")),
            Err(ScError::InvalidInput)
        );
        let c = carpeta(&db).unwrap();
        assert_eq!(c.resultados[0].posicion, "encima");
        assert_eq!(
            c.resultados[0].referencia_vault.as_deref(),
            Some("Analítica marzo")
        );
    }

    #[test]
    fn la_hoja_de_consulta_cabe_en_una_pagina_con_lo_esencial() {
        let db = base_con_perfil();
        anotar(
            &db,
            &NuevoResultado {
                dia: "2026-01-10".into(),
                marcador: "glucosaAyunas".into(),
                valor: 104.0,
                nota: None,
                referencia_vault: None,
            },
        )
        .unwrap();
        preguntar(&db, "¿Debo repetir la analítica?").unwrap();
        let pdf = hoja_consulta(&db, &textos()).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert_eq!(preguntar(&db, "  "), Err(ScError::InvalidInput));
    }
}
