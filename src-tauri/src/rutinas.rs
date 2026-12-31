//! Rutinas de ejercicio en casa o en el gimnasio.
//!
//! El catálogo sale de `free-exercise-db` (dominio público), reducido por
//! `scripts/generar-ejercicios.mjs` a lo que hace falta aquí: nombre, músculos,
//! equipo, nivel y si el movimiento empuja o tira. Los nombres traducidos son
//! los de los ejercicios más comunes; el resto conserva el nombre original.
//!
//! El equilibrio no es un juicio clínico: cuenta series por grupo muscular y
//! avisa con frases sencillas cuando una semana empuja mucho más de lo que tira,
//! o se olvida de las piernas o del tronco.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;
use crate::idioma::{self, Idioma};

const CATALOGO: &str = include_str!("../semilla/ejercicios.json");

#[derive(Deserialize)]
struct Semilla {
    id: String,
    en: String,
    es: Option<String>,
    pt: Option<String>,
    fuerza: Option<String>,
    nivel: String,
    equipo: Option<String>,
    primarios: Vec<String>,
    secundarios: Vec<String>,
    categoria: String,
}

/// Los textos de búsqueda de cada ejercicio, en minúsculas y calculados una sola
/// vez: buscar no vuelve a pasar a minúsculas los casi novecientos nombres por tecla.
struct Indice {
    id: String,
    en: String,
    es: Option<String>,
    pt: Option<String>,
}

fn indice() -> ScResult<&'static [Indice]> {
    static I: OnceLock<Vec<Indice>> = OnceLock::new();
    if I.get().is_none() {
        let v = catalogo()?
            .iter()
            .map(|s| Indice {
                id: s.id.to_lowercase(),
                en: s.en.to_lowercase(),
                es: s.es.as_ref().map(|n| n.to_lowercase()),
                pt: s.pt.as_ref().map(|n| n.to_lowercase()),
            })
            .collect();
        let _ = I.set(v);
    }
    I.get().map(Vec::as_slice).ok_or(ScError::Internal)
}

fn en_casa(equipo: Option<&str>) -> bool {
    matches!(
        equipo,
        None | Some(
            "body only"
                | "dumbbell"
                | "bands"
                | "kettlebells"
                | "exercise ball"
                | "foam roll"
                | "other"
        )
    )
}

fn catalogo() -> ScResult<&'static [Semilla]> {
    static C: OnceLock<Vec<Semilla>> = OnceLock::new();
    if C.get().is_none() {
        let v: Vec<Semilla> = serde_json::from_str(CATALOGO).map_err(|_| ScError::Internal)?;
        let _ = C.set(v);
    }
    C.get().map(Vec::as_slice).ok_or(ScError::Internal)
}

/// Las zonas del mapa corporal, que agrupan los músculos del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Zona {
    Pecho,
    Espalda,
    Hombros,
    Brazos,
    Tronco,
    Gluteos,
    Piernas,
    Cuello,
}

impl Zona {
    pub const TODAS: [Zona; 8] = [
        Zona::Pecho,
        Zona::Espalda,
        Zona::Hombros,
        Zona::Brazos,
        Zona::Tronco,
        Zona::Gluteos,
        Zona::Piernas,
        Zona::Cuello,
    ];
}

/// La zona de un músculo del catálogo.
#[must_use]
pub fn zona(musculo: &str) -> Zona {
    match musculo {
        "chest" => Zona::Pecho,
        "lats" | "middle back" | "lower back" | "traps" => Zona::Espalda,
        "shoulders" => Zona::Hombros,
        "biceps" | "triceps" | "forearms" => Zona::Brazos,
        "abdominals" => Zona::Tronco,
        "glutes" | "abductors" => Zona::Gluteos,
        "neck" => Zona::Cuello,
        _ => Zona::Piernas,
    }
}

