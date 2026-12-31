//! Integración con NB Hub 1.1 por los módulos removibles de `nb-suite` (contrato
//! `integracion-suite.md` de NB Hub, versión [`nb_suite::CONTRATO`]).
//!
//! NB SelfCare publica en el **buzón del tablero** lo que el widget «Metas» de NB Hub muestra
//! (metas del día, hábitos, anillo del día, racha y estado de las copias) y sus hitos para la
//! **Agenda de Vida**; atiende las órdenes `abrir` y `buscar` y responde a **NB Spotlight** con
//! alimentos, recetas y ejercicios de su catálogo. NB Hub nunca abre la base de NB SelfCare:
//! solo lee lo que esta decide publicar.
//!
//! Qué se publica y qué no (privacidad, Constitución): agregados del día y metas, nunca
//! tratamientos, tomas, síntomas, diario ni cifras corporales. La agenda solo lleva chequeos
//! preventivos y el fin previsto del ayuno en curso.
//!
//! Sin NB Hub instalado no pasa nada: el buzón es una carpeta local que nadie lee. Con un
//! perfil de prueba aislado (`NB_SELFCARE_TEST_DIR`) no se publica en el buzón real salvo que
//! `NB_TABLERO_DIR` apunte a otro sitio.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use chrono::TimeZone;
use nb_suite::agenda::Evento;
use nb_suite::spotlight::{Consulta, Resultado};
use nb_suite::tablero::{self, Instantanea, Orden};
use serde::Serialize;
use serde_json::{json, Value};
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::ScResult;
use crate::idioma::t;

/// Identificador de NB SelfCare en la suite.
pub const APP: &str = "nb.selfcare";
/// Acciones que NB SelfCare acepta por el buzón.
pub const ACCIONES: [&str; 2] = ["abrir", "buscar"];
/// Prefijo de las rutas internas que entiende `abrir` y que devuelve Spotlight.
pub const ESQUEMA: &str = "nb-selfcare://";

/// Última publicación correcta (segundos UNIX), para Ajustes.
static ULTIMA_PUBLICACION: AtomicU64 = AtomicU64::new(0);

/// Carpeta del buzón, o `None` si no hay o si es un perfil de prueba sin buzón propio.
#[must_use]
pub fn carpeta() -> Option<PathBuf> {
    let prueba = std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty());
    let propio = std::env::var_os("NB_TABLERO_DIR").is_some_and(|v| !v.is_empty());
    if prueba && !propio {
        return None;
    }
    tablero::carpeta()
}

fn ahora_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn local_a_unix(n: chrono::NaiveDateTime) -> Option<u64> {
    chrono::Local
        .from_local_datetime(&n)
        .earliest()
        .and_then(|d| u64::try_from(d.timestamp()).ok())
}

/// Medianoche UTC del día: así NB Hub muestra exactamente esa fecha como día completo.
fn dia_a_unix(dia: chrono::NaiveDate) -> Option<u64> {
    dia.and_hms_opt(0, 0, 0)
        .and_then(|n| u64::try_from(n.and_utc().timestamp()).ok())
}

fn redondear(v: f64, decimales: i32) -> f64 {
    let f = 10f64.powi(decimales);
    (v * f).round() / f
}

fn proporcion(valor: f64, meta: f64) -> f64 {
    if meta > 0.0 && valor.is_finite() {
        redondear((valor / meta).clamp(0.0, 1.0), 3)
    } else {
        0.0
    }
}

