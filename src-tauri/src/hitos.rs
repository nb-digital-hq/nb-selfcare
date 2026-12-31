//! Los hitos de cuidado para la futura «Línea de Vida» de NB Memory. **Apagado y sin
//! interfaz**: nadie los lee todavía, y no se escribe nada mientras la preferencia
//! [`PREFERENCIA`] no sea `true`.
//!
//! Solo cuentan lo que hubo. Nunca llevan peso, medidas, tratamientos, síntomas, diario ni
//! nada de «Libre»: un archivo que otra aplicación leerá no debe decirlos.

use std::path::Path;

use rusqlite::Connection;
use serde::Serialize;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};

/// La clave que lo enciende. No está entre las que acepta la interfaz.
pub const PREFERENCIA: &str = "hitos_linea_de_vida";
const ARCHIVO: &str = "hitos.json";

/// Cuántos días con algo de cada clase merecen un hito.
const MARCAS: [i64; 6] = [1, 10, 50, 100, 365, 1000];
const CLASES: [(&str, &str); 4] = [
    (
        "cuidado",
        "SELECT date_key FROM food_logs UNION SELECT date_key FROM hydration_logs
         UNION SELECT date_key FROM workout_blocks UNION SELECT date_key FROM care_sessions
         UNION SELECT date_key FROM habit_logs",
    ),
    (
        "movimiento",
        "SELECT date_key FROM workout_blocks
         UNION SELECT date_key FROM care_sessions WHERE kind = 'active_break' AND variant <> 'eyes'",
    ),
    (
        "calma",
        "SELECT date_key FROM care_sessions WHERE kind = 'breathing' OR variant = 'eyes'",
    ),
    ("habitos", "SELECT date_key FROM habit_logs"),
];

/// «El día 100 de movimiento fue el 12 de mayo».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hito {
    pub clase: &'static str,
    pub dias: i64,
    pub dia: String,
}

fn derivar(conn: &Connection) -> ScResult<Vec<Hito>> {
    let mut hitos = Vec::new();
    for (clase, sql) in CLASES {
        // La clave de fecha se ordena como texto: el día número n es la fila n.
        let mut st = conn
            .prepare(&format!(
                "SELECT date_key FROM ({sql}) ORDER BY date_key LIMIT 1 OFFSET ?1"
            ))
            .map_err(fallo)?;
        for dias in MARCAS {
            let mut filas = st.query([dias - 1]).map_err(fallo)?;
            let Some(fila) = filas.next().map_err(fallo)? else {
                break;
            };
            hitos.push(Hito {
                clase,
                dias,
                dia: fila.get(0).map_err(fallo)?,
            });
        }
    }
    hitos.sort_by(|a, b| a.dia.cmp(&b.dia).then(a.clase.cmp(b.clase)));
    Ok(hitos)
}

/// Escribe `hitos.json` junto a la base si está encendido y cambió. Devuelve si escribió.
///
/// # Errors
///
/// Errores de almacenamiento canónicos.
pub fn escribir(db: &BaseDeDatos, datos: &Path) -> ScResult<bool> {
    let hitos = {
        let conn = db.conexion()?;
        if crate::preferencias::leer(&conn, PREFERENCIA)? != Some(serde_json::Value::Bool(true)) {
            return Ok(false);
        }
        derivar(&conn)?
    };
    let contenido = serde_json::to_vec(&serde_json::json!({ "version": 1, "hitos": hitos }))
        .map_err(|_| ScError::StorageFailure)?;
    let destino = datos.join(ARCHIVO);
    if std::fs::read(&destino).is_ok_and(|previo| previo == contenido) {
        return Ok(false);
    }
    let temporal = datos.join(format!("{ARCHIVO}.tmp"));
    std::fs::write(&temporal, contenido)
        .and_then(|()| std::fs::rename(&temporal, &destino))
        .map_err(|_| ScError::StorageFailure)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apagado_no_escribe_nada_y_encendido_solo_cuenta_lo_que_hubo() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let carpeta = std::env::temp_dir().join(format!("sc-hitos-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        {
            let conn = db.conexion().unwrap();
            for d in 1..=12 {
                conn.execute(
                    "INSERT INTO care_sessions (date_key, completed_at, kind, variant, duration_seconds)
                     VALUES (?1, ?1 || 'T10:00:00', 'breathing', 'box', 180)",
                    [format!("2026-03-{d:02}")],
                )
                .unwrap();
            }
        }
        assert!(!escribir(&db, &carpeta).unwrap());
        assert!(!carpeta.join(ARCHIVO).exists());

        let hitos = derivar(&db.conexion().unwrap()).unwrap();
        let calma: Vec<_> = hitos.iter().filter(|h| h.clase == "calma").collect();
        assert_eq!(calma.len(), 2);
        assert_eq!((calma[1].dias, calma[1].dia.as_str()), (10, "2026-03-10"));
        assert!(hitos.iter().all(|h| h.clase != "movimiento"));

        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO preferencias (clave, valor) VALUES (?1, 'true')",
                [PREFERENCIA],
            )
            .unwrap();
        assert!(escribir(&db, &carpeta).unwrap());
        // Sin cambios no se vuelve a tocar el disco.
        assert!(!escribir(&db, &carpeta).unwrap());
        let _ = std::fs::remove_dir_all(&carpeta);
    }
}