/// Un ejercicio del catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Ejercicio {
    pub id: String,
    pub nombre: String,
    /// El nombre está en el idioma de la interfaz (si no, es el original).
    pub traducido: bool,
    pub zonas: Vec<Zona>,
    /// Los músculos principales, como claves del catálogo.
    pub musculos: Vec<String>,
    pub equipo: Option<String>,
    pub nivel: String,
    pub fuerza: Option<String>,
    pub categoria: String,
    /// Se puede hacer en casa: sin máquinas, poleas ni barras.
    pub en_casa: bool,
    /// Se mide en segundos, no en repeticiones: planchas y estiramientos.
    pub por_tiempo: bool,
}

/// Lo que se sostiene se cuenta en segundos: «12 veces» de plancha no significa nada.
fn por_tiempo(s: &Semilla) -> bool {
    s.fuerza.as_deref() == Some("static") || s.categoria == "stretching"
}

fn de_semilla(s: &Semilla) -> Ejercicio {
    let i = idioma::actual();
    let propio = match i {
        Idioma::Es => s.es.as_ref(),
        Idioma::Pt => s.pt.as_ref(),
        Idioma::En => Some(&s.en),
    };
    let zonas: BTreeSet<Zona> = s.primarios.iter().map(|m| zona(m)).collect();
    Ejercicio {
        id: s.id.clone(),
        nombre: propio.unwrap_or(&s.en).clone(),
        traducido: propio.is_some(),
        zonas: zonas.into_iter().collect(),
        musculos: s.primarios.clone(),
        equipo: s.equipo.clone(),
        nivel: s.nivel.clone(),
        fuerza: s.fuerza.clone(),
        categoria: s.categoria.clone(),
        en_casa: en_casa(s.equipo.as_deref()),
        por_tiempo: por_tiempo(s),
    }
}

/// El nombre de un ejercicio en los tres idiomas y si se cuenta en segundos.
///
/// # Errors
///
/// [`ScError::Internal`] si el catálogo incorporado no se puede leer.
pub(crate) fn tres_nombres(id: &str) -> ScResult<(crate::cocina::TresIdiomas, bool)> {
    let s = catalogo()?.iter().find(|s| s.id == id);
    let en = s.map_or(id, |s| s.en.as_str());
    let o = |v: Option<&String>| v.map_or_else(|| en.to_owned(), Clone::clone);
    Ok((
        crate::cocina::TresIdiomas {
            es: o(s.and_then(|s| s.es.as_ref())),
            en: en.to_owned(),
            pt: o(s.and_then(|s| s.pt.as_ref())),
        },
        s.is_some_and(por_tiempo),
    ))
}

/// Los filtros del catálogo de ejercicios.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct FiltroEjercicios {
    pub consulta: Option<String>,
    pub zona: Option<Zona>,
    pub nivel: Option<String>,
    #[serde(default)]
    pub solo_casa: bool,
}

/// El catálogo filtrado, primero los traducidos y los de principiante. Cota: 120.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con una consulta de más de 80 caracteres.
pub fn ejercicios(f: &FiltroEjercicios) -> ScResult<Vec<Ejercicio>> {
    let q = f
        .consulta
        .as_deref()
        .map(|q| q.trim().to_lowercase())
        .unwrap_or_default();
    if q.chars().count() > 80 {
        return Err(ScError::InvalidInput);
    }
    let i = idioma::actual();
    // Se filtra sobre la semilla y el índice; solo los que pasan se convierten.
    let mut v: Vec<Ejercicio> = catalogo()?
        .iter()
        .zip(indice()?)
        .filter(|(s, _)| s.categoria != "olympic weightlifting" && s.categoria != "strongman")
        .filter(|(s, _)| {
            f.zona
                .is_none_or(|z| s.primarios.iter().any(|m| zona(m) == z))
        })
        .filter(|(s, _)| f.nivel.as_ref().is_none_or(|n| &s.nivel == n))
        .filter(|(s, _)| !f.solo_casa || en_casa(s.equipo.as_deref()))
        .filter(|(_, ix)| {
            if q.is_empty() {
                return true;
            }
            let nombre = match i {
                Idioma::Es => ix.es.as_ref().unwrap_or(&ix.en),
                Idioma::Pt => ix.pt.as_ref().unwrap_or(&ix.en),
                Idioma::En => &ix.en,
            };
            nombre.contains(&q) || ix.id.contains(&q)
        })
        .map(|(s, _)| de_semilla(s))
        .collect();
    v.sort_by(|a, b| {
        b.traducido
            .cmp(&a.traducido)
            .then((a.nivel != "beginner").cmp(&(b.nivel != "beginner")))
            .then(a.nombre.cmp(&b.nombre))
    });
    v.truncate(120);
    Ok(v)
}