fn nombre_chequeo(clave: &str) -> &'static str {
    match clave {
        "dental" => t("Odontología", "Dentist", "Dentista"),
        "general" => t(
            "Consulta de medicina general",
            "General practitioner visit",
            "Consulta de clínica geral",
        ),
        "vision" => t("Optometría (vista)", "Eye test", "Exame de vista"),
        "blood_pressure" => t(
            "Toma de tensión arterial",
            "Blood pressure check",
            "Medição da pressão arterial",
        ),
        "lipids_glucose" => t(
            "Colesterol y glucosa en sangre",
            "Blood cholesterol and glucose",
            "Colesterol e glicose no sangue",
        ),
        "cervical" => t(
            "Citología o prueba de VPH",
            "Smear test or HPV test",
            "Papanicolau ou teste de HPV",
        ),
        "mammography" => t("Mamografía", "Mammogram", "Mamografia"),
        "prostate" => t(
            "Próstata (PSA y tacto)",
            "Prostate (PSA and exam)",
            "Próstata (PSA e toque)",
        ),
        "colorectal" => t(
            "Sangre oculta en heces (colon)",
            "Faecal occult blood (bowel)",
            "Sangue oculto nas fezes (intestino)",
        ),
        "bone_density" => t(
            "Densitometría ósea",
            "Bone density scan",
            "Densitometria óssea",
        ),
        "flu_vaccine" => t("Vacuna de la influenza", "Flu vaccine", "Vacina da gripe"),
        "tetanus" => t(
            "Refuerzo de tétanos (Td)",
            "Tetanus booster (Td)",
            "Reforço do tétano (dT)",
        ),
        _ => t(
            "Chequeo preventivo",
            "Preventive check-up",
            "Check-up preventivo",
        ),
    }
}

/// Los hitos con fecha para la Agenda de Vida: chequeos preventivos activos con próxima
/// fecha y el fin previsto del ayuno en curso.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn agenda(db: &BaseDeDatos) -> ScResult<Vec<Evento>> {
    let conn = db.conexion()?;
    let mut v = Vec::new();
    for c in crate::cuidado::chequeos(&conn)?
        .into_iter()
        .filter(|c| c.activo)
    {
        let Some(inicio) = c
            .proximo
            .as_deref()
            .and_then(crate::fechas::de_clave)
            .and_then(dia_a_unix)
        else {
            continue;
        };
        let nombre = c
            .nombre
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| nombre_chequeo(&c.clave).to_owned());
        v.push(Evento {
            uid: format!("chequeo-{}-{}", c.id, c.proximo.unwrap_or_default()),
            app: APP.into(),
            titulo: format!("NB SelfCare · {nombre}"),
            descripcion: t(
                "Chequeo preventivo recomendado.",
                "Recommended preventive check-up.",
                "Check-up preventivo recomendado.",
            )
            .into(),
            inicio,
            fin: None,
            dia_completo: true,
        });
    }
    let ayuno: Option<(i64, i64, String)> = rusqlite::OptionalExtension::optional(conn.query_row(
        "SELECT id, target_hours, started_at FROM fasting_sessions
         WHERE actual_ended_at IS NULL ORDER BY started_at DESC LIMIT 1",
        [],
        |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
    ))
    .map_err(crate::db::fallo)?;
    if let Some((id, horas, inicio)) = ayuno {
        if let Some(inicio) = crate::fechas::leer(&inicio).and_then(local_a_unix) {
            let fin = inicio + u64::try_from(horas.clamp(1, 168)).unwrap_or(16) * 3600;
            v.push(Evento {
                uid: format!("ayuno-{id}"),
                app: APP.into(),
                titulo: format!(
                    "NB SelfCare · {}",
                    t("Ayuno en curso", "Fast in progress", "Jejum em andamento")
                ),
                descripcion: t(
                    "Termina cuando llegas a tu meta de horas.",
                    "Ends when you reach your target hours.",
                    "Termina quando você chega à sua meta de horas.",
                )
                .into(),
                inicio,
                fin: Some(fin),
                dia_completo: false,
            });
        }
    }
    // Tomas del día, solo si la persona lo encendió: título genérico, sin nombre ni dosis.
    if crate::puentes::activo(db, crate::puentes::Puente::AgendaTomas) {
        let hoy = crate::fechas::hoy();
        for toma in crate::cuidado::tomas_del_dia(&conn, hoy)?
            .into_iter()
            .filter(|t| t.estado == "pending")
        {
            let Some(minutos) = toma.hora else { continue };
            let Some(inicio) = hoy
                .and_hms_opt(0, 0, 0)
                .map(|n| n + chrono::Duration::minutes(minutos))
                .and_then(local_a_unix)
            else {
                continue;
            };
            v.push(Evento {
                uid: format!(
                    "toma-{}-{}-{minutos}",
                    toma.tratamiento,
                    crate::fechas::clave(hoy)
                ),
                app: APP.into(),
                titulo: format!(
                    "NB SelfCare · {}",
                    t(
                        "Toma de medicamento",
                        "Medication dose",
                        "Dose de medicamento"
                    )
                ),
                descripcion: t(
                    "Ábrela en NB SelfCare para marcarla.",
                    "Open NB SelfCare to mark it.",
                    "Abra o NB SelfCare para marcá-la.",
                )
                .into(),
                inicio,
                fin: None,
                dia_completo: false,
            });
        }
    }
    v.truncate(64);
    Ok(v)
}

