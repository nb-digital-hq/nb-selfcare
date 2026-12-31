//! «Tu año de cuidado»: qué hubo cada día de un año, y nada más. Un día sin registros es
//! un día sin registros: no se cuenta, no se compara y no se reclama (Constitución,
//! regla 5). Los medicamentos no entran: una imagen para compartir no debe decirlo.

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;
use chrono::Datelike;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Las clases de cuidado, cada una con su consulta de `(día, cuánto)`.
const CLASES: [(&str, &str); 8] = [
    (
        "comida",
        "SELECT date_key, count(*) FROM food_logs WHERE date_key BETWEEN ?1 AND ?2 GROUP BY date_key",
    ),
    (
        "agua",
        "SELECT date_key, sum(volume_ml) FROM hydration_logs WHERE date_key BETWEEN ?1 AND ?2 GROUP BY date_key",
    ),
    (
        "movimiento",
        "SELECT date_key, sum(m) FROM (
            SELECT date_key, duration_minutes * 60 AS m FROM workout_blocks
            UNION ALL
            SELECT date_key, duration_seconds FROM care_sessions WHERE kind = 'active_break' AND variant <> 'eyes'
         ) WHERE date_key BETWEEN ?1 AND ?2 GROUP BY date_key",
    ),
    (
        "calma",
        "SELECT date_key, sum(duration_seconds) FROM care_sessions
         WHERE (kind = 'breathing' OR variant = 'eyes') AND date_key BETWEEN ?1 AND ?2 GROUP BY date_key",
    ),
    (
        "habitos",
        "SELECT date_key, count(*) FROM habit_logs WHERE date_key BETWEEN ?1 AND ?2 GROUP BY date_key",
    ),
    (
        "diario",
        "SELECT date_key, count(*) FROM journal_entries WHERE date_key BETWEEN ?1 AND ?2 GROUP BY date_key",
    ),
    (
        "sueno",
        "SELECT date_key, sleep_duration_minutes FROM daily_summaries
         WHERE sleep_duration_minutes > 0 AND date_key BETWEEN ?1 AND ?2",
    ),
    (
        "peso",
        "SELECT date_key, count(*) FROM body_measurements WHERE date_key BETWEEN ?1 AND ?2 GROUP BY date_key",
    ),
];

/// Una imagen del año pesa unos cientos de kB: por encima de esto no es la nuestra.
const MAX_IMAGEN: usize = 12 * 1024 * 1024;

/// Un día con algo. Los que no tienen nada no aparecen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct DiaDelAnio {
    pub dia: String,
    /// Qué hubo: `comida`, `agua`, `movimiento`, `calma`, `habitos`, `diario`, `sueno`, `peso`.
    pub clases: Vec<String>,
}

/// El total de una clase en el año, en su unidad: veces, ml, segundos o minutos.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TotalDelAnio {
    pub clase: String,
    pub dias: u32,
    pub total: f64,
}

/// Un año, con los días que tuvieron algo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Anio {
    pub anio: i32,
    /// El primer año con registros, para saber hasta dónde se puede volver.
    pub primero: i32,
    pub ultimo: i32,
    pub dias: Vec<DiaDelAnio>,
    pub totales: Vec<TotalDelAnio>,
}

fn primer_anio(conn: &Connection, hoy: i32) -> ScResult<i32> {
    let dia: Option<String> = conn
        .query_row(
            "SELECT min(d) FROM (
                SELECT min(date_key) AS d FROM food_logs UNION ALL
                SELECT min(date_key) FROM hydration_logs UNION ALL
                SELECT min(date_key) FROM workout_blocks UNION ALL
                SELECT min(date_key) FROM care_sessions UNION ALL
                SELECT min(date_key) FROM habit_logs UNION ALL
                SELECT min(date_key) FROM journal_entries UNION ALL
                SELECT min(date_key) FROM daily_summaries WHERE sleep_duration_minutes > 0 UNION ALL
                SELECT min(date_key) FROM body_measurements)",
            [],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    Ok(dia
        .and_then(|d| d.get(..4).and_then(|a| a.parse().ok()))
        .unwrap_or(hoy)
        .clamp(1970, hoy))
}

/// Lo que hubo cada día de un año.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con un año imposible; errores de almacenamiento canónicos.
pub fn anio(db: &BaseDeDatos, anio: i32) -> ScResult<Anio> {
    let hoy = fechas::hoy().year();
    if !(1970..=hoy).contains(&anio) {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = crate::db::lectura_coherente(&mut conn)?;
    let limites = [format!("{anio}-01-01"), format!("{anio}-12-31")];
    let mut dias: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut totales = Vec::new();
    for (clase, sql) in CLASES {
        let mut st = tx.prepare(sql).map_err(fallo)?;
        let filas = st
            .query_map([&limites[0], &limites[1]], |f| {
                Ok((f.get::<_, String>(0)?, f.get::<_, Option<f64>>(1)?))
            })
            .map_err(fallo)?;
        let (mut n, mut total) = (0, 0.0);
        for fila in filas {
            let (dia, cuanto) = fila.map_err(fallo)?;
            let cuanto = cuanto.unwrap_or(0.0);
            if cuanto <= 0.0 {
                continue;
            }
            dias.entry(dia).or_default().push(clase.to_owned());
            n += 1;
            total += cuanto;
        }
        if n > 0 {
            totales.push(TotalDelAnio {
                clase: clase.to_owned(),
                dias: n,
                total,
            });
        }
    }
    Ok(Anio {
        anio,
        primero: primer_anio(&tx, hoy)?,
        ultimo: hoy,
        dias: dias
            .into_iter()
            .map(|(dia, clases)| DiaDelAnio { dia, clases })
            .collect(),
        totales,
    })
}

/// Solo un PNG de tamaño razonable llega al disco.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si no lo es.
pub fn validar_imagen(png: &[u8]) -> ScResult<()> {
    if png.len() > MAX_IMAGEN || !png.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_aparecen_los_dias_que_tuvieron_algo() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let hoy = fechas::hoy();
        let clave = fechas::clave(hoy);
        assert!(anio(&db, hoy.year()).unwrap().dias.is_empty());
        {
            let conn = db.conexion().unwrap();
            for (tipo, variante, s) in [
                ("breathing", "box", 180),
                ("active_break", "back", 200),
                ("active_break", "eyes", 100),
            ] {
                conn.execute(
                    "INSERT INTO care_sessions (date_key, completed_at, kind, variant, duration_seconds) VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![clave, fechas::texto(fechas::ahora()), tipo, variante, s],
                )
                .unwrap();
            }
        }
        let a = anio(&db, hoy.year()).unwrap();
        assert_eq!(a.dias.len(), 1);
        assert_eq!(a.dias[0].clases, ["movimiento", "calma"]);
        assert_eq!(a.totales[0].total, 200.0);
        assert_eq!(a.totales[1].total, 280.0);
        assert_eq!(a.primero, hoy.year());
    }

    #[test]
    fn un_anio_futuro_o_una_imagen_ajena_no_pasan() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let futuro = fechas::hoy().year() + 1;
        assert_eq!(anio(&db, futuro), Err(ScError::InvalidInput));
        assert_eq!(validar_imagen(b"GIF89a"), Err(ScError::InvalidInput));
        assert!(validar_imagen(b"\x89PNG\r\n\x1a\n").is_ok());
    }
}
