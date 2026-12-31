//! Funciones entre NB SelfCare y las demás apps de la suite NB (NB Capital, NB Sound,
//! NB Books), por archivos de solo lectura en la carpeta común `nb-digital/puentes/`.
//!
//! Reglas comunes:
//! * **Todas apagadas de fábrica.** Cada una se enciende en Ajustes → NB Hub.
//! * **Solo con la otra app instalada.** Si no está, la opción sigue apagada y deshabilitada
//!   y se explica qué hace falta; si se desinstala después, la función deja de aplicarse sola.
//! * **Cada app es dueña de sus datos.** NB SelfCare solo escribe en
//!   `puentes/nb.selfcare/` y solo lee el puente de precios de NB Capital. Nunca se abre la
//!   base de otra app, y apagar una función borra su archivo.
//! * **Nunca datos clínicos.** Ni tratamientos, ni síntomas, ni diario, ni medidas del cuerpo.
//!
//! Detección de instalación: NB Hub, por su carpeta compartida `nb-digital/hub`; las demás,
//! la app se da por instalada si existe su carpeta de datos (la
//! crea al abrirse por primera vez, con la misma convención que NB SelfCare: `nb-<app>` en
//! `$XDG_DATA_HOME`, `NB <App>` en `%APPDATA%` o en `~/Library/Application Support`) o su
//! carpeta de puentes dentro de `nb-digital/puentes/`. No se busca ningún ejecutable en el
//! `PATH` ni se consulta la red.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::idioma::t;

/// Una app de la suite con la que NB SelfCare puede colaborar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum AppSuite {
    Hub,
    Capital,
    Sound,
    Books,
}

impl AppSuite {
    fn id(self) -> &'static str {
        match self {
            Self::Hub => "nb.hub",
            Self::Capital => "nb.capital",
            Self::Sound => "nb.sound",
            Self::Books => "nb.books",
        }
    }
    /// Nombre de su carpeta de datos (Linux / Windows y macOS).
    fn carpetas(self) -> (&'static str, &'static str) {
        match self {
            Self::Hub => ("nb-hub", "NB Hub"),
            Self::Capital => ("nb-capital", "NB Capital"),
            Self::Sound => ("nb-sound", "NB Sound"),
            Self::Books => ("nb-books", "NB Books"),
        }
    }
}

/// Las funciones entre apps. La clave es la preferencia que la guarda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Puente {
    /// Leer los precios por kilo de NB Capital para la lista de la compra.
    PreciosCapital,
    /// Mostrar las metas de ahorro de NB Capital (título, porcentaje y fecha, sin montos).
    MetasCapital,
    /// Publicar el costo estimado de la compra de la semana para el presupuesto de comida.
    PresupuestoCapital,
    /// Publicar rutinas, respiración y ayuno para que NB Sound proponga música.
    SesionesSound,
    /// Contar los minutos de música de NB Sound como hábito de relajación del día.
    EscuchaSound,
    /// Publicar temas de salud de interés para que NB Books proponga lecturas.
    LecturasBooks,
    /// Contar los minutos de lectura de NB Books como el hábito «Leer» del día.
    LecturaBooks,
    /// Añadir las tomas de medicamentos del día a la Agenda de Vida de NB Hub, con un
    /// título genérico (sin el nombre del medicamento ni la dosis).
    AgendaTomas,
}

/// Todas, en el orden de Ajustes.
pub const PUENTES: [Puente; 8] = [
    Puente::PreciosCapital,
    Puente::MetasCapital,
    Puente::PresupuestoCapital,
    Puente::SesionesSound,
    Puente::EscuchaSound,
    Puente::LecturasBooks,
    Puente::LecturaBooks,
    Puente::AgendaTomas,
];