/// `datos` de la instantánea según el esquema `nb.selfcare` del contrato, con los campos
/// añadidos `anillo`, `rachaDias` y `ayunoHoras` (añadir campos es compatible).
///
/// # Errors
///
/// Los de almacenamiento.
pub fn datos(db: &BaseDeDatos, copia: Option<Value>) -> ScResult<Value> {
    let h = crate::hoy::hoy(db)?;
    let musica = crate::puentes::escucha_sound(db);
    let leer = crate::puentes::lectura_books(db);
    let mut metas = Vec::new();
    let mut partes = Vec::new();
    if let (Some(p), Some(m)) = (&h.perfil, &h.metas) {
        let mut meta = |clave: &str, nombre: &str, valor: f64, objetivo: f64, unidad: &str| {
            if objetivo > 0.0 {
                metas.push(json!({
                    "nombre": nombre,
                    "progreso": redondear(valor, 1),
                    "objetivo": redondear(objetivo, 1),
                    "unidad": unidad,
                }));
                partes.push(json!({ "clave": clave, "progreso": proporcion(valor, objetivo) }));
            }
        };
        meta(
            "kcal",
            t("Calorías", "Calories", "Calorias"),
            h.totales.kcal,
            m.kcal as f64,
            "kcal",
        );
        meta(
            "proteina",
            t("Proteína", "Protein", "Proteína"),
            h.totales.proteina,
            m.proteina_g,
            "g",
        );
        meta(
            "agua",
            t("Agua", "Water", "Água"),
            h.agua_ml as f64,
            p.agua_meta_ml as f64,
            "ml",
        );
        if let Some(n) = &h.noche {
            meta(
                "sueno",
                t("Sueño", "Sleep", "Sono"),
                n.minutos as f64 / 60.0,
                p.sueno_meta_h,
                "h",
            );
        }
        if h.habitos_del_dia > 0 {
            partes.push(json!({
                "clave": "habitos",
                "progreso": proporcion(h.habitos_hechos as f64, h.habitos_del_dia as f64),
            }));
        }
    }
    let progreso = if partes.is_empty() {
        0.0
    } else {
        let suma: f64 = partes
            .iter()
            .filter_map(|p| p.get("progreso").and_then(Value::as_f64))
            .sum();
        redondear(suma / partes.len() as f64, 3)
    };
    let mut d = json!({
        "metas": metas,
        "habitosHoy": {
            // «Leer» ya viene contado en `hoy` (lo marca NB Books); la música, no.
            "hechos": h.habitos_hechos + i64::from(musica.as_ref().is_some_and(|m| m.hecho)),
            "total": h.habitos_del_dia + i64::from(musica.is_some()),
        },
        "musicaHoy": musica,
        "lecturaHoy": leer,
        "anillo": { "progreso": progreso, "partes": partes },
        "rachaDias": h.nibi.as_ref().map_or(0, |n| n.racha),
        "ayunoHoras": h.horas_de_ayuno.map(|x| redondear(x, 1)),
        "agenda": agenda(db)?,
    });
    if let (Some(c), Some(o)) = (copia, d.as_object_mut()) {
        o.insert("copia".into(), c);
    }
    Ok(d)
}

/// `copia` del contrato: última copia automática (segundos UNIX) y su frecuencia.
#[must_use]
pub fn copia(db: &BaseDeDatos, rutas: &crate::paths::Rutas) -> Option<Value> {
    let dias = crate::copia::leer_frecuencia(&*db.conexion().ok()?).ok()?;
    let frecuencia = match dias {
        0 => "desactivada",
        1 => "diaria",
        7 => "semanal",
        _ => "mensual",
    };
    let ultima = std::fs::read_dir(rutas.copias())
        .ok()?
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|n| n.starts_with("automatica-") && n.ends_with(".sqlite"))
        })
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .max()
        .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    // La copia cifrada `.nbbackup`, si existe, es la más reciente que cuenta.
    let cifrada = crate::copia_cifrada::ultima(rutas);
    let ultima = match (ultima, cifrada) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    Some(json!({ "ultima": ultima, "frecuencia": frecuencia }))
}