/// Un ejercicio dentro de una rutina.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Bloque {
    pub ejercicio: String,
    /// 1 = lunes … 7 = domingo.
    pub dia: u8,
    pub series: u8,
    /// Repeticiones, o segundos en un ejercicio que se sostiene.
    pub repeticiones: u8,
    pub descanso_s: u16,
}

/// Una rutina semanal.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Rutina {
    pub id: i64,
    pub nombre: String,
    pub lugar: String,
    pub bloques: Vec<BloqueConNombre>,
    pub analisis: Analisis,
}

/// Un bloque con el nombre del ejercicio ya resuelto.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct BloqueConNombre {
    pub bloque: Bloque,
    pub nombre: String,
    pub zonas: Vec<Zona>,
    /// Sus repeticiones son segundos.
    pub por_tiempo: bool,
}

/// Series por zona y avisos de equilibrio, con el tiempo estimado por día.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Analisis {
    pub series_por_zona: Vec<SeriesZona>,
    pub empuje: u32,
    pub tiron: u32,
    /// Claves: `muchoEmpujePocaEspalda`, `muchoTironPocoPecho`, `sinPiernas`,
    /// `sinTronco`, `diaLargo`, `sinDescanso`.
    pub avisos: Vec<String>,
    /// Minutos estimados de lunes a domingo, lo mismo que dura la sesión guiada.
    pub minutos_por_dia: Vec<u32>,
}

/// Las series de una zona en la semana.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SeriesZona {
    pub zona: Zona,
    pub series: u32,
}

/// Segundos por repetición que se suponen al estimar la duración.
const SEGUNDOS_POR_REPETICION: u32 = 3;

/// El análisis de una semana de bloques.
///
/// # Errors
///
/// [`ScError::Internal`] si el catálogo no se puede leer.
pub fn analizar(bloques: &[Bloque]) -> ScResult<Analisis> {
    let cat = catalogo()?;
    let mut por_zona: BTreeMap<Zona, u32> = Zona::TODAS.iter().map(|z| (*z, 0)).collect();
    let (mut empuje, mut tiron) = (0u32, 0u32);
    let mut segundos = [0u32; 7];
    // Tras la última serie del día no hay nada para lo que descansar.
    let mut ultimo_descanso = [0u32; 7];
    for b in bloques {
        let Some(s) = cat.iter().find(|s| s.id == b.ejercicio) else {
            continue;
        };
        let series = u32::from(b.series);
        let zonas: BTreeSet<Zona> = s.primarios.iter().map(|m| zona(m)).collect();
        for z in zonas {
            *por_zona.entry(z).or_default() += series;
        }
        // Lo secundario cuenta la mitad: trabaja, pero no es el objetivo.
        let secundarias: BTreeSet<Zona> = s.secundarios.iter().map(|m| zona(m)).collect();
        for z in secundarias {
            *por_zona.entry(z).or_default() += series / 2;
        }
        match s.fuerza.as_deref() {
            Some("push") => empuje += series,
            Some("pull") => tiron += series,
            _ => {}
        }
        if let Some(d) = segundos.get_mut(usize::from(b.dia.saturating_sub(1))) {
            let cada = if por_tiempo(s) {
                1
            } else {
                SEGUNDOS_POR_REPETICION
            };
            *d += series * (u32::from(b.repeticiones) * cada + u32::from(b.descanso_s));
            if let Some(u) = ultimo_descanso.get_mut(usize::from(b.dia.saturating_sub(1))) {
                *u = u32::from(b.descanso_s);
            }
        }
    }
    let minutos: Vec<u32> = segundos
        .iter()
        .zip(ultimo_descanso)
        .map(|(s, descanso)| {
            if *s == 0 {
                0
            } else {
                ((s.saturating_sub(descanso) + 30) / 60).max(1)
            }
        })
        .collect();
    let serie = |z: Zona| por_zona.get(&z).copied().unwrap_or(0);
    let mut avisos = Vec::new();
    if !bloques.is_empty() {
        let espalda = serie(Zona::Espalda);
        if empuje >= 6
            && (espalda * 2 < serie(Zona::Pecho) + serie(Zona::Hombros) || tiron * 3 < empuje * 2)
        {
            avisos.push("muchoEmpujePocaEspalda".to_owned());
        }
        if tiron >= 6 && empuje * 3 < tiron * 2 {
            avisos.push("muchoTironPocoPecho".to_owned());
        }
        if serie(Zona::Piernas) + serie(Zona::Gluteos) == 0 {
            avisos.push("sinPiernas".to_owned());
        }
        if serie(Zona::Tronco) == 0 {
            avisos.push("sinTronco".to_owned());
        }
        if minutos.iter().any(|m| *m > 75) {
            avisos.push("diaLargo".to_owned());
        }
        if minutos.iter().all(|m| *m > 0) {
            avisos.push("sinDescanso".to_owned());
        }
    }
    Ok(Analisis {
        series_por_zona: por_zona
            .into_iter()
            .map(|(zona, series)| SeriesZona { zona, series })
            .collect(),
        empuje,
        tiron,
        avisos,
        minutos_por_dia: minutos,
    })
}

