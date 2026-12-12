//! Lo que el teléfono ya registra y el escritorio también muestra y captura:
//! composición corporal completa, registro digestivo, fotos de progreso del
//! diario y el protocolo semanal de ayuno y entreno.
//!
//! Todas las tablas son las del esquema compartido: lo que se anota aquí viaja
//! al teléfono por el enlace, salvo la foto, que es local por contrato
//! (`journal_entries.progress_photo_path` está entre las columnas locales del
//! dominio de sincronización).

use std::path::Path;

use base64::Engine as _;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::paths::Rutas;
use crate::{cuerpo, fechas, formulas};

// --- Composición corporal ----------------------------------------------------------

/// Los trece indicadores de una báscula de bioimpedancia. Todos son opcionales:
/// se anota lo que muestre la báscula de cada uno.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Composicion {
    pub peso_kg: f64,
    pub imc: Option<f64>,
    pub grasa_pct: Option<f64>,
    pub musculo_kg: Option<f64>,
    pub agua_pct: Option<f64>,
    pub grasa_visceral: Option<i64>,
    pub hueso_kg: Option<f64>,
    pub proteina_pct: Option<f64>,
    pub metabolismo_basal: Option<i64>,
    pub edad_metabolica: Option<i64>,
    pub masa_magra_kg: Option<f64>,
    pub puntuacion: Option<i64>,
    /// `ectomorph`, `mesomorph` o `endomorph`, como en el teléfono.
    pub somatotipo: Option<String>,
    pub impedancia: Option<i64>,
}

/// Una medición de composición con su día.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ComposicionDia {
    pub id: i64,
    pub dia: String,
    pub composicion: Composicion,
}

fn en_rango(v: Option<f64>, r: std::ops::RangeInclusive<f64>) -> bool {
    v.is_none_or(|v| r.contains(&v))
}

fn valida(c: &Composicion) -> bool {
    (25.0..=350.0).contains(&c.peso_kg)
        && en_rango(c.imc, 10.0..=80.0)
        && en_rango(c.grasa_pct, 2.0..=75.0)
        && en_rango(c.musculo_kg, 5.0..=150.0)
        && en_rango(c.agua_pct, 20.0..=80.0)
        && en_rango(c.grasa_visceral.map(|v| v as f64), 1.0..=59.0)
        && en_rango(c.hueso_kg, 0.5..=10.0)
        && en_rango(c.proteina_pct, 5.0..=40.0)
        && en_rango(c.metabolismo_basal.map(|v| v as f64), 500.0..=5000.0)
        && en_rango(c.edad_metabolica.map(|v| v as f64), 10.0..=120.0)
        && en_rango(c.masa_magra_kg, 10.0..=200.0)
        && en_rango(c.puntuacion.map(|v| v as f64), 0.0..=100.0)
        && en_rango(c.impedancia.map(|v| v as f64), 100.0..=1500.0)
        && c.somatotipo
            .as_deref()
            .is_none_or(|s| ["ectomorph", "mesomorph", "endomorph"].contains(&s))
}