/// Resultados de NB Spotlight: alimentos, recetas y ejercicios del catálogo local.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn buscar(db: &BaseDeDatos, consulta: &Consulta) -> ScResult<Vec<Resultado>> {
    let q = crate::precios_capital::clave(&consulta.texto);
    let puntuar = |nombre: &str| -> f32 {
        let n = crate::precios_capital::clave(nombre);
        if n == q {
            1.0
        } else if n.starts_with(&q) {
            0.85
        } else if n.contains(&q) {
            0.7
        } else {
            0.5
        }
    };
    let limite = usize::from(consulta.limite);
    let mut v = Vec::new();
    {
        let conn = db.conexion()?;
        for a in crate::comida::buscar(&conn, &consulta.texto, 5)? {
            v.push(Resultado {
                app: APP.into(),
                tipo: "alimento".into(),
                puntuacion: puntuar(&a.nombre),
                detalle: format!("{} kcal / {}", a.kcal.round(), a.porcion),
                accion: format!("{ESQUEMA}comida/{}", a.id),
                titulo: a.nombre,
            });
        }
    }
    let filtro = crate::cocina::FiltroRecetas {
        consulta: Some(consulta.texto.chars().take(80).collect()),
        momento: None,
        max_minutos: None,
        min_proteina: None,
        max_kcal: None,
        max_dificultad: None,
        max_costo: None,
        por_despensa: false,
    };
    for r in crate::cocina::recetas(db, &filtro)?.into_iter().take(5) {
        v.push(Resultado {
            app: APP.into(),
            tipo: "receta".into(),
            puntuacion: puntuar(&r.nombre),
            detalle: format!("{} min · {} kcal", r.minutos, r.kcal.round()),
            accion: format!("{ESQUEMA}cocina/{}", r.id),
            titulo: r.nombre,
        });
    }
    let filtro = crate::rutinas::FiltroEjercicios {
        consulta: Some(consulta.texto.chars().take(80).collect()),
        ..Default::default()
    };
    for e in crate::rutinas::ejercicios(&filtro)?.into_iter().take(5) {
        v.push(Resultado {
            app: APP.into(),
            tipo: "ejercicio".into(),
            puntuacion: puntuar(&e.nombre),
            detalle: t("Ejercicio", "Exercise", "Exercício").into(),
            accion: format!("{ESQUEMA}rutinas/{}", e.id),
            titulo: e.nombre,
        });
    }
    for r in &mut v {
        r.titulo = r.titulo.chars().take(300).collect();
        r.detalle = r.detalle.chars().take(200).collect();
    }
    Ok(nb_suite::spotlight::fusionar(consulta, vec![v])
        .into_iter()
        .take(limite)
        .collect())
}

/// Lo que la ventana debe abrir tras una orden `abrir`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct DestinoSuite {
    /// Ruta de la interfaz (`/cocina`, `/comida`…), siempre de la lista cerrada.
    pub ruta: String,
    /// Búsqueda contextual que la vista debe mostrar, si la hay.
    pub busqueda: Option<String>,
    /// `alimentos`, `recetas` o `ejercicios`.
    pub alcance: Option<String>,
}