impl Puente {
    #[must_use]
    pub fn app(self) -> AppSuite {
        match self {
            Self::PreciosCapital | Self::MetasCapital | Self::PresupuestoCapital => {
                AppSuite::Capital
            }
            Self::SesionesSound | Self::EscuchaSound => AppSuite::Sound,
            Self::LecturasBooks | Self::LecturaBooks => AppSuite::Books,
            Self::AgendaTomas => AppSuite::Hub,
        }
    }
    fn preferencia(self) -> &'static str {
        match self {
            Self::PreciosCapital => "puente_precios_capital",
            Self::MetasCapital => "puente_metas_capital",
            Self::PresupuestoCapital => "puente_presupuesto_capital",
            Self::SesionesSound => "puente_sesiones_sound",
            Self::LecturasBooks => "puente_lecturas_books",
            Self::EscuchaSound => "puente_escucha_sound",
            Self::LecturaBooks => "puente_lectura_books",
            Self::AgendaTomas => "puente_agenda_tomas",
        }
    }
    /// Archivo que NB SelfCare publica para la otra app (el de precios lo publica NB Capital).
    fn archivo(self) -> Option<&'static str> {
        match self {
            Self::PreciosCapital
            | Self::MetasCapital
            | Self::EscuchaSound
            | Self::LecturaBooks
            | Self::AgendaTomas => None,
            Self::PresupuestoCapital => Some("compra-v1.json"),
            Self::SesionesSound => Some("sesiones-v1.json"),
            Self::LecturasBooks => Some("lecturas-v1.json"),
        }
    }
    #[must_use]
    pub fn desde_clave(clave: &str) -> Option<Self> {
        PUENTES.into_iter().find(|p| p.preferencia() == clave)
    }
}

fn base_datos() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        });
    base.filter(|p| p.is_absolute())
}

/// `nb-digital/puentes/` (o el del perfil de prueba aislado).
#[must_use]
pub fn carpeta_puentes() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(crate::paths::TEST_DIR_ENV).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p).join("nb-digital").join("puentes"));
    }
    crate::paths::carpeta_suite().map(|b| b.join("puentes"))
}

/// ¿Está instalada (y abierta alguna vez) la app en este equipo?
#[must_use]
pub fn instalada(app: AppSuite) -> bool {
    if app == AppSuite::Hub {
        // NB Hub deja su carpeta compartida (`nb-digital/hub`, contrato de residencia) y la
        // del tablero; cualquiera de las dos basta.
        if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
            return std::env::var_os("NB_TABLERO_DIR").is_some_and(|v| !v.is_empty());
        }
        return crate::paths::carpeta_suite().is_some_and(|b| b.join("hub").is_dir())
            || nb_suite::tablero::carpeta().is_some_and(|d| d.is_dir());
    }
    // Señal acordada en el ADR-017 de NB Capital: el archivo de presencia
    // `nb-digital/apps/<app>.json`, válido solo si su `ejecutable` existe. (El registro de
    // instalaciones de NB Hub aún no administra NB Capital: ver docs/architecture/hub.md.)
    let presente = carpeta_apps().is_some_and(|d| presencia_valida(&d, app));
    // NB Capital (ADR-017) y NB Sound (ADR-023) publican su presencia: es la única señal.
    if matches!(app, AppSuite::Capital | AppSuite::Sound) {
        return presente;
    }
    if presente {
        return true;
    }
    let puentes = carpeta_puentes().map(|p| p.join(app.id()));
    if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
        return puentes.is_some_and(|p| p.is_dir());
    }
    let (linux, otros) = app.carpetas();
    let datos = base_datos().map(|b| {
        if cfg!(any(target_os = "windows", target_os = "macos")) {
            b.join(otros)
        } else {
            b.join(linux)
        }
    });
    instalada_en(datos.as_deref(), puentes.as_deref())
}

/// `nb-digital/apps/` (o la del perfil de prueba aislado).
fn carpeta_apps() -> Option<PathBuf> {
    carpeta_puentes().and_then(|p| p.parent().map(|b| b.join("apps")))
}

/// Señal de presencia oficial (`nb_suite::presencia`): esquema 1, `app` coincide y su
/// `ejecutable` existe.
fn presencia_valida(dir: &Path, app: AppSuite) -> bool {
    dir.parent()
        .is_some_and(|base| nb_suite::presencia::leer_en(base, app.id()).is_some())
}

