//! El importador universal de historial.
//!
//! Lee archivos exportados de relojes, básculas y otras aplicaciones de salud en
//! tres formatos estándar —XML de exportación de salud, CSV de actividad y JSON
//! genérico— y los convierte en muestras normalizadas. Primero se previsualiza
//! (cuántas muestras de cada tipo, desde y hasta cuándo, cuántas son nuevas) y
//! solo se guarda al confirmar, en una sola transacción `BEGIN IMMEDIATE`.
//!
//! La deduplicación es por huella: el tipo, el momento y el valor. Importar dos
//! veces el mismo archivo no duplica nada, y un día que ya tiene pasos o sueño
//! anotados a mano no se pisa.
//!
//! Se lee línea a línea: un archivo de exportación de salud puede pesar cientos de
//! megas. Una etiqueta `<Record …>` repartida en varias líneas se junta antes de
//! leerla, el CSV respeta comillas y la exportación puede llegar en un `.zip`, que
//! se lee sin descomprimirlo a disco. Los nombres de los tipos del formato están en el código, pero
//! la interfaz nunca los muestra: solo nombra las medidas.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use chrono::{NaiveDate, NaiveDateTime};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::{fechas, formulas, perfil};

/// Tamaño máximo de un archivo: 1 GiB.
pub const MAXIMO_BYTES: u64 = 1 << 30;
/// Muestras máximas de un lote, para acotar la memoria.
pub const MAXIMO_MUESTRAS: usize = 400_000;

/// El tipo de una muestra normalizada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TipoMuestra {
    Peso,
    Pasos,
    Sueno,
    PulsoReposo,
    Tension,
    Glucosa,
}

/// Una muestra normalizada: kilos, pasos, minutos, pulsaciones, mmHg o mg/dL.
#[derive(Debug, Clone, PartialEq)]
pub struct Muestra {
    pub tipo: TipoMuestra,
    pub momento: NaiveDateTime,
    pub valor: f64,
    pub valor2: Option<f64>,
}

/// El formato reconocido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Formato {
    XmlSalud,
    CsvActividad,
    Json,
}

/// Lo que hay de un tipo en el lote.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ResumenTipo {
    pub tipo: TipoMuestra,
    pub muestras: u32,
    pub nuevas: u32,
    pub desde: String,
    pub hasta: String,
}

/// La previsualización de un lote, antes de guardar nada.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct VistaPrevia {
    pub formato: Formato,
    pub tipos: Vec<ResumenTipo>,
    pub nuevas: u32,
    pub ignoradas: u32,
    /// Se alcanzó el límite de muestras y el resto no se leyó.
    pub recortado: bool,
}

/// Un lote leído y listo para confirmar.
#[derive(Debug, Clone)]
pub struct Lote {
    pub formato: Formato,
    pub muestras: Vec<Muestra>,
    pub ignoradas: u32,
    pub recortado: bool,
}

// --- Lectura ---------------------------------------------------------------------

fn atributo<'a>(linea: &'a str, nombre: &str) -> Option<&'a str> {
    let clave = format!(" {nombre}=\"");
    let i = linea.find(&clave)? + clave.len();
    let resto = &linea[i..];
    Some(&resto[..resto.find('"')?])
}