/// Traduce una ruta interna (`nb-selfcare://cocina/<id>`) o un texto de búsqueda a un
/// destino de la interfaz. Solo admite las secciones conocidas; lo demás abre Hoy.
#[must_use]
pub fn destino(argumento: Option<&Value>, db: Option<&BaseDeDatos>) -> DestinoSuite {
    let texto = argumento.and_then(|a| {
        a.as_str().map(str::to_owned).or_else(|| {
            ["ruta", "accion", "texto"]
                .iter()
                .find_map(|k| a.get(*k).and_then(Value::as_str).map(str::to_owned))
        })
    });
    let hoy = DestinoSuite {
        ruta: "/".into(),
        busqueda: None,
        alcance: None,
    };
    let Some(texto) = texto.filter(|t| t.len() <= 1024) else {
        return hoy;
    };
    let Some(resto) = texto.strip_prefix(ESQUEMA) else {
        // Un texto suelto es una búsqueda de alimentos.
        let limpio: String = texto.trim().chars().take(120).collect();
        return if limpio.is_empty() {
            hoy
        } else {
            DestinoSuite {
                ruta: "/comida".into(),
                busqueda: Some(limpio),
                alcance: Some("alimentos".into()),
            }
        };
    };
    // Forma del contrato 1.1: `nb-selfcare://<vista>/<id>`; también se admite `?clave=id`.
    if resto
        .bytes()
        .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
    {
        return hoy;
    }
    let (seccion, consulta) = resto.split_once('?').unwrap_or((resto, ""));
    let (seccion, id) = seccion.split_once('/').unwrap_or((seccion, ""));
    let (clave, valor) = if id.is_empty() {
        consulta.split_once('=').unwrap_or(("", ""))
    } else {
        let clave = match seccion {
            "comida" => "alimento",
            "cocina" => "receta",
            "rutinas" => "ejercicio",
            _ => "",
        };
        (clave, id)
    };
    let ruta = match seccion {
        "comida" | "cocina" | "rutinas" | "cuerpo" | "cuidado" | "ayuno" | "perfil" | "semana"
        | "movimiento" | "calma" | "libre" | "anio" => {
            format!("/{seccion}")
        }
        _ => return hoy,
    };
    // El nombre (no el id) es lo que la búsqueda contextual de cada vista entiende.
    let busqueda = match (clave, db) {
        ("receta", Some(db)) => crate::cocina::recetas(
            db,
            &crate::cocina::FiltroRecetas {
                consulta: None,
                momento: None,
                max_minutos: None,
                min_proteina: None,
                max_kcal: None,
                max_dificultad: None,
                max_costo: None,
                por_despensa: false,
            },
        )
        .ok()
        .and_then(|v| v.into_iter().find(|r| r.id == valor).map(|r| r.nombre)),
        ("ejercicio", _) => crate::rutinas::ejercicios(&Default::default())
            .ok()
            .and_then(|v| v.into_iter().find(|e| e.id == valor).map(|e| e.nombre)),
        ("alimento", Some(db)) => valor.parse::<i64>().ok().and_then(|id| {
            db.conexion()
                .ok()?
                .query_row("SELECT name FROM food_items WHERE id = ?1", [id], |f| {
                    f.get::<_, String>(0)
                })
                .ok()
        }),
        _ => None,
    };
    let alcance = match clave {
        "receta" => Some("recetas"),
        "ejercicio" => Some("ejercicios"),
        "alimento" => Some("alimentos"),
        _ => None,
    };
    DestinoSuite {
        ruta,
        alcance: busqueda.as_ref().and(alcance).map(str::to_owned),
        busqueda,
    }
}

/// Estado del tablero para Ajustes → NB Hub.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoSuite {
    /// Versión del contrato de integración que implementa esta copia.
    pub contrato: String,
    pub modulos: ModulosSuite,
    /// Hay carpeta de buzón (falso en perfiles de prueba aislados).
    pub tablero: bool,
    /// Última publicación correcta en el tablero (segundos UNIX).
    #[ts(type = "number | null")]
    pub ultima_publicacion: Option<u64>,
    pub precios: crate::precios_capital::EstadoPrecios,
    pub copia_cifrada: crate::copia_cifrada::EstadoCopiaCifrada,
    /// Funciones con otras apps de la suite (todas opcionales).
    pub puentes: Vec<crate::puentes::EstadoPuente>,
    /// Metas de ahorro de NB Capital (vacío si la función está apagada).
    pub metas_capital: Vec<crate::puentes::MetaAhorro>,
    /// Música de hoy desde NB Sound (hábito opcional).
    pub escucha_sound: Option<crate::puentes::EscuchaHoy>,
    /// Lectura de hoy desde NB Books (hábito «Leer», opcional).
    pub lectura_books: Option<crate::puentes::LecturaHoy>,
}

/// Módulos de NB Hub compilados en esta copia (`nb_suite::modulos`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ModulosSuite {
    pub mesh: bool,
    pub copias: bool,
    pub modelos: bool,
    pub continuidad: bool,
    pub entrada: bool,
}