/// Publica la presencia de NB SelfCare (`nb-digital/apps/nb.selfcare.json`) al arrancar.
pub fn anunciar_presencia() {
    let (Some(apps), Ok(exe)) = (carpeta_apps(), std::env::current_exe()) else {
        return;
    };
    let Some(base) = apps.parent() else { return };
    if nb_suite::presencia::anunciar_en(base, "nb.selfcare", env!("CARGO_PKG_VERSION"), &exe)
        .is_err()
    {
        tracing::warn!("no se pudo publicar la presencia en la suite");
    }
}

fn instalada_en(datos: Option<&Path>, puentes: Option<&Path>) -> bool {
    datos.is_some_and(Path::is_dir) || puentes.is_some_and(Path::is_dir)
}

/// ¿Encendida por la persona? (No dice si la otra app sigue instalada.)
///
/// # Errors
///
/// Los de almacenamiento.
/// ¿Es la preferencia de un puente? `preferencias::guardar` solo acepta las claves de
/// su lista, y estas son interruptores que guarda [`fijar`].
#[must_use]
pub fn es_preferencia(clave: &str) -> bool {
    PUENTES.iter().any(|p| p.preferencia() == clave)
}

pub fn encendido(db: &BaseDeDatos, p: Puente) -> ScResult<bool> {
    Ok(
        crate::preferencias::leer(&*db.conexion()?, p.preferencia())?
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    )
}

/// Encendida **y** con la otra app instalada: lo único que cuenta para aplicarla.
#[must_use]
pub fn activo(db: &BaseDeDatos, p: Puente) -> bool {
    encendido(db, p).unwrap_or(false) && instalada(p.app())
}

/// Enciende o apaga una función. Encender exige la otra app instalada; apagar borra lo
/// publicado.
///
/// # Errors
///
/// [`ScError::ComponentUnavailable`] si la otra app no está instalada.
pub fn fijar(db: &BaseDeDatos, p: Puente, si: bool) -> ScResult<()> {
    if si && !instalada(p.app()) {
        return Err(ScError::ComponentUnavailable);
    }
    crate::preferencias::guardar(db, p.preferencia(), &Value::Bool(si))?;
    if !si {
        if let (Some(dir), Some(a)) = (carpeta_puentes(), p.archivo()) {
            let _ = std::fs::remove_file(dir.join("nb.selfcare").join(a));
        }
    }
    Ok(())
}

/// Una meta de ahorro publicada por NB Capital (nunca montos).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct MetaAhorro {
    pub titulo: String,
    /// 0–100.
    pub porcentaje: u8,
    /// `AAAA-MM-DD`, si la meta tiene fecha límite.
    pub fecha_limite: Option<String>,
}

/// Interpreta `metas-v1.json`: esquema 1, propietario `nb.capital`, como mucho 50 metas.
/// Cualquier campo de importe que trajera se ignora.
#[must_use]
pub fn interpretar_metas(bytes: &[u8]) -> Option<Vec<MetaAhorro>> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    if v["esquema"].as_u64() != Some(1) || v["propietario"].as_str() != Some("nb.capital") {
        return None;
    }
    Some(
        v["metas"]
            .as_array()?
            .iter()
            .filter_map(|m| {
                let titulo = m["titulo"].as_str()?.trim();
                if titulo.is_empty() {
                    return None;
                }
                let fecha = m["fechaLimite"]
                    .as_str()
                    .filter(|f| chrono::NaiveDate::parse_from_str(f, "%Y-%m-%d").is_ok());
                Some(MetaAhorro {
                    titulo: titulo.chars().take(80).collect(),
                    porcentaje: u8::try_from(m["porcentaje"].as_u64()?.min(100)).ok()?,
                    fecha_limite: fecha.map(str::to_owned),
                })
            })
            .take(50)
            .collect(),
    )
}