/// Guarda un pesaje con los indicadores medidos por la báscula. Lo que no se
/// anota se queda con la estimación que calcula Cuerpo con la altura y la edad.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si algún valor no es plausible.
pub fn guardar_composicion(db: &BaseDeDatos, c: &Composicion) -> ScResult<i64> {
    if !valida(c) {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    cuerpo::insertar_pesaje(&tx, c.peso_kg, fechas::ahora())?;
    let id: i64 = tx
        .query_row(
            "SELECT id FROM body_measurements ORDER BY id DESC LIMIT 1",
            [],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    tx.execute(
        "UPDATE body_measurements SET
            bmi = coalesce(?2, bmi),
            body_fat_percentage = coalesce(?3, body_fat_percentage),
            muscle_mass_kg = coalesce(?4, muscle_mass_kg),
            water_percentage = coalesce(?5, water_percentage),
            visceral_fat_index = coalesce(?6, visceral_fat_index),
            bone_mass_kg = coalesce(?7, bone_mass_kg),
            protein_percentage = coalesce(?8, protein_percentage),
            basal_metabolic_rate_kcal = coalesce(?9, basal_metabolic_rate_kcal),
            metabolic_age = coalesce(?10, metabolic_age),
            lean_body_mass_kg = coalesce(?11, lean_body_mass_kg),
            body_score = coalesce(?12, body_score),
            somatotype = coalesce(?13, somatotype),
            impedance_ohms = coalesce(?14, impedance_ohms)
         WHERE id = ?1",
        params![
            id,
            c.imc,
            c.grasa_pct,
            c.musculo_kg,
            c.agua_pct,
            c.grasa_visceral,
            c.hueso_kg,
            c.proteina_pct,
            c.metabolismo_basal,
            c.edad_metabolica,
            c.masa_magra_kg,
            c.puntuacion,
            c.somatotipo,
            c.impedancia
        ],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// Las últimas mediciones con su composición, de la más nueva a la más antigua.
/// Cota: 60.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn composiciones(db: &BaseDeDatos) -> ScResult<Vec<ComposicionDia>> {
    let conn = db.conexion()?;
    let mut st = conn
        .prepare(
            "SELECT id, date_key, weight_kg, bmi, body_fat_percentage, muscle_mass_kg, water_percentage,
                    visceral_fat_index, bone_mass_kg, protein_percentage, basal_metabolic_rate_kcal,
                    metabolic_age, lean_body_mass_kg, body_score, somatotype, impedance_ohms
             FROM body_measurements WHERE source != 'manual_navy_tape'
             ORDER BY measured_at DESC, id DESC LIMIT 60",
        )
        .map_err(fallo)?;
    let v = st
        .query_map([], |f| {
            Ok(ComposicionDia {
                id: f.get(0)?,
                dia: f.get(1)?,
                composicion: Composicion {
                    peso_kg: f.get(2)?,
                    imc: f.get::<_, Option<f64>>(3)?.map(|v| formulas::fijo(v, 1)),
                    grasa_pct: f.get(4)?,
                    musculo_kg: f.get(5)?,
                    agua_pct: f.get(6)?,
                    grasa_visceral: f.get(7)?,
                    hueso_kg: f.get(8)?,
                    proteina_pct: f.get(9)?,
                    metabolismo_basal: f.get(10)?,
                    edad_metabolica: f.get(11)?,
                    masa_magra_kg: f.get(12)?,
                    puntuacion: f.get(13)?,
                    somatotipo: f.get(14)?,
                    impedancia: f.get(15)?,
                },
            })
        })
        .map_err(fallo)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(fallo)?;
    Ok(v)
}

// --- Registro digestivo ------------------------------------------------------------

/// Una anotación digestiva con la escala visual de 1 a 7.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Digestion {
    pub id: i64,
    pub dia: String,
    pub hora: String,
    /// 1 muy duro … 4 ideal … 7 líquido.
    pub tipo: i64,
    /// 1 nada … 5 mucha.
    pub molestia: i64,
    pub nota: Option<String>,
}

/// # Errors
///
/// [`ScError::InvalidInput`] fuera de las escalas o con una nota de más de 200.
pub fn anotar_digestion(
    db: &BaseDeDatos,
    tipo: i64,
    molestia: i64,
    nota: Option<&str>,
) -> ScResult<i64> {
    let nota = nota.map(str::trim).filter(|n| !n.is_empty());
    if !(1..=7).contains(&tipo)
        || !(1..=5).contains(&molestia)
        || nota.is_some_and(|n| n.chars().count() > 200)
    {
        return Err(ScError::InvalidInput);
    }
    let ahora = fechas::ahora();
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO digestive_logs (date_key, logged_at, bristol_type, discomfort_level, notes)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            fechas::clave(ahora.date()),
            fechas::texto(ahora),
            tipo,
            molestia,
            nota
        ],
    )
    .map_err(fallo)?;
    let id = tx.last_insert_rowid();
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// Las últimas anotaciones. Cota: 60.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn digestiones(db: &BaseDeDatos) -> ScResult<Vec<Digestion>> {
    let conn = db.conexion()?;
    let mut st = conn
        .prepare(
            "SELECT id, date_key, logged_at, bristol_type, discomfort_level, notes
             FROM digestive_logs ORDER BY logged_at DESC LIMIT 60",
        )
        .map_err(fallo)?;
    let v = st
        .query_map([], |f| {
            let cuando = fechas::leer(&f.get::<_, String>(2)?).unwrap_or_default();
            Ok(Digestion {
                id: f.get(0)?,
                dia: f.get(1)?,
                hora: cuando.format("%H:%M").to_string(),
                tipo: f.get(3)?,
                molestia: f.get(4)?,
                nota: f.get(5)?,
            })
        })
        .map_err(fallo)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(fallo)?;
    Ok(v)
}