#[must_use]
pub fn estado(db: &BaseDeDatos, rutas: &crate::paths::Rutas) -> EstadoSuite {
    let m = nb_suite::modulos();
    let ultima = ULTIMA_PUBLICACION.load(Ordering::Relaxed);
    EstadoSuite {
        contrato: nb_suite::CONTRATO.into(),
        modulos: ModulosSuite {
            mesh: m.mesh,
            copias: m.copias,
            modelos: m.modelos,
            continuidad: m.continuidad,
            entrada: m.entrada,
        },
        tablero: carpeta().is_some(),
        ultima_publicacion: (ultima > 0).then_some(ultima),
        precios: crate::precios_capital::EstadoPrecios::de(
            crate::precios_capital::leer().as_deref(),
        ),
        copia_cifrada: crate::copia_cifrada::estado(db, rutas),
        puentes: crate::puentes::estados(db),
        metas_capital: crate::puentes::metas_capital(db),
        escucha_sound: crate::puentes::escucha_sound(db),
        lectura_books: crate::puentes::lectura_books(db),
    }
}

/// El servicio: publica la instantánea cuando cambia (como mucho una vez por segundo) y
/// atiende órdenes y consultas de Spotlight cada 500 ms, en un hilo propio.
pub fn iniciar(app: tauri::AppHandle, db: BaseDeDatos, rutas: crate::paths::Rutas) {
    let Some(dir) = carpeta() else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("nb-suite".into())
        .spawn(move || bucle(&app, &db, &rutas, &dir));
}