/// Las metas de ahorro de NB Capital, si la función está activa y el archivo es válido.
#[must_use]
pub fn metas_capital(db: &BaseDeDatos) -> Vec<MetaAhorro> {
    if !activo(db, Puente::MetasCapital) {
        return Vec::new();
    }
    let Some(ruta) = carpeta_puentes().map(|d| d.join("nb.capital").join("metas-v1.json")) else {
        return Vec::new();
    };
    match std::fs::symlink_metadata(&ruta) {
        Ok(m) if m.is_file() && m.len() <= 256 * 1024 => {}
        _ => return Vec::new(),
    }
    std::fs::read(&ruta)
        .ok()
        .and_then(|b| interpretar_metas(&b))
        .unwrap_or_default()
}

/// Música de hoy según NB Sound (`puentes/nb.sound/escucha-v1.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EscuchaHoy {
    pub minutos_hoy: u32,
    pub racha_dias: u32,
    /// Hecho si hoy hubo al menos [`MINUTOS_HABITO`] minutos.
    pub hecho: bool,
}

/// Minutos de música que cuentan como hábito de relajación hecho.
pub const MINUTOS_HABITO: u32 = 10;

/// Interpreta `escucha-v1.json`: esquema 1, propietario `nb.sound`, y solo si es de hoy
/// (`actualizado` RFC 3339 o fecha `AAAA-MM-DD` del día local).
#[must_use]
pub fn interpretar_escucha(bytes: &[u8], hoy: chrono::NaiveDate) -> Option<EscuchaHoy> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    if v["esquema"].as_u64() != Some(1) || v["propietario"].as_str() != Some("nb.sound") {
        return None;
    }
    let act = v["actualizado"].as_str()?;
    let dia = chrono::DateTime::parse_from_rfc3339(act)
        .map(|d| d.with_timezone(&chrono::Local).date_naive())
        .ok()
        .or_else(|| {
            act.get(..10)
                .and_then(|f| chrono::NaiveDate::parse_from_str(f, "%Y-%m-%d").ok())
        });
    let minutos = if dia == Some(hoy) {
        u32::try_from(v["minutosHoy"].as_u64()?.min(1440)).ok()?
    } else {
        0
    };
    Some(EscuchaHoy {
        minutos_hoy: minutos,
        racha_dias: u32::try_from(v["rachaDias"].as_u64().unwrap_or(0).min(36_500)).ok()?,
        hecho: minutos >= MINUTOS_HABITO,
    })
}

/// La música de hoy, si la función está activa y NB Sound publicó un archivo válido.
#[must_use]
pub fn escucha_sound(db: &BaseDeDatos) -> Option<EscuchaHoy> {
    if !activo(db, Puente::EscuchaSound) {
        return None;
    }
    let ruta = carpeta_puentes()?.join("nb.sound").join("escucha-v1.json");
    let m = std::fs::symlink_metadata(&ruta).ok()?;
    if !m.is_file() || m.len() > 64 * 1024 {
        return None;
    }
    interpretar_escucha(&std::fs::read(&ruta).ok()?, crate::fechas::hoy())
}

/// La lectura de hoy según NB Books (`puentes/nb.books/lectura-v1.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LecturaHoy {
    pub minutos_hoy: u32,
    pub paginas_hoy: u32,
    pub racha_dias: u32,
    /// La meta diaria que se fijó en NB Books, o cero si no hay.
    pub meta_minutos: u32,
    /// Hecho si se cumplió la meta de NB Books o, sin meta, si hubo al menos
    /// [`MINUTOS_LECTURA`] minutos.
    pub hecho: bool,
}

/// Minutos de lectura que cuentan como hábito «Leer» hecho cuando NB Books no tiene meta.
pub const MINUTOS_LECTURA: u32 = 10;

