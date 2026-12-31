//! Lectura del puente de precios de NB Capital (contrato `nb.capital.precios`, esquema 1).
//!
//! NB Capital publica, solo si la persona lo activa allí, un índice de solo lectura con el
//! último precio por kilo, litro o unidad de cada producto que registró:
//! `nb-digital/puentes/nb.capital/precios-v1.json` en la carpeta común de la suite. NB SelfCare
//! lo lee para estimar el costo de la lista de la compra cuando la persona no anotó un precio.
//!
//! Reglas:
//! * **Tolerante a su ausencia.** Sin archivo, ilegible, con otro esquema u otro propietario,
//!   la lista funciona igual con los precios anotados: nunca es un error para la interfaz.
//! * **Solo lectura.** No se escribe ni se borra nada en la carpeta de NB Capital.
//! * **El precio anotado manda.** Es una decisión explícita de la persona sobre ese
//!   ingrediente; el de NB Capital solo llena los huecos.
//! * **Solo `kg`.** La lista suma gramos: un precio por litro o por unidad no se puede
//!   convertir sin conocer la densidad o el peso de la pieza, así que no se usa.
//! * **Una sola moneda.** Si el índice trae varias, se usa la más frecuente entre los
//!   productos por kilo para que el total nunca mezcle monedas.
//!
//! Se relee solo cuando cambia la fecha de modificación del archivo.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Nombre del archivo del esquema 1.
const ARCHIVO: &str = "precios-v1.json";
/// NB Capital publica como mucho 5000 productos; con nombres largos cabe holgado en 2 MiB.
const MAX_BYTES: u64 = 2 * 1024 * 1024;
const MAX_PRODUCTOS: usize = 5000;

#[derive(Debug, Deserialize)]
struct IndiceCrudo {
    esquema: u32,
    propietario: String,
    generado: String,
    productos: Vec<ProductoCrudo>,
}

#[derive(Debug, Deserialize)]
struct ProductoCrudo {
    clave: String,
    unidad: String,
    precio: f64,
    moneda: String,
    observado: String,
}

/// Un precio por kilo publicado por NB Capital, ya validado.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecioKg {
    pub precio: f64,
    pub moneda: String,
    pub observado: String,
}

/// El índice listo para cruzar: clave normalizada → precio por kilo en la moneda elegida.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Indice {
    pub generado: String,
    pub moneda: Option<String>,
    pub por_clave: HashMap<String, PrecioKg>,
    /// Productos del índice, de cualquier unidad y moneda (para Ajustes).
    pub productos: u32,
}

/// Estado del puente para Ajustes → NB Hub.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoPrecios {
    /// Hay un índice válido de NB Capital.
    pub disponible: bool,
    /// Productos publicados por NB Capital.
    pub productos: u32,
    /// Productos con precio por kilo en la moneda usada.
    pub por_kilo: u32,
    pub moneda: Option<String>,
    /// Fecha UTC en que NB Capital generó el índice.
    pub generado: Option<String>,
}

impl EstadoPrecios {
    #[must_use]
    pub fn de(indice: Option<&Indice>) -> Self {
        match indice {
            Some(i) => Self {
                disponible: true,
                productos: i.productos,
                por_kilo: u32::try_from(i.por_clave.len()).unwrap_or(u32::MAX),
                moneda: i.moneda.clone(),
                generado: Some(i.generado.clone()),
            },
            None => Self {
                disponible: false,
                productos: 0,
                por_kilo: 0,
                moneda: None,
                generado: None,
            },
        }
    }
}

/// Minúsculas, sin tildes y con un solo espacio: la misma clave de cruce que publica
/// NB Capital (`puente_precios::clave`), para que «Arroz  Blanco» y «arroz blanco» coincidan.
#[must_use]
pub fn clave(nombre: &str) -> String {
    let sin_tildes: String = nombre
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            'ç' | 'Ç' => 'c',
            otro => otro,
        })
        .collect::<String>()
        .to_lowercase();
    sin_tildes.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fecha_valida(s: &str) -> bool {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}