fn bucle(
    app: &tauri::AppHandle,
    db: &BaseDeDatos,
    rutas: &crate::paths::Rutas,
    dir: &std::path::Path,
) {
    use tauri::Emitter;
    let mut ultimo: Option<Value> = None;
    let mut revision: u64 = 0;
    let mut vuelta: u32 = 0;
    let mut puentes = std::collections::HashMap::new();
    loop {
        // Los puentes con otras apps (todos opcionales) se revisan cada 10 s.
        if vuelta.is_multiple_of(20) {
            crate::puentes::sincronizar(db, &mut puentes);
        }
        // Los hitos, una vez por minuto y solo si están encendidos (de fábrica, no).
        if vuelta.is_multiple_of(120) {
            if let Err(e) = crate::hitos::escribir(db, &rutas.datos) {
                tracing::warn!(codigo = e.code(), "no se pudieron guardar los hitos");
            }
        }
        // Los datos se recalculan cada 3 s y se publican solo si cambiaron.
        if vuelta.is_multiple_of(6) {
            match datos(db, copia(db, rutas)) {
                Ok(d) if ultimo.as_ref() != Some(&d) => {
                    revision += 1;
                    let i = Instantanea {
                        app: APP.into(),
                        revision,
                        actualizado: ahora_unix(),
                        datos: d.clone(),
                        acciones: ACCIONES.iter().map(|a| (*a).to_owned()).collect(),
                    };
                    match tablero::publicar(dir, &i) {
                        Ok(()) => {
                            ULTIMA_PUBLICACION.store(i.actualizado, Ordering::Relaxed);
                            ultimo = Some(d);
                        }
                        Err(e) => tracing::warn!(codigo = %e, "no se pudo publicar en el tablero"),
                    }
                }
                Ok(_) => {}
                Err(e) => tracing::warn!(codigo = e.code(), "no se pudo preparar el tablero"),
            }
        }
        if let Some(c) = nb_suite::spotlight::tomar_consulta(dir, APP) {
            let resultados = Consulta::nueva(&c.texto, c.limite)
                .map(|c| buscar(db, &c).unwrap_or_default())
                .unwrap_or_default();
            if nb_suite::spotlight::responder(dir, APP, &resultados).is_err() {
                tracing::warn!("no se pudo responder a NB Spotlight");
            }
        }
        if let Some(o) = tablero::tomar_orden(dir, APP) {
            if let Some(d) = atender(&o, db) {
                crate::bandeja::mostrar(app);
                let _ = app.emit("suite:abrir", d);
            }
        }
        vuelta = vuelta.wrapping_add(1);
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Valida una orden del buzón. Solo las acciones anunciadas; la orden caducada (más de dos
/// minutos) se descarta para no abrir la ventana por algo que la persona ya no espera.
#[must_use]
pub fn atender(o: &Orden, db: &BaseDeDatos) -> Option<DestinoSuite> {
    if !ACCIONES.contains(&o.accion.as_str()) || ahora_unix().saturating_sub(o.creada) > 120 {
        return None;
    }
    Some(destino(o.argumento.as_ref(), Some(db)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    #[test]
    fn los_datos_siguen_el_esquema_de_selfcare_sin_datos_sensibles() {
        let db = base_con_perfil();
        crate::comida::beber(&db, 500).unwrap();
        let d = datos(&db, Some(json!({"ultima": 1, "frecuencia": "semanal"}))).unwrap();
        let metas = d["metas"].as_array().unwrap();
        assert!(metas
            .iter()
            .any(|m| m["unidad"] == "ml" && m["progreso"] == 500.0));
        for m in metas {
            for campo in ["nombre", "progreso", "objetivo", "unidad"] {
                assert!(m.get(campo).is_some(), "falta {campo}");
            }
        }
        assert!(d["habitosHoy"]["total"].is_number());
        let p = d["anillo"]["progreso"].as_f64().unwrap();
        assert!((0.0..=1.0).contains(&p));
        assert_eq!(d["copia"]["frecuencia"], "semanal");
        let texto = d.to_string();
        for sensible in ["peso", "tratamiento", "toma", "diario", "sintoma"] {
            assert!(!texto.contains(sensible), "{sensible} no debe publicarse");
        }
        // Lo publicado cabe en el buzón y la instantánea es válida para nb-suite.
        let dir = std::env::temp_dir().join(format!("sc-tablero-{}", std::process::id()));
        let i = Instantanea {
            app: APP.into(),
            revision: 1,
            actualizado: 1,
            datos: d,
            acciones: ACCIONES.iter().map(|a| (*a).to_owned()).collect(),
        };
        tablero::publicar(&dir, &i).unwrap();
        assert_eq!(tablero::leer_todas(&dir), vec![i]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn la_agenda_lleva_chequeos_con_fecha_y_el_fin_del_ayuno() {
        let db = base_con_perfil();
        {
            let conn = db.conexion().unwrap();
            crate::cuidado::sembrar_chequeos(&conn).unwrap();
        }
        crate::ayuno::empezar(&db, "16:8", 16, 0).unwrap();
        let a = agenda(&db).unwrap();
        assert!(a.iter().all(|e| e.app == APP && !e.uid.is_empty()));
        let ayuno = a.iter().find(|e| e.uid.starts_with("ayuno-")).unwrap();
        assert_eq!(ayuno.fin.unwrap() - ayuno.inicio, 16 * 3600);
        // NB Hub los acepta todos: ninguno se pierde al reunir la Agenda de Vida.
        assert_eq!(nb_suite::agenda::proximos(a.clone(), 0, 50).len(), a.len());
    }

    #[test]
    fn spotlight_responde_con_rutas_propias_validas() {
        let db = base_con_perfil();
        let c = Consulta::nueva("arroz", 10).unwrap();
        let r = buscar(&db, &c).unwrap();
        assert!(!r.is_empty());
        assert!(r.len() <= 10);
        assert!(r
            .iter()
            .all(|x| x.accion.starts_with(ESQUEMA) && x.app == APP));
        // `fusionar` de NB Hub no descarta ninguno: todos son válidos para el contrato.
        assert_eq!(
            nb_suite::spotlight::fusionar(&c, vec![r.clone()]).len(),
            r.len()
        );
    }

    #[test]
    fn abrir_solo_lleva_a_secciones_conocidas() {
        assert_eq!(destino(None, None).ruta, "/");
        assert_eq!(
            destino(Some(&json!("nb-selfcare://../../etc")), None).ruta,
            "/"
        );
        assert_eq!(
            destino(Some(&json!("https://ejemplo")), None).ruta,
            "/comida"
        );
        let d = destino(Some(&json!({"ruta": "nb-selfcare://cuidado"})), None);
        assert_eq!((d.ruta.as_str(), d.busqueda), ("/cuidado", None));
        let d = destino(Some(&json!("avena")), None);
        assert_eq!(d.busqueda.as_deref(), Some("avena"));
    }

    #[test]
    fn una_orden_no_anunciada_o_vieja_no_abre_nada() {
        let db = base_con_perfil();
        let orden = |accion: &str, creada: u64| Orden {
            id: "1".into(),
            accion: accion.into(),
            argumento: None,
            creada,
        };
        assert!(atender(&orden("borrar", ahora_unix()), &db).is_none());
        assert!(atender(&orden("abrir", 1), &db).is_none());
        assert!(atender(&orden("abrir", ahora_unix()), &db).is_some());
    }
}