/// # Errors
///
/// Los de almacenamiento.
pub fn borrar_digestion(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute("DELETE FROM digestive_logs WHERE id = ?1", [id])
        .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

// --- Fotos de progreso ---------------------------------------------------------------

/// Peso máximo de una foto.
pub const MAXIMO_FOTO: u64 = 15 << 20;

fn extension_por_contenido(cabeza: &[u8]) -> Option<&'static str> {
    if cabeza.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if cabeza.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if cabeza.len() >= 12 && &cabeza[..4] == b"RIFF" && &cabeza[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn carpeta_fotos(rutas: &Rutas) -> std::path::PathBuf {
    rutas.datos.join("fotos")
}

/// Copia una foto elegida con el selector nativo a la carpeta privada de la
/// aplicación y la asocia a una entrada del diario. La ruta original no se
/// guarda: solo el nombre del archivo copiado, que nunca sale del equipo.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si no es una imagen JPEG, PNG o WebP o pesa más de
/// 15 MiB; [`ScError::NotFound`] si la entrada no existe.
pub fn poner_foto(db: &BaseDeDatos, rutas: &Rutas, entrada: i64, origen: &Path) -> ScResult<()> {
    let origen = origen.canonicalize().map_err(|_| ScError::FileNotFound)?;
    let tam = std::fs::metadata(&origen)
        .map_err(|_| ScError::FileNotFound)?
        .len();
    if tam == 0 || tam > MAXIMO_FOTO {
        return Err(ScError::InvalidInput);
    }
    let bytes = std::fs::read(&origen).map_err(|_| ScError::FileNotFound)?;
    let ext = extension_por_contenido(&bytes).ok_or(ScError::InvalidInput)?;
    let existe: bool = db
        .conexion()?
        .query_row(
            "SELECT 1 FROM journal_entries WHERE id = ?1",
            [entrada],
            |_| Ok(true),
        )
        .optional()
        .map_err(fallo)?
        .unwrap_or(false);
    if !existe {
        return Err(ScError::NotFound);
    }
    let carpeta = carpeta_fotos(rutas);
    std::fs::create_dir_all(&carpeta).map_err(|_| ScError::StorageFailure)?;
    let nombre = format!(
        "{}.{ext}",
        crate::sincronizacion::contrato::Identificador::generar()?.exponer()
    );
    std::fs::write(carpeta.join(&nombre), &bytes).map_err(|_| ScError::StorageFailure)?;
    let anterior = {
        let mut conn = db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        let anterior: Option<String> = tx
            .query_row(
                "SELECT progress_photo_path FROM journal_entries WHERE id = ?1",
                [entrada],
                |f| f.get(0),
            )
            .map_err(fallo)?;
        tx.execute(
            "UPDATE journal_entries SET progress_photo_path = ?1 WHERE id = ?2",
            params![nombre, entrada],
        )
        .map_err(fallo)?;
        tx.commit().map_err(fallo)?;
        anterior
    };
    if let Some(a) = anterior.filter(|a| nombre_valido(a)) {
        let _ = std::fs::remove_file(carpeta.join(a));
    }
    Ok(())
}

/// Solo un nombre generado aquí: sin separadores ni puntos de más.
fn nombre_valido(n: &str) -> bool {
    let mut partes = n.split('.');
    matches!(
        (partes.next(), partes.next(), partes.next()),
        (Some(base), Some("jpg" | "png" | "webp"), None)
            if !base.is_empty() && base.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    )
}

/// La foto de una entrada como `data:` URL, para pintarla sin dar al webview
/// acceso al sistema de archivos.
///
/// # Errors
///
/// [`ScError::NotFound`] si la entrada no tiene foto o el archivo ya no está.
/// Nombre fijo de la foto de perfil (una sola, en la carpeta de fotos del perfil).
const FOTO_PERFIL: &str = "perfil";

fn ruta_foto_perfil(rutas: &Rutas) -> ScResult<Option<std::path::PathBuf>> {
    let carpeta = carpeta_fotos(rutas);
    for ext in ["jpg", "png", "webp"] {
        let ruta = carpeta.join(format!("{FOTO_PERFIL}.{ext}"));
        if ruta.is_file() {
            return Ok(Some(ruta));
        }
    }
    Ok(None)
}

/// Guarda la foto de perfil (JPEG, PNG o WebP, comprobada por su contenido) y
/// sustituye la anterior.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si el archivo está vacío, es demasiado grande o no es
/// una imagen admitida; [`ScError::StorageFailure`] si no se puede escribir.
pub fn poner_foto_perfil(rutas: &Rutas, origen: &Path) -> ScResult<()> {
    let origen = origen.canonicalize().map_err(|_| ScError::FileNotFound)?;
    let tam = std::fs::metadata(&origen)
        .map_err(|_| ScError::FileNotFound)?
        .len();
    if tam == 0 || tam > MAXIMO_FOTO {
        return Err(ScError::InvalidInput);
    }
    let bytes = std::fs::read(&origen).map_err(|_| ScError::FileNotFound)?;
    let ext = extension_por_contenido(&bytes).ok_or(ScError::InvalidInput)?;
    let carpeta = carpeta_fotos(rutas);
    std::fs::create_dir_all(&carpeta).map_err(|_| ScError::StorageFailure)?;
    let temporal = carpeta.join(format!("{FOTO_PERFIL}.{}.parcial", std::process::id()));
    std::fs::write(&temporal, &bytes).map_err(|_| ScError::StorageFailure)?;
    if let Some(anterior) = ruta_foto_perfil(rutas)? {
        let _ = std::fs::remove_file(anterior);
    }
    std::fs::rename(&temporal, carpeta.join(format!("{FOTO_PERFIL}.{ext}")))
        .map_err(|_| ScError::StorageFailure)
}

/// La foto de perfil como `data:` URL, o `None` si no hay.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si existe pero no se puede leer.
pub fn foto_perfil(rutas: &Rutas) -> ScResult<Option<String>> {
    let Some(ruta) = ruta_foto_perfil(rutas)? else {
        return Ok(None);
    };
    let bytes = std::fs::read(&ruta).map_err(|_| ScError::StorageFailure)?;
    let mime = match extension_por_contenido(&bytes) {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some(_) => "image/jpeg",
        None => return Ok(None),
    };
    Ok(Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )))
}