/// Interpreta y valida el documento. `None` si no es un índice de NB Capital esquema 1.
#[must_use]
pub fn interpretar(bytes: &[u8]) -> Option<Indice> {
    let crudo: IndiceCrudo = serde_json::from_slice(bytes).ok()?;
    if crudo.esquema != 1 || crudo.propietario != "nb.capital" || crudo.generado.len() > 40 {
        return None;
    }
    let total = crudo.productos.len().min(MAX_PRODUCTOS);
    let validos: Vec<&ProductoCrudo> = crudo
        .productos
        .iter()
        .take(MAX_PRODUCTOS)
        .filter(|p| {
            p.unidad == "kg"
                && p.precio.is_finite()
                && (0.0..=1_000_000.0).contains(&p.precio)
                && p.moneda.len() == 3
                && p.moneda.bytes().all(|b| b.is_ascii_uppercase())
                && fecha_valida(&p.observado)
                && !p.clave.trim().is_empty()
                && p.clave.len() <= 200
        })
        .collect();
    // La moneda más frecuente; a igualdad, la primera en orden alfabético (determinista).
    let mut cuenta: HashMap<&str, usize> = HashMap::new();
    for p in &validos {
        *cuenta.entry(p.moneda.as_str()).or_default() += 1;
    }
    let moneda = cuenta
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(m, _)| m.to_owned());
    let mut por_clave: HashMap<String, PrecioKg> = HashMap::new();
    if let Some(m) = &moneda {
        for p in validos.into_iter().filter(|p| &p.moneda == m) {
            let k = clave(&p.clave);
            let nuevo = PrecioKg {
                precio: p.precio,
                moneda: p.moneda.clone(),
                observado: p.observado.clone(),
            };
            match por_clave.get(&k) {
                // Dos productos que normalizan igual: el observado más tarde.
                Some(actual) if actual.observado >= nuevo.observado => {}
                _ => {
                    por_clave.insert(k, nuevo);
                }
            }
        }
    }
    Some(Indice {
        generado: crudo.generado,
        moneda,
        por_clave,
        productos: u32::try_from(total).unwrap_or(u32::MAX),
    })
}

/// `nb-digital/puentes/nb.capital/` en la carpeta común de la suite.
///
/// Con un perfil de prueba aislado (`NB_SELFCARE_TEST_DIR`) se busca dentro de él: la QA
/// nunca lee los precios reales de la persona.
#[must_use]
pub fn carpeta() -> Option<PathBuf> {
    if let Some(prueba) = std::env::var_os(crate::paths::TEST_DIR_ENV).filter(|v| !v.is_empty()) {
        return Some(
            PathBuf::from(prueba)
                .join("nb-digital")
                .join("puentes")
                .join("nb.capital"),
        );
    }
    crate::paths::carpeta_suite().map(|b| b.join("puentes").join("nb.capital"))
}

type Cache = Option<(PathBuf, SystemTime, Option<Arc<Indice>>)>;
static CACHE: Mutex<Cache> = Mutex::new(None);

/// Lee el índice de `dir`, reutilizando la última lectura si el archivo no cambió.
#[must_use]
pub fn leer_en(dir: &Path) -> Option<Arc<Indice>> {
    let ruta = dir.join(ARCHIVO);
    let meta = std::fs::symlink_metadata(&ruta).ok()?;
    // Un enlace simbólico o algo que no es un archivo normal no es el índice de NB Capital.
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return None;
    }
    let modificado = meta.modified().ok()?;
    if let Ok(cache) = CACHE.lock() {
        if let Some((r, m, i)) = cache.as_ref() {
            if *r == ruta && *m == modificado {
                return i.clone();
            }
        }
    }
    let leido = std::fs::read(&ruta)
        .ok()
        .and_then(|b| interpretar(&b))
        .map(Arc::new);
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some((ruta, modificado, leido.clone()));
    }
    leido
}