/// Interpreta `lectura-v1.json` de NB Books: versión 1, de `nb.books`, y solo si es de hoy.
///
/// `actualizado` son segundos UNIX (así lo escribe NB Books); se acepta también RFC 3339
/// o `AAAA-MM-DD` por si cambia, igual que con NB Sound. Un archivo de ayer cuenta como
/// cero minutos hoy, no como hábito hecho: la racha se conserva para enseñarla.
#[must_use]
pub fn interpretar_lectura(bytes: &[u8], hoy: chrono::NaiveDate) -> Option<LecturaHoy> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    if v["version"].as_u64() != Some(1) || v["app"].as_str() != Some("nb.books") {
        return None;
    }
    let dia = match &v["actualizado"] {
        Value::Number(n) => n
            .as_i64()
            .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
            .map(|d| d.with_timezone(&chrono::Local).date_naive()),
        Value::String(act) => chrono::DateTime::parse_from_rfc3339(act)
            .map(|d| d.with_timezone(&chrono::Local).date_naive())
            .ok()
            .or_else(|| {
                act.get(..10)
                    .and_then(|f| chrono::NaiveDate::parse_from_str(f, "%Y-%m-%d").ok())
            }),
        _ => None,
    }?;
    let de_hoy = dia == hoy;
    let acotado = |clave: &str, tope: u64| -> Option<u32> {
        u32::try_from(v[clave].as_u64().unwrap_or(0).min(tope)).ok()
    };
    let minutos = if de_hoy {
        acotado("minutosHoy", 1440)?
    } else {
        0
    };
    let paginas = if de_hoy {
        acotado("paginasHoy", 100_000)?
    } else {
        0
    };
    let meta = acotado("metaMinutos", 1440)?;
    Some(LecturaHoy {
        minutos_hoy: minutos,
        paginas_hoy: paginas,
        racha_dias: acotado("rachaDias", 36_500)?,
        meta_minutos: meta,
        hecho: minutos >= if meta > 0 { meta } else { MINUTOS_LECTURA },
    })
}

/// La lectura de hoy, si la función está activa y NB Books publicó un archivo válido.
#[must_use]
pub fn lectura_books(db: &BaseDeDatos) -> Option<LecturaHoy> {
    if !activo(db, Puente::LecturaBooks) {
        return None;
    }
    let ruta = carpeta_puentes()?.join("nb.books").join("lectura-v1.json");
    let m = std::fs::symlink_metadata(&ruta).ok()?;
    if !m.is_file() || m.len() > 64 * 1024 {
        return None;
    }
    interpretar_lectura(&std::fs::read(&ruta).ok()?, crate::fechas::hoy())
}

/// Estado de una función para Ajustes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoPuente {
    pub puente: Puente,
    pub app: AppSuite,
    pub instalada: bool,
    /// Encendida por la persona y aplicándose (la otra app está instalada).
    pub activo: bool,
}

#[must_use]
pub fn estados(db: &BaseDeDatos) -> Vec<EstadoPuente> {
    PUENTES
        .into_iter()
        .map(|p| {
            let instalada = instalada(p.app());
            EstadoPuente {
                puente: p,
                app: p.app(),
                instalada,
                activo: instalada && encendido(db, p).unwrap_or(false),
            }
        })
        .collect()
}

/// Lo que se publica para el presupuesto de comida de NB Capital: el costo estimado de la
/// semana en curso, por categoría, solo de lo que falta comprar y tiene precio.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn compra(db: &BaseDeDatos) -> ScResult<Value> {
    let l = crate::planificador::lista(db, crate::planificador::lunes_de(None)?)?;
    Ok(json!({
        "semana": l.semana,
        "total": l.total,
        "moneda": l.moneda_capital,
        "sinPrecio": l.sin_precio,
        "porCategoria": l.por_categoria.iter().map(|c| json!({
            "categoria": c.categoria,
            "costo": c.costo,
        })).collect::<Vec<_>>(),
    }))
}