pub fn foto(db: &BaseDeDatos, rutas: &Rutas, entrada: i64) -> ScResult<String> {
    let nombre: Option<String> = db
        .conexion()?
        .query_row(
            "SELECT progress_photo_path FROM journal_entries WHERE id = ?1",
            [entrada],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?
        .flatten();
    let nombre = nombre
        .filter(|n| nombre_valido(n))
        .ok_or(ScError::NotFound)?;
    let carpeta = carpeta_fotos(rutas)
        .canonicalize()
        .map_err(|_| ScError::NotFound)?;
    let ruta = carpeta
        .join(&nombre)
        .canonicalize()
        .map_err(|_| ScError::NotFound)?;
    if !ruta.starts_with(&carpeta) {
        return Err(ScError::PathNotAllowed);
    }
    let bytes = std::fs::read(&ruta).map_err(|_| ScError::NotFound)?;
    let mime = match extension_por_contenido(&bytes) {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some(_) => "image/jpeg",
        None => return Err(ScError::NotFound),
    };
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// Quita la foto de una entrada y borra su archivo.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn quitar_foto(db: &BaseDeDatos, rutas: &Rutas, entrada: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let nombre: Option<String> = tx
        .query_row(
            "SELECT progress_photo_path FROM journal_entries WHERE id = ?1",
            [entrada],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?
        .flatten();
    tx.execute(
        "UPDATE journal_entries SET progress_photo_path = NULL WHERE id = ?1",
        [entrada],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)?;
    if let Some(n) = nombre.filter(|n| nombre_valido(n)) {
        let _ = std::fs::remove_file(carpeta_fotos(rutas).join(n));
    }
    Ok(())
}

// --- Protocolo semanal ---------------------------------------------------------------

/// El protocolo semanal en el modelo del teléfono: qué días se ayuna y cuántas
/// horas, y qué días y en qué franja se entrena.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Protocolo {
    /// 1 = lunes … 7 = domingo.
    pub dias_ayuno: Vec<u8>,
    /// De 12 a 36.
    pub horas_ayuno: u8,
    pub dias_entreno: Vec<u8>,
    /// `morning`, `afternoon` o `evening`.
    pub franja_entreno: String,
}

impl Default for Protocolo {
    fn default() -> Self {
        Self {
            dias_ayuno: vec![1, 2, 3, 4, 5],
            horas_ayuno: 16,
            dias_entreno: vec![1, 3, 5],
            franja_entreno: "morning".into(),
        }
    }
}

/// Lee el protocolo activo con las mismas reglas que el teléfono.
#[must_use]
pub fn decodificar(ayuno: &str, entreno: &str) -> Protocolo {
    let mut p = Protocolo::default();
    if let Ok(serde_json::Value::Object(m)) = serde_json::from_str::<serde_json::Value>(ayuno) {
        let mut dias: Vec<(u8, u8)> = m
            .iter()
            .filter_map(|(k, v)| Some((k.parse().ok()?, u8::try_from(v.as_u64()?).ok()?)))
            .filter(|(d, _)| (1..=7).contains(d))
            .collect();
        dias.sort_unstable();
        p.dias_ayuno = dias
            .iter()
            .filter(|(_, h)| *h > 0)
            .map(|(d, _)| *d)
            .collect();
        if let Some((_, h)) = dias.iter().find(|(_, h)| *h > 0) {
            p.horas_ayuno = (*h).clamp(12, 36);
        }
    }
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(entreno) {
        if let Some(d) = v.get("days").and_then(|d| d.as_array()) {
            p.dias_entreno = d
                .iter()
                .filter_map(|x| u8::try_from(x.as_u64()?).ok())
                .filter(|d| (1..=7).contains(d))
                .collect();
        }
        if let Some(t) = v.get("time").and_then(|t| t.as_str()) {
            if ["morning", "afternoon", "evening"].contains(&t) {
                p.franja_entreno = t.to_owned();
            }
        }
    }
    p
}

/// # Errors
///
/// Los de almacenamiento.
pub fn protocolo(db: &BaseDeDatos) -> ScResult<Protocolo> {
    let fila: Option<(String, String)> = db
        .conexion()?
        .query_row(
            "SELECT fasting_days_bitmask, workout_slots_json FROM protocol_plans
             WHERE is_current_active = 1 ORDER BY id LIMIT 1",
            [],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .optional()
        .map_err(fallo)?;
    Ok(fila.map_or_else(Protocolo::default, |(a, e)| decodificar(&a, &e)))
}

/// Guarda el protocolo en el formato del teléfono; viaja con la sincronización.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con días fuera de 1–7, horas fuera de 12–36 o una
/// franja desconocida.
pub fn guardar_protocolo(db: &BaseDeDatos, p: &Protocolo) -> ScResult<()> {
    let dias_ok = |d: &[u8]| d.len() <= 7 && d.iter().all(|x| (1..=7).contains(x));
    if !dias_ok(&p.dias_ayuno)
        || !dias_ok(&p.dias_entreno)
        || !(12..=36).contains(&p.horas_ayuno)
        || !["morning", "afternoon", "evening"].contains(&p.franja_entreno.as_str())
    {
        return Err(ScError::InvalidInput);
    }
    let ayuno: serde_json::Map<String, serde_json::Value> = (1..=7u8)
        .map(|d| {
            let h = if p.dias_ayuno.contains(&d) {
                p.horas_ayuno
            } else {
                0
            };
            (d.to_string(), serde_json::Value::from(h))
        })
        .collect();
    let mut entreno = p.dias_entreno.clone();
    entreno.sort_unstable();
    entreno.dedup();
    let entreno = serde_json::json!({ "days": entreno, "time": p.franja_entreno }).to_string();
    let ayuno = serde_json::Value::Object(ayuno).to_string();
    let ahora = fechas::texto(fechas::ahora());
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let id: Option<i64> = tx
        .query_row(
            "SELECT id FROM protocol_plans WHERE is_current_active = 1 ORDER BY id LIMIT 1",
            [],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    match id {
        Some(id) => tx.execute(
            "UPDATE protocol_plans SET fasting_days_bitmask = ?1, workout_slots_json = ?2, updated_at = ?3 WHERE id = ?4",
            params![ayuno, entreno, ahora, id],
        ),
        None => tx.execute(
            "INSERT INTO protocol_plans (fasting_days_bitmask, workout_slots_json, updated_at) VALUES (?1, ?2, ?3)",
            params![ayuno, entreno, ahora],
        ),
    }
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

#[cfg(test)]
mod tests {

    #[test]
    fn la_foto_de_perfil_se_guarda_se_sustituye_y_rechaza_lo_que_no_es_imagen() {
        let dir = std::env::temp_dir().join(format!("sc-foto-perfil-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let rutas = Rutas::bajo(&dir).unwrap();
        assert_eq!(foto_perfil(&rutas).unwrap(), None);
        let png = dir.join("a.png");
        std::fs::write(&png, b"\x89PNG\r\n\x1a\n0000").unwrap();
        poner_foto_perfil(&rutas, &png).unwrap();
        assert!(foto_perfil(&rutas)
            .unwrap()
            .unwrap()
            .starts_with("data:image/png;base64,"));
        let jpg = dir.join("b.jpg");
        std::fs::write(&jpg, [0xFF, 0xD8, 0xFF, 0xE0, 0, 0, 0, 0]).unwrap();
        poner_foto_perfil(&rutas, &jpg).unwrap();
        assert!(foto_perfil(&rutas)
            .unwrap()
            .unwrap()
            .starts_with("data:image/jpeg;base64,"));
        let texto = dir.join("c.txt");
        std::fs::write(&texto, b"no soy una imagen").unwrap();
        assert!(matches!(
            poner_foto_perfil(&rutas, &texto),
            Err(ScError::InvalidInput)
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    #[test]
    fn la_composicion_medida_pisa_la_estimada_solo_donde_se_anota() {
        let db = base_con_perfil();
        let id = guardar_composicion(
            &db,
            &Composicion {
                peso_kg: 70.0,
                grasa_pct: Some(18.5),
                grasa_visceral: Some(7),
                somatotipo: Some("mesomorph".into()),
                ..Composicion::default()
            },
        )
        .unwrap();
        let c = &composiciones(&db).unwrap()[0];
        assert_eq!(c.id, id);
        assert_eq!(c.composicion.grasa_pct, Some(18.5));
        assert_eq!(c.composicion.grasa_visceral, Some(7));
        assert!(
            c.composicion.musculo_kg.is_some(),
            "lo no anotado queda estimado"
        );
        assert_eq!(
            guardar_composicion(
                &db,
                &Composicion {
                    peso_kg: 70.0,
                    grasa_pct: Some(90.0),
                    ..Composicion::default()
                }
            ),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn la_escala_digestiva_va_de_uno_a_siete() {
        let db = BaseDeDatos::en_memoria().unwrap();
        anotar_digestion(&db, 4, 1, Some("bien")).unwrap();
        assert_eq!(
            anotar_digestion(&db, 8, 1, None),
            Err(ScError::InvalidInput)
        );
        let v = digestiones(&db).unwrap();
        assert_eq!((v[0].tipo, v[0].nota.as_deref()), (4, Some("bien")));
        borrar_digestion(&db, v[0].id).unwrap();
        assert!(digestiones(&db).unwrap().is_empty());
    }

    #[test]
    fn el_protocolo_se_escribe_y_se_lee_en_el_formato_del_telefono() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let p = Protocolo {
            dias_ayuno: vec![1, 2, 4],
            horas_ayuno: 18,
            dias_entreno: vec![5, 2, 2],
            franja_entreno: "evening".into(),
        };
        guardar_protocolo(&db, &p).unwrap();
        let (a, e): (String, String) = db
            .conexion()
            .unwrap()
            .query_row(
                "SELECT fasting_days_bitmask, workout_slots_json FROM protocol_plans WHERE is_current_active = 1",
                [],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .unwrap();
        assert_eq!(a, r#"{"1":18,"2":18,"3":0,"4":18,"5":0,"6":0,"7":0}"#);
        assert_eq!(e, r#"{"days":[2,5],"time":"evening"}"#);
        let leido = protocolo(&db).unwrap();
        assert_eq!(leido.dias_ayuno, vec![1, 2, 4]);
        assert_eq!(leido.dias_entreno, vec![2, 5]);
        assert_eq!(
            guardar_protocolo(
                &db,
                &Protocolo {
                    horas_ayuno: 40,
                    ..Protocolo::default()
                }
            ),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn una_foto_se_copia_a_la_carpeta_privada_y_vuelve_como_data_url() {
        let dir = std::env::temp_dir().join(format!("sc-foto-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        let id = crate::diario::escribir(
            &db,
            &crate::diario::NuevaEntrada {
                texto: "Hoy".into(),
                animo: None,
                energia: None,
                estres: None,
                etiquetas: vec![],
            },
        )
        .map(|_| {
            db.conexion()
                .unwrap()
                .query_row("SELECT max(id) FROM journal_entries", [], |f| {
                    f.get::<_, i64>(0)
                })
                .unwrap()
        })
        .unwrap();
        let png = dir.join("foto.png");
        std::fs::write(&png, b"\x89PNG\r\n\x1a\nresto").unwrap();
        poner_foto(&db, &rutas, id, &png).unwrap();
        assert!(foto(&db, &rutas, id)
            .unwrap()
            .starts_with("data:image/png;base64,"));
        let texto = dir.join("no.png");
        std::fs::write(&texto, b"hola").unwrap();
        assert_eq!(
            poner_foto(&db, &rutas, id, &texto),
            Err(ScError::InvalidInput)
        );
        quitar_foto(&db, &rutas, id).unwrap();
        assert_eq!(foto(&db, &rutas, id), Err(ScError::NotFound));
        assert!(!nombre_valido("../x.png") && !nombre_valido("a.png.exe"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