/// Fechas como `2024-03-01 08:15:00 +0100`, `2024-03-01T08:15:00`, `2024-03-01`.
/// La zona horaria se descarta: el día que cuenta es el local de quien midió.
fn momento(texto: &str) -> Option<NaiveDateTime> {
    let t = texto.trim();
    let base = t.get(..19).unwrap_or(t).replace('T', " ");
    NaiveDateTime::parse_from_str(&base, "%Y-%m-%d %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(&base, "%Y-%m-%d %H:%M"))
        .ok()
        .or_else(|| {
            NaiveDate::parse_from_str(t.get(..10)?, "%Y-%m-%d")
                .ok()
                .map(fechas::inicio)
                .or_else(|| {
                    NaiveDate::parse_from_str(t.get(..10)?, "%d/%m/%Y")
                        .ok()
                        .map(fechas::inicio)
                })
        })
}

fn numero(texto: &str) -> Option<f64> {
    texto
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

struct Acumulador {
    muestras: Vec<Muestra>,
    ignoradas: u32,
    recortado: bool,
    /// Pasos por (día, origen): se suman por origen y se queda el mayor, para no
    /// contar dos veces lo que miden a la vez el reloj y el teléfono.
    pasos: BTreeMap<(NaiveDate, String), f64>,
    /// Minutos dormidos por noche (el día en que termina).
    sueno: BTreeMap<NaiveDate, f64>,
    /// Sistólica y diastólica sueltas, emparejadas por su momento.
    tension: BTreeMap<NaiveDateTime, (Option<f64>, Option<f64>)>,
}

impl Acumulador {
    fn nuevo() -> Self {
        Self {
            muestras: Vec::new(),
            ignoradas: 0,
            recortado: false,
            pasos: BTreeMap::new(),
            sueno: BTreeMap::new(),
            tension: BTreeMap::new(),
        }
    }
    fn poner(&mut self, m: Muestra) {
        if self.muestras.len() >= MAXIMO_MUESTRAS {
            self.recortado = true;
            return;
        }
        if plausible(&m) {
            self.muestras.push(m);
        } else {
            self.ignoradas += 1;
        }
    }
    fn cerrar(mut self, formato: Formato) -> Lote {
        let mut por_dia: BTreeMap<NaiveDate, f64> = BTreeMap::new();
        for ((dia, _), v) in std::mem::take(&mut self.pasos) {
            let e = por_dia.entry(dia).or_default();
            *e = e.max(v);
        }
        for (dia, v) in por_dia {
            self.poner(Muestra {
                tipo: TipoMuestra::Pasos,
                momento: fechas::inicio(dia),
                valor: v.round(),
                valor2: None,
            });
        }
        for (dia, v) in std::mem::take(&mut self.sueno) {
            self.poner(Muestra {
                tipo: TipoMuestra::Sueno,
                momento: fechas::inicio(dia),
                valor: v.round(),
                valor2: None,
            });
        }
        for (cuando, par) in std::mem::take(&mut self.tension) {
            match par {
                (Some(s), Some(d)) => self.poner(Muestra {
                    tipo: TipoMuestra::Tension,
                    momento: cuando,
                    valor: s,
                    valor2: Some(d),
                }),
                _ => self.ignoradas += 1,
            }
        }
        Lote {
            formato,
            muestras: self.muestras,
            ignoradas: self.ignoradas,
            recortado: self.recortado,
        }
    }
}

fn plausible(m: &Muestra) -> bool {
    let v = m.valor;
    match m.tipo {
        TipoMuestra::Peso => (25.0..=350.0).contains(&v),
        TipoMuestra::Pasos => (0.0..=200_000.0).contains(&v),
        TipoMuestra::Sueno => (30.0..=16.0 * 60.0).contains(&v),
        TipoMuestra::PulsoReposo => (30.0..=140.0).contains(&v),
        TipoMuestra::Tension => {
            (60.0..=260.0).contains(&v)
                && m.valor2
                    .is_some_and(|d| (30.0..=160.0).contains(&d) && d < v)
        }
        TipoMuestra::Glucosa => (20.0..=600.0).contains(&v),
    }
}

/// Si la etiqueta ya llegó a su `>`, sin contar los que van dentro de comillas.
fn etiqueta_cerrada(texto: &str) -> bool {
    let mut comillas = false;
    for c in texto.chars() {
        match c {
            '"' => comillas = !comillas,
            '>' if !comillas => return true,
            _ => {}
        }
    }
    false
}

fn leer_xml(lector: impl BufRead) -> ScResult<Lote> {
    let mut a = Acumulador::nuevo();
    // Una etiqueta `<Record …>` puede repartirse en varias líneas: se junta
    // hasta su `>` antes de leer los atributos.
    let mut pendiente = String::new();
    for linea in lector.lines() {
        let Ok(linea) = linea else {
            return Err(ScError::InvalidInput);
        };
        let trozo = linea.trim();
        if pendiente.is_empty() {
            if !trozo.starts_with("<Record") {
                continue;
            }
            pendiente.push_str(trozo);
        } else {
            pendiente.push(' ');
            pendiente.push_str(trozo);
        }
        if !etiqueta_cerrada(&pendiente) {
            if pendiente.len() > 64 * 1024 {
                pendiente.clear();
                a.ignoradas += 1;
            }
            continue;
        }
        let registro = std::mem::take(&mut pendiente);
        let l = registro.as_str();
        if !l.starts_with("<Record ") {
            continue;
        }
        let Some(tipo) = atributo(l, "type") else {
            continue;
        };
        let inicio = atributo(l, "startDate").and_then(momento);
        let fin = atributo(l, "endDate").and_then(momento);
        let valor = atributo(l, "value");
        let unidad = atributo(l, "unit").unwrap_or("");
        let Some(cuando) = inicio else {
            a.ignoradas += 1;
            continue;
        };
        match tipo {
            "HKQuantityTypeIdentifierBodyMass" => {
                if let Some(v) = valor.and_then(numero) {
                    let kg = if unidad == "lb" { v * 0.453_592_37 } else { v };
                    a.poner(Muestra {
                        tipo: TipoMuestra::Peso,
                        momento: cuando,
                        valor: formulas::fijo(kg, 2),
                        valor2: None,
                    });
                }
            }
            "HKQuantityTypeIdentifierStepCount" => {
                if let Some(v) = valor.and_then(numero) {
                    let origen = atributo(l, "sourceName").unwrap_or("").to_owned();
                    *a.pasos.entry((cuando.date(), origen)).or_default() += v;
                }
            }
            "HKQuantityTypeIdentifierRestingHeartRate" => {
                if let Some(v) = valor.and_then(numero) {
                    a.poner(Muestra {
                        tipo: TipoMuestra::PulsoReposo,
                        momento: cuando,
                        valor: v.round(),
                        valor2: None,
                    });
                }
            }
            "HKQuantityTypeIdentifierBloodGlucose" => {
                if let Some(v) = valor.and_then(numero) {
                    let mg = if unidad.starts_with("mmol") {
                        v * 18.0
                    } else {
                        v
                    };
                    a.poner(Muestra {
                        tipo: TipoMuestra::Glucosa,
                        momento: cuando,
                        valor: mg.round(),
                        valor2: None,
                    });
                }
            }
            "HKQuantityTypeIdentifierBloodPressureSystolic" => {
                if let Some(v) = valor.and_then(numero) {
                    a.tension.entry(cuando).or_default().0 = Some(v);
                }
            }
            "HKQuantityTypeIdentifierBloodPressureDiastolic" => {
                if let Some(v) = valor.and_then(numero) {
                    a.tension.entry(cuando).or_default().1 = Some(v);
                }
            }
            "HKCategoryTypeIdentifierSleepAnalysis" => {
                let dormido = valor.is_some_and(|v| v.contains("Asleep"));
                if let (true, Some(fin)) = (dormido, fin) {
                    let minutos = (fin - cuando).num_minutes();
                    if (0..=16 * 60).contains(&minutos) {
                        *a.sueno.entry(fin.date()).or_default() += minutos as f64;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(a.cerrar(Formato::XmlSalud))
}

/// Columnas que se reconocen en un CSV, por su cabecera en minúsculas y sin
/// espacios ni tildes. Se admiten los nombres habituales en los tres idiomas.
fn columna(cabecera: &str) -> Option<&'static str> {
    let c: String = cabecera
        .to_lowercase()
        .chars()
        .map(|ch| match ch {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ã' => 'a',
            other => other,
        })
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect();
    Some(match c.as_str() {
        "date" | "fecha" | "data" | "day" | "dia" | "timestamp" | "datetime" | "time" => "fecha",
        "weight" | "weightkg" | "peso" | "pesokg" | "bodyweight" => "peso",
        "weightlb" | "weightlbs" => "peso_lb",
        "steps" | "pasos" | "passos" | "stepcount" => "pasos",
        "sleep" | "sleepminutes" | "sueno" | "suenominutos" | "sono" | "minutesasleep" => {
            "sueno_min"
        }
        "sleephours" | "suenohoras" | "horasdesueno" | "sonohoras" => "sueno_h",
        "restingheartrate"
        | "restinghr"
        | "pulsoenreposo"
        | "pulsoreposo"
        | "frecuenciacardiacaenreposo"
        | "fcreposo" => "pulso",
        "systolic" | "sistolica" | "sys" => "sistolica",
        "diastolic" | "diastolica" | "dia2" => "diastolica",
        "glucose" | "glucosa" | "bloodglucose" | "glicose" => "glucosa",
        _ => return None,
    })
}

/// Parte una fila CSV respetando comillas: un separador entre comillas es texto
/// y `""` dentro de ellas es una comilla.
fn celdas_csv(linea: &str, sep: char) -> Vec<String> {
    let mut fuera = Vec::new();
    let mut actual = String::new();
    let mut comillas = false;
    let mut letras = linea.chars().peekable();
    while let Some(c) = letras.next() {
        match c {
            '"' if comillas && letras.peek() == Some(&'"') => {
                actual.push('"');
                letras.next();
            }
            '"' => comillas = !comillas,
            c if c == sep && !comillas => fuera.push(std::mem::take(&mut actual).trim().to_owned()),
            c => actual.push(c),
        }
    }
    fuera.push(actual.trim().to_owned());
    fuera
}

/// Si una fila deja comillas abiertas (un salto de línea dentro de una celda).
fn comillas_abiertas(texto: &str) -> bool {
    texto.chars().filter(|c| *c == '"').count() % 2 == 1
}

fn leer_csv(lector: impl BufRead) -> ScResult<Lote> {
    let mut a = Acumulador::nuevo();
    let mut lineas = lector.lines();
    let cabecera = lineas
        .next()
        .ok_or(ScError::InvalidInput)?
        .map_err(|_| ScError::InvalidInput)?;
    let sep = if cabecera.matches(';').count() > cabecera.matches(',').count() {
        ';'
    } else {
        ','
    };
    let columnas: Vec<Option<&str>> = celdas_csv(cabecera.trim_start_matches('\u{feff}'), sep)
        .iter()
        .map(|c| columna(c))
        .collect();
    let Some(i_fecha) = columnas.iter().position(|c| *c == Some("fecha")) else {
        return Err(ScError::InvalidInput);
    };
    if columnas.iter().flatten().count() < 2 {
        return Err(ScError::InvalidInput);
    }
    let mut acumulada = String::new();
    for linea in lineas {
        let linea = linea.map_err(|_| ScError::InvalidInput)?;
        if !acumulada.is_empty() {
            acumulada.push('\n');
        }
        acumulada.push_str(&linea);
        if comillas_abiertas(&acumulada) && acumulada.len() < 64 * 1024 {
            continue;
        }
        let linea = std::mem::take(&mut acumulada);
        let celdas = celdas_csv(&linea, sep);
        let Some(cuando) = celdas.get(i_fecha).and_then(|f| momento(f)) else {
            if !linea.trim().is_empty() {
                a.ignoradas += 1;
            }
            continue;
        };
        let celda = |nombre: &str| {
            columnas
                .iter()
                .position(|c| *c == Some(nombre))
                .and_then(|i| celdas.get(i))
                .and_then(|v| numero(v))
        };
        if let Some(v) = celda("peso") {
            a.poner(Muestra {
                tipo: TipoMuestra::Peso,
                momento: cuando,
                valor: v,
                valor2: None,
            });
        }
        if let Some(v) = celda("peso_lb") {
            a.poner(Muestra {
                tipo: TipoMuestra::Peso,
                momento: cuando,
                valor: formulas::fijo(v * 0.453_592_37, 2),
                valor2: None,
            });
        }
        if let Some(v) = celda("pasos") {
            *a.pasos.entry((cuando.date(), String::new())).or_default() += v;
        }
        if let Some(v) = celda("sueno_min").or_else(|| celda("sueno_h").map(|h| h * 60.0)) {
            *a.sueno.entry(cuando.date()).or_default() += v;
        }
        if let Some(v) = celda("pulso") {
            a.poner(Muestra {
                tipo: TipoMuestra::PulsoReposo,
                momento: cuando,
                valor: v.round(),
                valor2: None,
            });
        }
        if let (Some(s), Some(d)) = (celda("sistolica"), celda("diastolica")) {
            a.tension.insert(cuando, (Some(s), Some(d)));
        }
        if let Some(v) = celda("glucosa") {
            a.poner(Muestra {
                tipo: TipoMuestra::Glucosa,
                momento: cuando,
                valor: v,
                valor2: None,
            });
        }
    }
    Ok(a.cerrar(Formato::CsvActividad))
}

fn leer_json(texto: &str) -> ScResult<Lote> {
    let valor: serde_json::Value =
        serde_json::from_str(texto).map_err(|_| ScError::InvalidInput)?;
    let lista = valor
        .as_array()
        .or_else(|| valor.get("muestras").and_then(|v| v.as_array()))
        .or_else(|| valor.get("samples").and_then(|v| v.as_array()))
        .or_else(|| valor.get("data").and_then(|v| v.as_array()))
        .ok_or(ScError::InvalidInput)?;
    let mut a = Acumulador::nuevo();
    for e in lista {
        let campo = |nombres: &[&str]| nombres.iter().find_map(|n| e.get(*n));
        let cuando = campo(&["date", "fecha", "data", "timestamp"])
            .and_then(|v| v.as_str())
            .and_then(momento);
        let tipo = campo(&["type", "tipo"])
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let v1 = campo(&["value", "valor"]).and_then(serde_json::Value::as_f64);
        let v2 = campo(&["value2", "valor2", "diastolic", "diastolica"])
            .and_then(serde_json::Value::as_f64);
        let (Some(cuando), Some(v)) = (cuando, v1) else {
            a.ignoradas += 1;
            continue;
        };
        match tipo.to_lowercase().as_str() {
            "weight" | "peso" => a.poner(Muestra {
                tipo: TipoMuestra::Peso,
                momento: cuando,
                valor: v,
                valor2: None,
            }),
            "steps" | "pasos" | "passos" => {
                *a.pasos.entry((cuando.date(), String::new())).or_default() += v;
            }
            "sleep" | "sleep_minutes" | "sueno" | "sono" => {
                *a.sueno.entry(cuando.date()).or_default() += v;
            }
            "resting_hr" | "resting_heart_rate" | "pulso_reposo" => {
                a.poner(Muestra {
                    tipo: TipoMuestra::PulsoReposo,
                    momento: cuando,
                    valor: v.round(),
                    valor2: None,
                });
            }
            "blood_pressure" | "tension" | "pressao" => {
                a.tension.insert(cuando, (Some(v), v2));
            }
            "glucose" | "glucosa" | "glicose" => {
                a.poner(Muestra {
                    tipo: TipoMuestra::Glucosa,
                    momento: cuando,
                    valor: v,
                    valor2: None,
                });
            }
            _ => a.ignoradas += 1,
        }
    }
    Ok(a.cerrar(Formato::Json))
}

/// Lee un archivo y reconoce su formato por el contenido, no por la extensión.
///
/// # Errors
///
/// [`ScError::FileNotFound`] si no se puede abrir; [`ScError::InvalidInput`] si
/// pesa demasiado o no es ninguno de los tres formatos.
pub fn leer(ruta: &Path) -> ScResult<Lote> {
    let archivo = std::fs::File::open(ruta).map_err(|_| ScError::FileNotFound)?;
    let tam = archivo.metadata().map_err(|_| ScError::FileNotFound)?.len();
    if tam == 0 || tam > MAXIMO_BYTES {
        return Err(ScError::InvalidInput);
    }
    let mut lector = BufReader::new(archivo);
    if lector
        .fill_buf()
        .map_err(|_| ScError::InvalidInput)?
        .starts_with(b"PK\x03\x04")
    {
        return leer_zip(lector.into_inner());
    }
    leer_de(lector, tam)
}

/// Las exportaciones comprimidas: se lee el primer archivo reconocible del
/// `.zip` (la exportación XML si la hay; si no, un CSV o un JSON), sin
/// descomprimir nada a disco.
fn leer_zip(archivo: std::fs::File) -> ScResult<Lote> {
    let mut zip = zip::ZipArchive::new(archivo).map_err(|_| ScError::InvalidInput)?;
    let mut elegido: Option<(usize, u8)> = None;
    for i in 0..zip.len() {
        let Ok(entrada) = zip.by_index_raw(i) else {
            continue;
        };
        let Ok(nombre) = entrada.name().map(|n| n.to_lowercase()) else {
            continue;
        };
        if entrada.is_dir() || nombre.contains("__macosx") {
            continue;
        }
        let prioridad = if nombre.ends_with("export.xml") {
            0
        } else if nombre.ends_with(".xml") && !nombre.contains("cda") {
            1
        } else if nombre.ends_with(".csv") {
            2
        } else if nombre.ends_with(".json") {
            3
        } else {
            continue;
        };
        if elegido.is_none_or(|(_, p)| prioridad < p) {
            elegido = Some((i, prioridad));
        }
    }
    let (indice, _) = elegido.ok_or(ScError::InvalidInput)?;
    let entrada = zip.by_index(indice).map_err(|_| ScError::InvalidInput)?;
    let tam = entrada.size();
    if tam == 0 || tam > MAXIMO_BYTES * 4 {
        return Err(ScError::InvalidInput);
    }
    leer_de(BufReader::new(entrada.take(MAXIMO_BYTES * 4)), tam)
}

fn leer_de(mut lector: impl BufRead, tam: u64) -> ScResult<Lote> {
    let inicio = lector.fill_buf().map_err(|_| ScError::InvalidInput)?;
    let cabeza = String::from_utf8_lossy(&inicio[..inicio.len().min(4096)]).to_string();
    let c = cabeza.trim_start_matches('\u{feff}').trim_start();
    if c.starts_with("<?xml") || c.starts_with('<') {
        leer_xml(lector)
    } else if c.starts_with('[') || c.starts_with('{') {
        if tam > 64 << 20 {
            return Err(ScError::InvalidInput);
        }
        let mut texto = String::new();
        lector
            .read_to_string(&mut texto)
            .map_err(|_| ScError::InvalidInput)?;
        leer_json(&texto)
    } else {
        leer_csv(lector)
    }
}

// --- Previsualización y guardado ---------------------------------------------------

fn huella(m: &Muestra) -> String {
    let cuando = match m.tipo {
        // Lo diario cuenta una vez por día, venga del archivo que venga.
        TipoMuestra::Pasos | TipoMuestra::Sueno | TipoMuestra::PulsoReposo => {
            fechas::clave(m.momento.date())
        }
        _ => fechas::texto(m.momento),
    };
    let texto = format!("{:?}|{cuando}|{:.2}|{:?}", m.tipo, m.valor, m.valor2);
    format!("{:x}", Sha256::digest(texto.as_bytes()))
}

fn es_nueva(conn: &rusqlite::Connection, m: &Muestra, h: &str) -> ScResult<bool> {
    let vista: bool = conn
        .query_row(
            "SELECT 1 FROM esc_importados WHERE huella = ?1",
            [h],
            |_| Ok(true),
        )
        .optional()
        .map_err(fallo)?
        .unwrap_or(false);
    if vista {
        return Ok(false);
    }
    let dia = fechas::clave(m.momento.date());
    // Lo anotado a mano manda: no se pisa un día que ya tiene su dato.
    let ocupado: bool = match m.tipo {
        TipoMuestra::Pasos => conn.query_row(
            "SELECT steps_count > 0 FROM daily_summaries WHERE date_key = ?1",
            [&dia],
            |f| f.get(0),
        ),
        TipoMuestra::Sueno => conn.query_row(
            "SELECT sleep_duration_minutes > 0 FROM daily_summaries WHERE date_key = ?1",
            [&dia],
            |f| f.get(0),
        ),
        TipoMuestra::PulsoReposo => conn.query_row(
            "SELECT resting_heart_rate_bpm IS NOT NULL FROM daily_summaries WHERE date_key = ?1",
            [&dia],
            |f| f.get(0),
        ),
        TipoMuestra::Peso => conn.query_row(
            "SELECT 1 FROM body_measurements WHERE measured_at = ?1 AND abs(weight_kg - ?2) < 0.05",
            params![fechas::texto(m.momento), m.valor],
            |_| Ok(true),
        ),
        _ => Ok(false),
    }
    .optional()
    .map_err(fallo)?
    .unwrap_or(false);
    Ok(!ocupado)
}

/// Lo que traería el lote, sin escribir nada.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn previsualizar(db: &BaseDeDatos, lote: &Lote) -> ScResult<VistaPrevia> {
    let mut conn = db.conexion()?;
    let tx = db::lectura_coherente(&mut conn)?;
    let mut por: BTreeMap<TipoMuestra, (u32, u32, NaiveDateTime, NaiveDateTime)> = BTreeMap::new();
    let mut nuevas = 0;
    for m in &lote.muestras {
        let n = es_nueva(&tx, m, &huella(m))?;
        let e = por.entry(m.tipo).or_insert((0, 0, m.momento, m.momento));
        e.0 += 1;
        if n {
            e.1 += 1;
            nuevas += 1;
        }
        e.2 = e.2.min(m.momento);
        e.3 = e.3.max(m.momento);
    }
    Ok(VistaPrevia {
        formato: lote.formato,
        tipos: por
            .into_iter()
            .map(|(tipo, (muestras, nuevas, d, h))| ResumenTipo {
                tipo,
                muestras,
                nuevas,
                desde: fechas::clave(d.date()),
                hasta: fechas::clave(h.date()),
            })
            .collect(),
        nuevas,
        ignoradas: lote.ignoradas,
        recortado: lote.recortado,
    })
}

/// Guarda las muestras nuevas del lote. Devuelve cuántas guardó.
///
/// # Errors
///
/// [`ScError::NotFound`] sin perfil (hace falta la altura para el IMC y las
/// metas del día para los resúmenes diarios).
pub fn confirmar(db: &BaseDeDatos, lote: &Lote) -> ScResult<u32> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let ficha = perfil::exigir(&tx)?;
    let ahora = fechas::texto(fechas::ahora());
    let mut guardadas = 0;
    let mut muestras: Vec<&Muestra> = lote.muestras.iter().collect();
    muestras.sort_by_key(|m| m.momento);
    for m in muestras {
        let h = huella(m);
        if !es_nueva(&tx, m, &h)? {
            continue;
        }
        let dia = fechas::clave(m.momento.date());
        match m.tipo {
            TipoMuestra::Peso => {
                let imc = formulas::imc(m.valor, ficha.perfil.altura_cm);
                tx.execute(
                    "INSERT INTO body_measurements (measured_at, date_key, source, weight_kg, trend_weight_kg, bmi)
                     VALUES (?1, ?2, 'import', ?3, ?3, ?4)",
                    params![fechas::texto(m.momento), dia, m.valor, imc],
                )
                .map_err(fallo)?;
            }
            TipoMuestra::Pasos | TipoMuestra::Sueno | TipoMuestra::PulsoReposo => {
                let metas = crate::comida::metas_del_dia(&tx, &dia)?;
                tx.execute(
                    "INSERT INTO daily_summaries (date_key, calorie_target_kcal, protein_target_g, carbs_target_g, fat_target_g)
                     VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT (date_key) DO NOTHING",
                    params![dia, metas.kcal, metas.proteina_g as i64, metas.carbohidratos_g as i64, metas.grasa_g as i64],
                )
                .map_err(fallo)?;
                let sql = match m.tipo {
                    TipoMuestra::Pasos => "UPDATE daily_summaries SET steps_count = ?2, active_calories_from_steps = ?3 WHERE date_key = ?1",
                    TipoMuestra::Sueno => "UPDATE daily_summaries SET sleep_duration_minutes = ?2 WHERE date_key = ?1 AND ?3 >= 0",
                    _ => "UPDATE daily_summaries SET resting_heart_rate_bpm = ?2 WHERE date_key = ?1 AND ?3 >= 0",
                };
                let v = m.valor as i64;
                tx.execute(sql, params![dia, v, formulas::kcal_de_pasos(v)])
                    .map_err(fallo)?;
            }
            TipoMuestra::Tension | TipoMuestra::Glucosa => {
                let kind = if m.tipo == TipoMuestra::Tension {
                    "blood_pressure"
                } else {
                    "glucose"
                };
                tx.execute(
                    "INSERT OR IGNORE INTO vital_readings (kind, measured_at, date_key, primary_value, secondary_value, source, external_id)
                     VALUES (?1, ?2, ?3, ?4, ?5, 'import', ?6)",
                    params![kind, fechas::texto(m.momento), dia, m.valor, m.valor2, format!("nb-import-{}", &h[..32])],
                )
                .map_err(fallo)?;
            }
        }
        tx.execute(
            "INSERT INTO esc_importados (huella, tipo, importado_en) VALUES (?1, ?2, ?3)",
            params![h, format!("{:?}", m.tipo), ahora],
        )
        .map_err(fallo)?;
        guardadas += 1;
    }
    tx.commit().map_err(fallo)?;
    tracing::info!(muestras = guardadas, "historial importado");
    Ok(guardadas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    fn archivo(nombre: &str, contenido: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("sc-importar-{}-{nombre}", std::process::id()));
        std::fs::write(&p, contenido).unwrap();
        p
    }

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<HealthData locale="es_ES">
 <Record type="HKQuantityTypeIdentifierBodyMass" sourceName="Báscula" unit="kg" startDate="2025-01-10 07:30:00 +0100" endDate="2025-01-10 07:30:00 +0100" value="72.4"/>
 <Record type="HKQuantityTypeIdentifierStepCount" sourceName="Reloj" unit="count" startDate="2025-01-10 09:00:00 +0100" endDate="2025-01-10 09:10:00 +0100" value="1200"/>
 <Record type="HKQuantityTypeIdentifierStepCount" sourceName="Reloj" unit="count" startDate="2025-01-10 18:00:00 +0100" endDate="2025-01-10 18:30:00 +0100" value="3000"/>
 <Record type="HKQuantityTypeIdentifierStepCount" sourceName="Teléfono" unit="count" startDate="2025-01-10 18:00:00 +0100" endDate="2025-01-10 18:30:00 +0100" value="2900"/>
 <Record type="HKQuantityTypeIdentifierBloodPressureSystolic" unit="mmHg" startDate="2025-01-10 08:00:00 +0100" endDate="2025-01-10 08:00:00 +0100" value="122"/>
 <Record type="HKQuantityTypeIdentifierBloodPressureDiastolic" unit="mmHg" startDate="2025-01-10 08:00:00 +0100" endDate="2025-01-10 08:00:00 +0100" value="79"/>
 <Record type="HKCategoryTypeIdentifierSleepAnalysis" startDate="2025-01-09 23:30:00 +0100" endDate="2025-01-10 06:45:00 +0100" value="HKCategoryValueSleepAnalysisAsleepCore"/>
 <Record type="HKQuantityTypeIdentifierBodyMass" unit="kg" startDate="2025-01-11 07:30:00 +0100" endDate="2025-01-11 07:30:00 +0100" value="900"/>
</HealthData>"#;

    #[test]
    fn el_xml_de_salud_se_normaliza_sin_contar_dos_veces_los_pasos() {
        let p = archivo("salud.xml", XML);
        let lote = leer(&p).unwrap();
        assert_eq!(lote.formato, Formato::XmlSalud);
        let de = |t| {
            lote.muestras
                .iter()
                .filter(|m| m.tipo == t)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            de(TipoMuestra::Pasos)[0].valor,
            4200.0,
            "el reloj suma más que el teléfono"
        );
        assert_eq!(de(TipoMuestra::Sueno)[0].valor, 435.0);
        assert_eq!(de(TipoMuestra::Tension)[0].valor2, Some(79.0));
        assert_eq!(de(TipoMuestra::Peso).len(), 1);
        assert_eq!(lote.ignoradas, 1, "900 kg no es un peso");
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn importar_dos_veces_el_mismo_archivo_no_duplica_y_no_pisa_lo_manual() {
        let db = base_con_perfil();
        let p = archivo("dos.xml", XML);
        let lote = leer(&p).unwrap();
        let vista = previsualizar(&db, &lote).unwrap();
        assert_eq!(vista.nuevas, 4);
        assert_eq!(confirmar(&db, &lote).unwrap(), 4);
        assert_eq!(previsualizar(&db, &lote).unwrap().nuevas, 0);
        assert_eq!(confirmar(&db, &lote).unwrap(), 0);
        let pasos: i64 = db
            .conexion()
            .unwrap()
            .query_row(
                "SELECT steps_count FROM daily_summaries WHERE date_key = '2025-01-10'",
                [],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(pasos, 4200);
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn un_record_en_varias_lineas_se_lee() {
        let p = archivo(
            "multi.xml",
            "<?xml version=\"1.0\"?>\n<HealthData>\n <Record type=\"HKQuantityTypeIdentifierBodyMass\"\n   unit=\"kg\" startDate=\"2025-01-10 07:30:00 +0100\"\n   endDate=\"2025-01-10 07:30:00 +0100\" value=\"72.4\">\n  <MetadataEntry key=\"a\" value=\"b\"/>\n </Record>\n</HealthData>\n",
        );
        let lote = leer(&p).unwrap();
        assert!(lote
            .muestras
            .iter()
            .any(|m| m.tipo == TipoMuestra::Peso && (m.valor - 72.4).abs() < 1e-9));
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn el_csv_respeta_comillas_y_separadores_dentro() {
        let p = archivo(
            "comillas.csv",
            "\"Fecha\",\"Notas\",\"Peso\",\"Pasos\"\n\"2025-02-01\",\"dijo \"\"hola\"\", luego\nsiguió\",\"70.5\",\"8000\"\n",
        );
        let lote = leer(&p).unwrap();
        assert!(lote
            .muestras
            .iter()
            .any(|m| m.tipo == TipoMuestra::Peso && (m.valor - 70.5).abs() < 1e-9));
        assert_eq!(
            celdas_csv("a,\"b,c\",\"d\"\"e\"", ','),
            ["a", "b,c", "d\"e"]
        );
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn una_exportacion_en_zip_se_lee_sin_descomprimir_a_disco() {
        use std::io::Write;
        let p = std::env::temp_dir().join(format!("sc-importar-{}-export.zip", std::process::id()));
        {
            let f = std::fs::File::create(&p).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            z.start_file("leeme.txt", o).unwrap();
            z.write_all(b"nada").unwrap();
            z.start_file("exportacion/export.xml", o).unwrap();
            z.write_all(XML.as_bytes()).unwrap();
            z.finish().unwrap();
        }
        let lote = leer(&p).unwrap();
        assert!(lote.muestras.iter().any(|m| m.tipo == TipoMuestra::Peso));
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn el_csv_reconoce_cabeceras_en_tres_idiomas_y_el_json_generico() {
        let p = archivo(
            "act.csv",
            "Fecha;Pasos;Peso;Sueño horas\n2025-02-01;8000;70,5;7,5\n2025-02-02;9000;;\nbasura\n",
        );
        let lote = leer(&p).unwrap();
        assert_eq!(lote.formato, Formato::CsvActividad);
        assert_eq!(
            lote.muestras
                .iter()
                .filter(|m| m.tipo == TipoMuestra::Pasos)
                .count(),
            2
        );
        assert!(lote
            .muestras
            .iter()
            .any(|m| m.tipo == TipoMuestra::Sueno && m.valor == 450.0));
        assert_eq!(lote.ignoradas, 1);
        let _ = std::fs::remove_file(p);
        let j = archivo(
            "m.json",
            r#"[{"date":"2025-03-01T08:00:00","type":"glucose","value":96},{"fecha":"2025-03-01","tipo":"peso","valor":71}]"#,
        );
        let lote = leer(&j).unwrap();
        assert_eq!(lote.formato, Formato::Json);
        assert_eq!(lote.muestras.len(), 2);
        let _ = std::fs::remove_file(j);
        let malo = archivo("malo.csv", "nada,que,ver\n1,2,3\n");
        assert_eq!(leer(&malo).err(), Some(ScError::InvalidInput));
        let _ = std::fs::remove_file(malo);
    }
}