/// Lo que se publica para NB Sound: rutinas guardadas con sus minutos, la respiración guiada
/// y el ayuno en curso, para que proponga música adecuada a cada sesión.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn sesiones(db: &BaseDeDatos) -> ScResult<Value> {
    let mut v: Vec<Value> = crate::rutinas::rutinas(db)?
        .into_iter()
        .take(30)
        .map(|r| {
            let minutos = r
                .analisis
                .minutos_por_dia
                .iter()
                .copied()
                .max()
                .unwrap_or(0);
            json!({
                "id": format!("rutina-{}", r.id),
                "tipo": "entrenamiento",
                "nombre": r.nombre.chars().take(80).collect::<String>(),
                "minutos": minutos,
                "energia": "alta",
            })
        })
        .collect();
    v.push(json!({
        "id": "respiracion",
        "tipo": "respiracion",
        "nombre": t("Respiración guiada", "Guided breathing", "Respiração guiada"),
        "minutos": 5,
        "energia": "baja",
    }));
    v.push(json!({
        "id": "pausa-activa",
        "tipo": "pausa",
        "nombre": t("Pausa activa", "Active break", "Pausa ativa"),
        "minutos": 2,
        "energia": "media",
    }));
    let ayuno = crate::ayuno::horas_en_curso(&*db.conexion()?)?;
    Ok(json!({ "sesiones": v, "ayunoEnCurso": ayuno.is_some() }))
}

/// Lo que se publica para NB Books: temas de salud que hoy interesan a la persona, con una
/// clave estable y su nombre en el idioma de la interfaz. Nunca el motivo clínico.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn lecturas(db: &BaseDeDatos) -> ScResult<Value> {
    let h = crate::hoy::hoy(db)?;
    let mut temas: Vec<(&str, &str)> = vec![(
        "habitos",
        t("Hábitos saludables", "Healthy habits", "Hábitos saudáveis"),
    )];
    if let Some(p) = &h.perfil {
        temas.push(("nutricion", t("Nutrición", "Nutrition", "Nutrição")));
        if p.ayuno_activo {
            temas.push(("ayuno", t("Ayuno", "Fasting", "Jejum")));
        }
        if h.noche
            .is_some_and(|n| (n.minutos as f64) < p.sueno_meta_h * 60.0)
        {
            temas.push(("sueno", t("Sueño", "Sleep", "Sono")));
        }
    }
    if h.chequeos_pendientes > 0 {
        temas.push(("prevencion", t("Prevención", "Prevention", "Prevenção")));
    }
    if !crate::rutinas::rutinas(db)?.is_empty() {
        temas.push(("ejercicio", t("Ejercicio", "Exercise", "Exercício")));
    }
    Ok(json!({
        "temas": temas.into_iter().map(|(clave, nombre)| json!({"clave": clave, "nombre": nombre})).collect::<Vec<_>>(),
    }))
}

fn documento(contenido: Value) -> Value {
    let generado = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let mut d = json!({ "esquema": 1, "propietario": "nb.selfcare", "generado": generado });
    if let (Some(o), Some(c)) = (d.as_object_mut(), contenido.as_object()) {
        o.extend(c.clone());
    }
    d
}

fn escribir(dir: &Path, archivo: &str, d: &Value) -> ScResult<()> {
    std::fs::create_dir_all(dir).map_err(|_| ScError::StorageFailure)?;
    let destino = dir.join(archivo);
    let temporal = dir.join(format!("{archivo}.tmp"));
    let b = serde_json::to_vec_pretty(d).map_err(|_| ScError::Internal)?;
    std::fs::write(&temporal, b).map_err(|_| ScError::StorageFailure)?;
    std::fs::rename(&temporal, destino).map_err(|_| {
        let _ = std::fs::remove_file(&temporal);
        ScError::StorageFailure
    })
}