/// El índice actual de la carpeta común, si NB Capital lo publica.
#[must_use]
pub fn leer() -> Option<Arc<Indice>> {
    carpeta().and_then(|d| leer_en(&d))
}

/// El precio por kilo de NB Capital para un ingrediente, probando su clave y sus nombres
/// visibles en los tres idiomas (el producto en NB Capital lo nombra la persona).
#[must_use]
pub fn precio_de<'a>(indice: &'a Indice, nombres: &[&str]) -> Option<&'a PrecioKg> {
    nombres
        .iter()
        .map(|n| clave(n))
        .filter(|k| !k.is_empty())
        .find_map(|k| indice.por_clave.get(&k))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn indice(productos: &str) -> Vec<u8> {
        format!(
            r#"{{"esquema":1,"propietario":"nb.capital","generado":"2026-12-21T10:00:00Z","productos":[{productos}]}}"#
        )
        .into_bytes()
    }

    #[test]
    fn el_indice_valido_se_cruza_por_clave_normalizada_y_solo_por_kilo() {
        let b = indice(
            r#"{"nombre":"Arroz Blanco","clave":"arroz blanco","unidad":"kg","precio":4.2,"moneda":"COP","observado":"2026-12-20"},
               {"nombre":"Leche","clave":"leche","unidad":"l","precio":1.1,"moneda":"COP","observado":"2026-12-20"}"#,
        );
        let i = interpretar(&b).unwrap();
        assert_eq!(i.productos, 2);
        assert_eq!(i.moneda.as_deref(), Some("COP"));
        assert_eq!(precio_de(&i, &["Árroz   BLANCO"]).unwrap().precio, 4.2);
        assert!(precio_de(&i, &["leche"]).is_none());
    }

    #[test]
    fn otro_esquema_otro_propietario_o_basura_no_es_un_indice() {
        assert!(interpretar(b"no es json").is_none());
        assert!(interpretar(
            br#"{"esquema":2,"propietario":"nb.capital","generado":"x","productos":[]}"#
        )
        .is_none());
        assert!(interpretar(
            br#"{"esquema":1,"propietario":"nb.sound","generado":"x","productos":[]}"#
        )
        .is_none());
    }

    #[test]
    fn el_total_nunca_mezcla_monedas() {
        let b = indice(
            r#"{"nombre":"a","clave":"a","unidad":"kg","precio":1,"moneda":"EUR","observado":"2026-12-01"},
               {"nombre":"b","clave":"b","unidad":"kg","precio":2,"moneda":"COP","observado":"2026-12-01"},
               {"nombre":"c","clave":"c","unidad":"kg","precio":3,"moneda":"COP","observado":"2026-12-01"}"#,
        );
        let i = interpretar(&b).unwrap();
        assert_eq!(i.moneda.as_deref(), Some("COP"));
        assert!(precio_de(&i, &["a"]).is_none());
        assert_eq!(EstadoPrecios::de(Some(&i)).por_kilo, 2);
    }

    #[test]
    fn precios_invalidos_se_descartan() {
        let b = indice(
            r#"{"nombre":"a","clave":"a","unidad":"kg","precio":-1,"moneda":"COP","observado":"2026-12-01"},
               {"nombre":"b","clave":"b","unidad":"kg","precio":2,"moneda":"cop","observado":"2026-12-01"},
               {"nombre":"c","clave":"c","unidad":"kg","precio":3,"moneda":"COP","observado":"ayer"}"#,
        );
        assert!(interpretar(&b).unwrap().por_clave.is_empty());
    }

    #[test]
    fn sin_archivo_no_hay_indice_y_se_relee_al_cambiar() {
        let dir = std::env::temp_dir().join(format!("sc-precios-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(leer_en(&dir).is_none());
        std::fs::write(
            dir.join(ARCHIVO),
            indice(r#"{"nombre":"a","clave":"a","unidad":"kg","precio":1,"moneda":"COP","observado":"2026-12-01"}"#),
        )
        .unwrap();
        assert_eq!(leer_en(&dir).unwrap().por_clave.len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(leer_en(&dir).is_none());
    }
}