fn validar(b: &Bloque) -> ScResult<()> {
    let ok = (1..=7).contains(&b.dia)
        && (1..=10).contains(&b.series)
        && (1..=100).contains(&b.repeticiones)
        && b.descanso_s <= 600
        && catalogo()?.iter().any(|s| s.id == b.ejercicio);
    if ok {
        Ok(())
    } else {
        Err(ScError::InvalidInput)
    }
}

/// Las rutinas guardadas, con su análisis. Cota: 30.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn rutinas(db: &BaseDeDatos) -> ScResult<Vec<Rutina>> {
    let mut conn = db.conexion()?;
    let tx = db::lectura_coherente(&mut conn)?;
    let cabeceras: Vec<(i64, String, String)> = {
        let mut st = tx
            .prepare("SELECT id, nombre, lugar FROM esc_rutinas ORDER BY creada_en DESC LIMIT 30")
            .map_err(fallo)?;
        let v = st
            .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))
            .map_err(fallo)?
            .collect::<Result<_, _>>()
            .map_err(fallo)?;
        v
    };
    let cat = catalogo()?;
    let mut salida = Vec::with_capacity(cabeceras.len());
    for (id, nombre, lugar) in cabeceras {
        let mut st = tx
            .prepare(
                "SELECT ejercicio, dia, series, repeticiones, descanso_s FROM esc_rutina_ejercicios
                 WHERE rutina_id = ?1 ORDER BY dia, orden, id LIMIT 200",
            )
            .map_err(fallo)?;
        let bloques: Vec<Bloque> = st
            .query_map([id], |f| {
                Ok(Bloque {
                    ejercicio: f.get(0)?,
                    dia: f.get(1)?,
                    series: f.get(2)?,
                    repeticiones: f.get(3)?,
                    descanso_s: f.get(4)?,
                })
            })
            .map_err(fallo)?
            .collect::<Result<_, _>>()
            .map_err(fallo)?;
        let analisis = analizar(&bloques)?;
        salida.push(Rutina {
            id,
            nombre,
            lugar,
            analisis,
            bloques: bloques
                .into_iter()
                .map(|b| {
                    let e = cat.iter().find(|s| s.id == b.ejercicio).map(de_semilla);
                    BloqueConNombre {
                        nombre: e
                            .as_ref()
                            .map_or_else(|| b.ejercicio.clone(), |e| e.nombre.clone()),
                        por_tiempo: e.as_ref().is_some_and(|e| e.por_tiempo),
                        zonas: e.map(|e| e.zonas).unwrap_or_default(),
                        bloque: b,
                    }
                })
                .collect(),
        });
    }
    Ok(salida)
}