/// Publica o retira los archivos de NB SelfCare según lo encendido y lo instalado. Solo
/// reescribe un archivo si su contenido cambió (`ultimo` guarda lo último escrito).
pub fn sincronizar(db: &BaseDeDatos, ultimo: &mut std::collections::HashMap<Puente, Value>) {
    let Some(dir) = carpeta_puentes().map(|d| d.join("nb.selfcare")) else {
        return;
    };
    for p in PUENTES {
        // Si la otra app desaparece con la función encendida, se apaga (y se retira lo
        // publicado); volver a encenderla exige que esté instalada otra vez.
        if encendido(db, p).unwrap_or(false) && !instalada(p.app()) {
            let _ = fijar(db, p, false);
        }
        let Some(archivo) = p.archivo() else {
            continue;
        };
        if !activo(db, p) {
            if ultimo.remove(&p).is_some() || dir.join(archivo).exists() {
                let _ = std::fs::remove_file(dir.join(archivo));
            }
            continue;
        }
        let contenido = match p {
            Puente::PresupuestoCapital => compra(db),
            Puente::SesionesSound => sesiones(db),
            Puente::LecturasBooks => lecturas(db),
            Puente::PreciosCapital
            | Puente::MetasCapital
            | Puente::EscuchaSound
            | Puente::LecturaBooks
            | Puente::AgendaTomas => continue,
        };
        match contenido {
            Ok(c) if ultimo.get(&p) != Some(&c) => {
                if escribir(&dir, archivo, &documento(c.clone())).is_ok() {
                    ultimo.insert(p, c);
                } else {
                    tracing::warn!("no se pudo publicar un puente de la suite");
                }
            }
            Ok(_) => {}
            Err(e) => tracing::warn!(codigo = e.code(), "no se pudo preparar un puente"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    #[test]
    fn la_instalacion_se_detecta_por_carpeta_de_datos_o_de_puentes() {
        let base = std::env::temp_dir().join(format!("sc-puentes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        assert!(!instalada_en(Some(&base.join("nb-capital")), None));
        std::fs::create_dir_all(base.join("puentes").join("nb.capital")).unwrap();
        assert!(instalada_en(
            Some(&base.join("nb-capital")),
            Some(&base.join("puentes").join("nb.capital"))
        ));
        std::fs::create_dir_all(base.join("nb-sound")).unwrap();
        assert!(instalada_en(Some(&base.join("nb-sound")), None));
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn la_presencia_solo_vale_con_el_ejecutable_en_disco() {
        let base = std::env::temp_dir().join(format!("sc-presencia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let apps = base.join("apps");
        std::fs::create_dir_all(&apps).unwrap();
        assert!(!presencia_valida(&apps, AppSuite::Capital));
        let exe = base.join("nb-capital");
        let escribir = |app: &str| {
            let v = json!({"esquema": 1, "app": app, "version": "1.1.0",
                "ejecutable": exe.to_string_lossy(), "actualizado": 1_766_361_600_u64});
            std::fs::write(apps.join("nb.capital.json"), v.to_string()).unwrap();
        };
        escribir("nb.capital");
        assert!(
            !presencia_valida(&apps, AppSuite::Capital),
            "sin ejecutable"
        );
        std::fs::write(&exe, b"x").unwrap();
        assert!(presencia_valida(&apps, AppSuite::Capital));
        escribir("nb.otra");
        assert!(!presencia_valida(&apps, AppSuite::Capital), "otra app");
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn las_metas_de_capital_nunca_traen_montos() {
        let v = json!({"esquema": 1, "propietario": "nb.capital", "metas": [
            {"clave": "a", "titulo": " Viaje ", "porcentaje": 140, "fechaLimite": "2027-06-01", "monto": 900},
            {"clave": "b", "titulo": "", "porcentaje": 10},
            {"clave": "c", "titulo": "Fondo", "porcentaje": 30, "fechaLimite": "mañana"}
        ]});
        let m = interpretar_metas(v.to_string().as_bytes()).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!((m[0].titulo.as_str(), m[0].porcentaje), ("Viaje", 100));
        assert_eq!(m[1].fecha_limite, None);
        assert!(!serde_json::to_string(&m).unwrap().contains("900"));
        assert!(interpretar_metas(br#"{"esquema":1,"propietario":"otra","metas":[]}"#).is_none());
    }

    #[test]
    fn la_escucha_de_sound_solo_cuenta_si_es_de_hoy() {
        let hoy = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let doc = |act: &str, min: u64| {
            json!({"esquema": 1, "propietario": "nb.sound", "minutosHoy": min,
                "rachaDias": 3, "actualizado": act})
            .to_string()
        };
        let e = interpretar_escucha(doc("2026-12-22", 25).as_bytes(), hoy).unwrap();
        assert_eq!((e.minutos_hoy, e.racha_dias, e.hecho), (25, 3, true));
        let ayer = interpretar_escucha(doc("2026-12-21", 25).as_bytes(), hoy).unwrap();
        assert_eq!((ayer.minutos_hoy, ayer.hecho), (0, false));
        assert!(
            !interpretar_escucha(doc("2026-12-22", 5).as_bytes(), hoy)
                .unwrap()
                .hecho
        );
        assert!(interpretar_escucha(br#"{"esquema":1,"propietario":"otra"}"#, hoy).is_none());
    }

    /// El archivo tal como lo escribe NB Books (`suite::puentes::publicar`): `actualizado`
    /// en segundos UNIX, `version` y `app`. Con meta manda la meta; sin ella, diez minutos.
    #[test]
    fn la_lectura_de_books_marca_leer_con_su_meta_y_solo_si_es_de_hoy() {
        use chrono::TimeZone;
        let hoy = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let mediodia = |d: chrono::NaiveDate| {
            chrono::Local
                .from_local_datetime(&d.and_hms_opt(12, 0, 0).unwrap())
                .single()
                .unwrap()
                .timestamp()
        };
        let doc = |segundos: i64, min: u64, meta: u64| {
            json!({"version": 1, "app": "nb.books", "actualizado": segundos,
                "minutosHoy": min, "paginasHoy": 12, "rachaDias": 4,
                "metaMinutos": meta, "cumplida": meta > 0 && min >= meta})
            .to_string()
        };
        let de_hoy = mediodia(hoy);
        let l = interpretar_lectura(doc(de_hoy, 25, 0).as_bytes(), hoy).unwrap();
        assert_eq!(
            (l.minutos_hoy, l.paginas_hoy, l.racha_dias, l.hecho),
            (25, 12, 4, true)
        );
        let corta = interpretar_lectura(doc(de_hoy, 5, 0).as_bytes(), hoy).unwrap();
        assert!(!corta.hecho, "sin meta hacen falta diez minutos");
        let con_meta = interpretar_lectura(doc(de_hoy, 25, 30).as_bytes(), hoy).unwrap();
        assert!(!con_meta.hecho, "con meta de 30, 25 minutos no bastan");
        assert!(
            interpretar_lectura(doc(de_hoy, 30, 30).as_bytes(), hoy)
                .unwrap()
                .hecho
        );
        let ayer = mediodia(hoy.pred_opt().unwrap());
        let viejo = interpretar_lectura(doc(ayer, 40, 0).as_bytes(), hoy).unwrap();
        assert_eq!(
            (viejo.minutos_hoy, viejo.paginas_hoy, viejo.hecho),
            (0, 0, false)
        );
        assert_eq!(viejo.racha_dias, 4, "la racha se sigue enseñando");
        assert!(
            interpretar_lectura(br#"{"version":1,"app":"otra","actualizado":0}"#, hoy).is_none()
        );
        assert!(
            interpretar_lectura(br#"{"version":2,"app":"nb.books","actualizado":0}"#, hoy)
                .is_none()
        );
    }

    #[test]
    fn todo_esta_apagado_de_fabrica_y_las_claves_son_unicas() {
        let db = base_con_perfil();
        for p in PUENTES {
            assert!(!encendido(&db, p).unwrap());
            assert_eq!(Puente::desde_clave(p.preferencia()), Some(p));
        }
        assert_eq!(Puente::desde_clave("otra"), None);
    }

    #[test]
    fn lo_publicado_no_lleva_datos_clinicos() {
        let db = base_con_perfil();
        let todo = format!(
            "{}{}{}",
            compra(&db).unwrap(),
            sesiones(&db).unwrap(),
            lecturas(&db).unwrap()
        );
        for sensible in ["peso", "tratamiento", "toma", "sintoma", "diario", "Alex"] {
            assert!(!todo.contains(sensible), "{sensible}");
        }
        let d = documento(sesiones(&db).unwrap());
        assert_eq!(
            (d["esquema"].as_u64(), d["propietario"].as_str()),
            (Some(1), Some("nb.selfcare"))
        );
        assert!(d["sesiones"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["tipo"] == "respiracion"));
    }
}