/// Crea o reemplaza una rutina entera. Devuelve su id.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con un nombre vacío, más de 60 bloques o un bloque
/// fuera de rango.
pub fn guardar(
    db: &BaseDeDatos,
    id: Option<i64>,
    nombre: &str,
    lugar: &str,
    bloques: &[Bloque],
) -> ScResult<i64> {
    let nombre = nombre.trim();
    if nombre.is_empty()
        || nombre.chars().count() > 60
        || bloques.len() > 60
        || !["casa", "gimnasio"].contains(&lugar)
    {
        return Err(ScError::InvalidInput);
    }
    for b in bloques {
        validar(b)?;
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let id = match id {
        Some(id) => {
            let n = tx
                .execute(
                    "UPDATE esc_rutinas SET nombre = ?1, lugar = ?2 WHERE id = ?3",
                    params![nombre, lugar, id],
                )
                .map_err(fallo)?;
            if n == 0 {
                return Err(ScError::NotFound);
            }
            tx.execute(
                "DELETE FROM esc_rutina_ejercicios WHERE rutina_id = ?1",
                [id],
            )
            .map_err(fallo)?;
            id
        }
        None => {
            tx.execute(
                "INSERT INTO esc_rutinas (nombre, lugar, creada_en) VALUES (?1, ?2, ?3)",
                params![nombre, lugar, fechas::texto(fechas::ahora())],
            )
            .map_err(fallo)?;
            tx.last_insert_rowid()
        }
    };
    for (orden, b) in bloques.iter().enumerate() {
        tx.execute(
            "INSERT INTO esc_rutina_ejercicios (rutina_id, dia, ejercicio, series, repeticiones, descanso_s, orden)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, b.dia, b.ejercicio, b.series, b.repeticiones, b.descanso_s, i64::try_from(orden).unwrap_or(0)],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// Borra una rutina.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute("DELETE FROM esc_rutinas WHERE id = ?1", [id])
        .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

/// Lleva los días de entreno de una rutina al protocolo semanal compartido con
/// el teléfono (`protocol_plans.workout_slots_json`, formato del teléfono:
/// `{"days":[1,3,5],"time":"morning"}`). La sincronización lo hace llegar sola
/// en el siguiente intercambio. Conserva la hora que ya hubiera.
///
/// # Errors
///
/// [`ScError::NotFound`] si la rutina no existe o no tiene ejercicios.
pub fn al_protocolo(db: &BaseDeDatos, id: i64) -> ScResult<Vec<u8>> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let dias: Vec<u8> = {
        let mut st = tx
            .prepare(
                "SELECT DISTINCT dia FROM esc_rutina_ejercicios WHERE rutina_id = ?1 ORDER BY dia",
            )
            .map_err(fallo)?;
        let v = st
            .query_map([id], |f| f.get(0))
            .map_err(fallo)?
            .collect::<Result<_, _>>()
            .map_err(fallo)?;
        v
    };
    if dias.is_empty() {
        return Err(ScError::NotFound);
    }
    let actual: Option<(i64, String)> = tx
        .query_row(
            "SELECT id, workout_slots_json FROM protocol_plans WHERE is_current_active = 1 ORDER BY id LIMIT 1",
            [],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .optional()
        .map_err(fallo)?;
    let hora = actual
        .as_ref()
        .and_then(|(_, j)| serde_json::from_str::<serde_json::Value>(j).ok())
        .and_then(|v| v.get("time").and_then(|t| t.as_str()).map(str::to_owned))
        .filter(|t| ["morning", "afternoon", "evening"].contains(&t.as_str()))
        .unwrap_or_else(|| "morning".to_owned());
    let json = serde_json::json!({ "days": dias, "time": hora }).to_string();
    let ahora = fechas::texto(fechas::ahora());
    match actual {
        Some((pid, _)) => tx.execute(
            "UPDATE protocol_plans SET workout_slots_json = ?1, updated_at = ?2 WHERE id = ?3",
            params![json, ahora, pid],
        ),
        None => tx.execute(
            "INSERT INTO protocol_plans (workout_slots_json, updated_at) VALUES (?1, ?2)",
            params![json, ahora],
        ),
    }
    .map_err(fallo)?;
    tx.commit().map_err(fallo)?;
    Ok(dias)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(ejercicio: &str, dia: u8, series: u8) -> Bloque {
        Bloque {
            ejercicio: ejercicio.into(),
            dia,
            series,
            repeticiones: 10,
            descanso_s: 60,
        }
    }

    #[test]
    fn el_catalogo_tiene_mas_de_ochocientos_y_filtra_por_zona_y_casa() {
        assert!(catalogo().unwrap().len() > 800);
        let pecho = ejercicios(&FiltroEjercicios {
            zona: Some(Zona::Pecho),
            solo_casa: true,
            ..FiltroEjercicios::default()
        })
        .unwrap();
        assert!(!pecho.is_empty());
        assert!(pecho
            .iter()
            .all(|e| e.zonas.contains(&Zona::Pecho) && e.en_casa));
        assert!(pecho[0].traducido, "los comunes y traducidos van primero");
    }

    #[test]
    fn mucho_empuje_y_poca_espalda_se_avisa_en_palabras_sencillas() {
        let semana = vec![
            b("Pushups", 1, 4),
            b("Dumbbell_Bench_Press", 1, 4),
            b("Dumbbell_Shoulder_Press", 3, 4),
            b("Bench_Dips", 3, 3),
        ];
        let a = analizar(&semana).unwrap();
        assert!(a.empuje > a.tiron);
        assert!(a.avisos.contains(&"muchoEmpujePocaEspalda".to_owned()));
        assert!(a.avisos.contains(&"sinPiernas".to_owned()));
        // 4 series × (10 × 3 s + 60 s) = 6 min; dos ejercicios = 12, sin el último descanso.
        assert_eq!(a.minutos_por_dia[0], 11);
        assert_eq!(a.minutos_por_dia[1], 0);
    }

    #[test]
    fn una_plancha_se_cuenta_en_segundos() {
        // 3 series × (30 s + 60 s) sin el último descanso = 3,5 min, que se redondea a 4.
        let plancha = Bloque {
            repeticiones: 30,
            ..b("Plank", 1, 3)
        };
        assert_eq!(analizar(&[plancha]).unwrap().minutos_por_dia[0], 4);
        let hay = |id: &str| {
            let s = catalogo().unwrap().iter().find(|s| s.id == id).unwrap();
            por_tiempo(s)
        };
        assert!(hay("Plank") && hay("Childs_Pose"));
        assert!(!hay("Pushups"));
    }

    #[test]
    fn una_rutina_se_guarda_y_lleva_sus_dias_al_protocolo_del_telefono() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let id = guardar(
            &db,
            None,
            "Casa",
            "casa",
            &[
                b("Pushups", 1, 3),
                b("Bodyweight_Squat", 3, 3),
                b("Plank", 5, 2),
            ],
        )
        .unwrap();
        assert_eq!(rutinas(&db).unwrap()[0].bloques.len(), 3);
        assert_eq!(al_protocolo(&db, id).unwrap(), vec![1, 3, 5]);
        let json: String = db
            .conexion()
            .unwrap()
            .query_row(
                "SELECT workout_slots_json FROM protocol_plans WHERE is_current_active = 1",
                [],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(json, r#"{"days":[1,3,5],"time":"morning"}"#);
        assert_eq!(
            guardar(&db, None, "X", "casa", &[b("No_Existe", 1, 3)]),
            Err(ScError::InvalidInput)
        );
    }
}
