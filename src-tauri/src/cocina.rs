//! Cocina: el catálogo de recetas, el modo nevera y el modo cocina.
//!
//! Las recetas viajan con la aplicación (`semilla/recetas.json`), escritas por el
//! proyecto en los tres idiomas. Sus valores nutricionales no se copian a mano:
//! se calculan con los gramos de cada ingrediente y la tabla de alimentos de
//! referencia que ya siembra Comida (`semilla/alimentos.json`). Así una receta y
//! un registro hecho alimento a alimento dan las mismas cifras.
//!
//! La búsqueda usa FTS5 en una base en memoria, construida al primer uso: el
//! catálogo es de solo lectura y no tiene sentido copiarlo a la base del
//! usuario ni a sus copias de seguridad.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{LazyLock, Mutex, OnceLock};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::idioma::{self, Idioma};
use crate::{comida, fechas, formulas};

const RECETAS: &str = include_str!("../semilla/recetas.json");
const ALIMENTOS: &str = include_str!("../semilla/alimentos.json");

/// Cota de resultados de cualquier lista que cruza el puente.
const MAXIMO: usize = 200;

#[derive(Deserialize, Clone)]
struct Tri {
    es: String,
    en: String,
    pt: String,
}

impl Tri {
    fn en(&self, i: Idioma) -> &str {
        match i {
            Idioma::Es => &self.es,
            Idioma::En => &self.en,
            Idioma::Pt => &self.pt,
        }
    }
}

#[derive(Deserialize, Clone)]
struct Pasos {
    es: Vec<String>,
    en: Vec<String>,
    pt: Vec<String>,
}

#[derive(Deserialize, Clone)]
struct SemillaReceta {
    id: String,
    nombre: Tri,
    momento: String,
    minutos: u32,
    dificultad: u8,
    costo: u8,
    raciones: u32,
    ingredientes: Vec<(String, f64)>,
    pasos: Pasos,
    temporizadores: Vec<u32>,
}

/// Lo que hace falta de un alimento de referencia, por 100 g.
#[derive(Deserialize, Clone)]
pub(crate) struct Referencia {
    nombre: Tri,
    kcal_per100g: f64,
    protein_per100g: f64,
    carbs_per100g: f64,
    fat_per100g: f64,
    fiber_per100g: f64,
}

struct Catalogo {
    recetas: Vec<SemillaReceta>,
    alimentos: HashMap<String, Referencia>,
    busqueda: Mutex<Connection>,
}

fn catalogo() -> ScResult<&'static Catalogo> {
    static CATALOGO: OnceLock<Catalogo> = OnceLock::new();
    if let Some(c) = CATALOGO.get() {
        return Ok(c);
    }
    let recetas: Vec<SemillaReceta> =
        serde_json::from_str(RECETAS).map_err(|_| ScError::Internal)?;
    let lista: Vec<Referencia> = serde_json::from_str(ALIMENTOS).map_err(|_| ScError::Internal)?;
    let alimentos: HashMap<String, Referencia> = lista
        .into_iter()
        .map(|a| (a.nombre.en.clone(), a))
        .collect();
    let conn = Connection::open_in_memory().map_err(fallo)?;
    conn.execute_batch(
        "CREATE VIRTUAL TABLE recetas USING fts5(id UNINDEXED, texto, tokenize = 'unicode61 remove_diacritics 2')",
    )
    .map_err(fallo)?;
    for r in &recetas {
        let mut texto = format!("{} {} {}", r.nombre.es, r.nombre.en, r.nombre.pt);
        for (clave, _) in &r.ingredientes {
            if let Some(a) = alimentos.get(clave) {
                texto.push_str(&format!(" {} {} {}", a.nombre.es, a.nombre.en, a.nombre.pt));
            }
        }
        conn.execute(
            "INSERT INTO recetas (id, texto) VALUES (?1, ?2)",
            [&r.id, &texto],
        )
        .map_err(fallo)?;
    }
    let _ = CATALOGO.set(Catalogo {
        recetas,
        alimentos,
        busqueda: Mutex::new(conn),
    });
    CATALOGO.get().ok_or(ScError::Internal)
}

/// Cómo se compra un ingrediente: nadie compra «arroz cocido».
#[derive(Deserialize)]
struct EnTienda {
    nombre: Tri,
    /// Gramos que hay que comprar por cada gramo de la receta.
    factor: f64,
    /// Lo que pesa una unidad, si se compra por unidades.
    #[serde(default)]
    unidad: Option<f64>,
    /// Se mide en mililitros.
    #[serde(default)]
    liquido: bool,
}

/// Lo que hay que comprar de un ingrediente para `gramos` ya preparados.
pub(crate) struct Compra {
    pub nombre: String,
    pub gramos: f64,
    pub unidades: Option<u32>,
    pub liquido: bool,
}

static EN_TIENDA: LazyLock<BTreeMap<String, EnTienda>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../semilla/compra.json")).unwrap_or_default()
});

/// Pasa un ingrediente de receta a producto de tienda, redondeado hacia arriba:
/// unidades enteras o decenas de gramos.
pub(crate) fn en_tienda(clave: &str, gramos: f64) -> Compra {
    let Some(p) = EN_TIENDA.get(clave) else {
        return Compra {
            nombre: nombre_de_ingrediente(clave),
            gramos: formulas::fijo(gramos, 0),
            unidades: None,
            liquido: false,
        };
    };
    let g = gramos * p.factor;
    // Un sobrante mínimo no obliga a comprar otra unidad.
    let unidades = p.unidad.map(|u| (g / u - 0.15).ceil().max(1.0));
    Compra {
        nombre: p.nombre.en(idioma::actual()).to_owned(),
        gramos: match (unidades, p.unidad) {
            (Some(n), Some(u)) => formulas::fijo(n * u, 0),
            _ if g >= 100.0 => (g / 10.0 - 0.01).ceil() * 10.0,
            _ => (g / 5.0 - 0.01).ceil() * 5.0,
        },
        unidades: unidades.map(|n| n as u32),
        liquido: p.liquido,
    }
}

/// Un nombre en los tres idiomas, para quien puede hablar otro distinto del de este equipo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TresIdiomas {
    pub es: String,
    pub en: String,
    pub pt: String,
}

impl From<&Tri> for TresIdiomas {
    fn from(t: &Tri) -> Self {
        Self {
            es: t.es.clone(),
            en: t.en.clone(),
            pt: t.pt.clone(),
        }
    }
}

/// El nombre con que se compra un ingrediente, en los tres idiomas.
pub(crate) fn tres_nombres_en_tienda(clave: &str) -> TresIdiomas {
    EN_TIENDA
        .get(clave)
        .map(|p| TresIdiomas::from(&p.nombre))
        .or_else(|| {
            catalogo()
                .ok()
                .and_then(|c| c.alimentos.get(clave))
                .map(|a| TresIdiomas::from(&a.nombre))
        })
        .unwrap_or_else(|| TresIdiomas {
            es: clave.to_owned(),
            en: clave.to_owned(),
            pt: clave.to_owned(),
        })
}

/// El nombre de un ingrediente del catálogo en el idioma de la interfaz.
pub(crate) fn nombre_de_ingrediente(clave: &str) -> String {
    catalogo()
        .ok()
        .and_then(|c| c.alimentos.get(clave))
        .map_or_else(
            || clave.to_owned(),
            |a| a.nombre.en(idioma::actual()).to_owned(),
        )
}

/// Todos los nombres con que se puede llamar a un ingrediente: su clave y su nombre en los
/// tres idiomas. Sirve para cruzarlo con los productos que la persona nombra en NB Capital.
pub(crate) fn nombres_de_ingrediente(clave: &str) -> Vec<String> {
    let mut v = vec![clave.to_owned()];
    if let Some(a) = catalogo().ok().and_then(|c| c.alimentos.get(clave)) {
        v.extend([
            a.nombre.es.clone(),
            a.nombre.en.clone(),
            a.nombre.pt.clone(),
        ]);
    }
    if let Some(p) = EN_TIENDA.get(clave) {
        v.extend([
            p.nombre.es.clone(),
            p.nombre.en.clone(),
            p.nombre.pt.clone(),
        ]);
    }
    v
}

/// Una receta del catálogo con sus cifras por ración.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct RecetaCatalogo {
    pub id: String,
    pub nombre: String,
    /// `breakfast`, `lunch`, `dinner` o `snack`, como en Comida.
    pub momento: String,
    pub minutos: u32,
    /// 1 fácil, 2 media, 3 elaborada.
    pub dificultad: u8,
    /// 1 económica, 2 media, 3 de ocasión.
    pub costo: u8,
    pub raciones: u32,
    pub kcal: f64,
    pub proteina: f64,
    pub carbohidratos: f64,
    pub grasa: f64,
    pub fibra: f64,
    /// Claves de los ingredientes.
    pub ingredientes: Vec<String>,
    /// De 0 a 100: cuánto de la receta hay ya en la despensa.
    pub coincidencia: u8,
    /// Los ingredientes que faltan, ya con su nombre.
    pub faltan: Vec<String>,
}

/// Un ingrediente con su cantidad para las raciones pedidas.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct IngredienteReceta {
    pub clave: String,
    pub nombre: String,
    pub gramos: f64,
    pub en_despensa: bool,
}

/// Un paso del modo cocina; `minutos` es su temporizador, `0` si no lleva.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PasoReceta {
    pub texto: String,
    pub minutos: u32,
}

/// Una receta para cocinarla, escalada.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct DetalleReceta {
    pub receta: RecetaCatalogo,
    pub escala: u32,
    pub ingredientes: Vec<IngredienteReceta>,
    pub pasos: Vec<PasoReceta>,
}

/// Los filtros del catálogo. Todos son opcionales.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct FiltroRecetas {
    pub consulta: Option<String>,
    pub momento: Option<String>,
    pub max_minutos: Option<u32>,
    pub min_proteina: Option<f64>,
    pub max_kcal: Option<f64>,
    pub max_dificultad: Option<u8>,
    pub max_costo: Option<u8>,
    /// Ordena por lo que ya hay en la despensa (modo nevera).
    #[serde(default)]
    pub por_despensa: bool,
}

/// Un ingrediente que se puede marcar en el modo nevera.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct IngredienteDespensa {
    pub clave: String,
    pub nombre: String,
    pub categoria: CategoriaCompra,
    pub en_despensa: bool,
}

/// Grupo de la lista de la compra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum CategoriaCompra {
    Proteinas,
    Lacteos,
    FrutasYVerduras,
    Cereales,
    Legumbres,
    Despensa,
}

/// El grupo de un ingrediente, por su nombre de referencia en inglés. Una tabla
/// de palabras basta para un catálogo cerrado; una clave nueva sin grupo cae en
/// Despensa, que es lo menos sorprendente en una lista de la compra.
#[must_use]
pub fn categoria(clave: &str) -> CategoriaCompra {
    let c = clave.to_ascii_lowercase();
    let palabras: Vec<&str> = c.split(|x: char| !x.is_ascii_alphabetic()).collect();
    // Por palabra y no por subcadena: «boiled» no es aceite ni «eggplant» huevo.
    let tiene = |claves: &[&str]| {
        palabras.iter().any(|w| {
            claves
                .iter()
                .any(|k| *w == *k || w.strip_suffix('s') == Some(k))
        })
    };
    if tiene(&["eggplant", "coconut"]) {
        CategoriaCompra::FrutasYVerduras
    } else if tiene(&["peanut"]) {
        CategoriaCompra::Despensa
    } else if tiene(&["bean", "lentil", "chickpea", "hummus", "edamame", "peas"]) {
        CategoriaCompra::Legumbres
    } else if tiene(&[
        "chicken", "beef", "pork", "salmon", "tuna", "fish", "tilapia", "shrimp", "egg", "turkey",
        "tofu", "ham", "sardine", "bacon", "sausage", "chorizo", "liver", "whey",
    ]) {
        CategoriaCompra::Proteinas
    } else if tiene(&["milk", "yogurt", "cheese", "butter", "cream", "kefir"]) {
        CategoriaCompra::Lacteos
    } else if tiene(&[
        "rice",
        "pasta",
        "bread",
        "oats",
        "oatmeal",
        "quinoa",
        "tortilla",
        "arepa",
        "couscous",
        "granola",
        "baguette",
        "crackers",
        "flakes",
        "croissant",
    ]) {
        CategoriaCompra::Cereales
    } else if tiene(&[
        "oil",
        "sauce",
        "salt",
        "sugar",
        "honey",
        "jam",
        "seed",
        "almond",
        "walnut",
        "peanut",
        "cashew",
        "pistachio",
        "chocolate",
        "mayonnaise",
        "ketchup",
        "panela",
        "coffee",
        "tea",
    ]) {
        CategoriaCompra::Despensa
    } else {
        CategoriaCompra::FrutasYVerduras
    }
}

fn despensa(conn: &Connection) -> ScResult<BTreeSet<String>> {
    let mut st = conn
        .prepare("SELECT ingrediente FROM esc_despensa")
        .map_err(fallo)?;
    let v = st
        .query_map([], |f| f.get::<_, String>(0))
        .map_err(fallo)?
        .collect::<Result<BTreeSet<_>, _>>()
        .map_err(fallo)?;
    Ok(v)
}

fn resumir(c: &Catalogo, r: &SemillaReceta, hay: &BTreeSet<String>) -> RecetaCatalogo {
    let i = idioma::actual();
    let mut t = [0.0f64; 5];
    for (clave, gramos) in &r.ingredientes {
        if let Some(a) = c.alimentos.get(clave) {
            let f = gramos / 100.0;
            t[0] += a.kcal_per100g * f;
            t[1] += a.protein_per100g * f;
            t[2] += a.carbs_per100g * f;
            t[3] += a.fat_per100g * f;
            t[4] += a.fiber_per100g * f;
        }
    }
    let n = f64::from(r.raciones.max(1));
    let tienen = r
        .ingredientes
        .iter()
        .filter(|(k, _)| hay.contains(k))
        .count();
    let total = r.ingredientes.len().max(1);
    RecetaCatalogo {
        id: r.id.clone(),
        nombre: r.nombre.en(i).to_owned(),
        momento: r.momento.clone(),
        minutos: r.minutos,
        dificultad: r.dificultad,
        costo: r.costo,
        raciones: r.raciones,
        kcal: formulas::fijo(t[0] / n, 0),
        proteina: formulas::fijo(t[1] / n, 1),
        carbohidratos: formulas::fijo(t[2] / n, 1),
        grasa: formulas::fijo(t[3] / n, 1),
        fibra: formulas::fijo(t[4] / n, 1),
        ingredientes: r.ingredientes.iter().map(|(k, _)| k.clone()).collect(),
        coincidencia: u8::try_from(tienen * 100 / total).unwrap_or(100),
        faltan: r
            .ingredientes
            .iter()
            .filter(|(k, _)| !hay.contains(k))
            .map(|(k, _)| {
                c.alimentos
                    .get(k)
                    .map_or_else(|| k.clone(), |a| a.nombre.en(i).to_owned())
            })
            .collect(),
    }
}

/// Convierte lo que escribe la persona en una consulta FTS5 segura: solo
/// palabras, cada una como prefijo. Nada de la sintaxis de FTS5 pasa tal cual.
fn consulta_fts(texto: &str) -> Option<String> {
    let palabras: Vec<String> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .take(8)
        .map(|p| format!("\"{}\"*", p.to_lowercase()))
        .collect();
    (!palabras.is_empty()).then(|| palabras.join(" "))
}

/// El catálogo filtrado; en modo nevera, ordenado por coincidencia.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si la consulta es demasiado larga.
pub fn recetas(db: &BaseDeDatos, f: &FiltroRecetas) -> ScResult<Vec<RecetaCatalogo>> {
    let c = catalogo()?;
    let hay = despensa(&*db.conexion()?)?;
    let ids: Option<BTreeSet<String>> = match f.consulta.as_deref().map(str::trim) {
        Some(q) if q.chars().count() > 120 => return Err(ScError::InvalidInput),
        Some(q) if !q.is_empty() => match consulta_fts(q) {
            None => Some(BTreeSet::new()),
            Some(fts) => {
                let conn = c.busqueda.lock().map_err(|_| ScError::Internal)?;
                let mut st = conn
                    .prepare("SELECT id FROM recetas WHERE recetas MATCH ?1 LIMIT 200")
                    .map_err(fallo)?;
                let v = st
                    .query_map([fts], |r| r.get::<_, String>(0))
                    .map_err(fallo)?
                    .collect::<Result<BTreeSet<_>, _>>()
                    .map_err(fallo)?;
                Some(v)
            }
        },
        _ => None,
    };
    let mut salida: Vec<RecetaCatalogo> = c
        .recetas
        .iter()
        .filter(|r| ids.as_ref().is_none_or(|ids| ids.contains(&r.id)))
        .map(|r| resumir(c, r, &hay))
        .filter(|r| f.momento.as_ref().is_none_or(|m| &r.momento == m))
        .filter(|r| f.max_minutos.is_none_or(|m| r.minutos <= m))
        .filter(|r| f.min_proteina.is_none_or(|m| r.proteina >= m))
        .filter(|r| f.max_kcal.is_none_or(|m| r.kcal <= m))
        .filter(|r| f.max_dificultad.is_none_or(|m| r.dificultad <= m))
        .filter(|r| f.max_costo.is_none_or(|m| r.costo <= m))
        .collect();
    if f.por_despensa {
        salida.sort_by(|a, b| {
            b.coincidencia
                .cmp(&a.coincidencia)
                .then(a.faltan.len().cmp(&b.faltan.len()))
                .then(a.minutos.cmp(&b.minutos))
        });
    } else {
        salida.sort_by(|a, b| a.nombre.cmp(&b.nombre));
    }
    salida.truncate(MAXIMO);
    Ok(salida)
}

/// Una receta lista para cocinar, con las cantidades multiplicadas por `escala`.
///
/// # Errors
///
/// [`ScError::NotFound`] si no existe; [`ScError::InvalidInput`] si la escala no
/// es 1, 2, 3 o 4.
pub fn detalle(db: &BaseDeDatos, id: &str, escala: u32) -> ScResult<DetalleReceta> {
    if !(1..=4).contains(&escala) {
        return Err(ScError::InvalidInput);
    }
    let c = catalogo()?;
    let r = c
        .recetas
        .iter()
        .find(|r| r.id == id)
        .ok_or(ScError::NotFound)?;
    let hay = despensa(&*db.conexion()?)?;
    let i = idioma::actual();
    let pasos = match i {
        Idioma::Es => &r.pasos.es,
        Idioma::En => &r.pasos.en,
        Idioma::Pt => &r.pasos.pt,
    };
    let mut receta = resumir(c, r, &hay);
    receta.raciones *= escala;
    Ok(DetalleReceta {
        receta,
        escala,
        ingredientes: r
            .ingredientes
            .iter()
            .map(|(k, g)| IngredienteReceta {
                clave: k.clone(),
                nombre: c
                    .alimentos
                    .get(k)
                    .map_or_else(|| k.clone(), |a| a.nombre.en(i).to_owned()),
                gramos: formulas::fijo(g * f64::from(escala), 0),
                en_despensa: hay.contains(k),
            })
            .collect(),
        pasos: pasos
            .iter()
            .zip(r.temporizadores.iter().chain(std::iter::repeat(&0)))
            .map(|(t, m)| PasoReceta {
                texto: t.clone(),
                minutos: *m,
            })
            .collect(),
    })
}

/// Los ingredientes del catálogo, agrupados, con lo que ya hay marcado.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn ingredientes(db: &BaseDeDatos) -> ScResult<Vec<IngredienteDespensa>> {
    let c = catalogo()?;
    let hay = despensa(&*db.conexion()?)?;
    let claves: BTreeSet<&String> = c
        .recetas
        .iter()
        .flat_map(|r| r.ingredientes.iter().map(|(k, _)| k))
        .collect();
    let mut v: Vec<IngredienteDespensa> = claves
        .into_iter()
        .map(|k| IngredienteDespensa {
            clave: k.clone(),
            nombre: en_tienda(k, 1.0).nombre,
            categoria: categoria(k),
            en_despensa: hay.contains(k),
        })
        .collect();
    v.sort_by(|a, b| a.categoria.cmp(&b.categoria).then(a.nombre.cmp(&b.nombre)));
    Ok(v)
}

/// Marca o desmarca un ingrediente como disponible en casa.
///
/// # Errors
///
/// [`ScError::NotFound`] si no es un ingrediente del catálogo.
pub fn marcar(db: &BaseDeDatos, clave: &str, tiene: bool) -> ScResult<()> {
    let c = catalogo()?;
    if !c.alimentos.contains_key(clave) {
        return Err(ScError::NotFound);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    if tiene {
        tx.execute(
            "INSERT INTO esc_despensa (ingrediente, actualizado_en) VALUES (?1, ?2)
             ON CONFLICT (ingrediente) DO UPDATE SET actualizado_en = excluded.actualizado_en",
            [clave, &fechas::texto(fechas::ahora())],
        )
        .map_err(fallo)?;
    } else {
        tx.execute("DELETE FROM esc_despensa WHERE ingrediente = ?1", [clave])
            .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

/// Los gramos de cada ingrediente para `raciones` de una receta.
pub(crate) fn gramos_para(id: &str, raciones: f64) -> ScResult<Vec<(String, f64)>> {
    let c = catalogo()?;
    let r = c
        .recetas
        .iter()
        .find(|r| r.id == id)
        .ok_or(ScError::NotFound)?;
    let f = raciones / f64::from(r.raciones.max(1));
    Ok(r.ingredientes
        .iter()
        .map(|(k, g)| (k.clone(), g * f))
        .collect())
}

/// Las cifras por ración de una receta, sin despensa.
pub(crate) fn resumen(id: &str) -> ScResult<RecetaCatalogo> {
    let c = catalogo()?;
    let r = c
        .recetas
        .iter()
        .find(|r| r.id == id)
        .ok_or(ScError::NotFound)?;
    Ok(resumir(c, r, &BTreeSet::new()))
}

/// Anota en Comida las raciones comidas de una receta, como sus ingredientes.
///
/// # Errors
///
/// [`ScError::InvalidInput`] fuera de 0,25–8 raciones.
pub fn registrar(
    db: &BaseDeDatos,
    id: &str,
    raciones: f64,
    momento: &str,
) -> ScResult<comida::Registrado> {
    if !(0.25..=8.0).contains(&raciones) {
        return Err(ScError::InvalidInput);
    }
    let gramos = gramos_para(id, raciones)?;
    let porciones = {
        let conn = db.conexion()?;
        gramos
            .iter()
            .map(|(k, g)| Ok((comida::sembrado_por_clave(&conn, k)?, formulas::fijo(*g, 0))))
            .collect::<ScResult<Vec<_>>>()?
    };
    comida::registrar_varios(db, &porciones, momento)
}

// --- Menú sugerido, ayudante de nutrientes y banco semanal ----------------------

/// Una propuesta de día completo con recetas del catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct MenuSugerido {
    pub comidas: Vec<RecetaCatalogo>,
    pub kcal: f64,
    pub proteina: f64,
    pub meta_kcal: i64,
    pub meta_proteina: f64,
}

/// Elige una receta por momento que, sumadas, se acerquen a la meta de calorías y
/// cubran la proteína. Es determinista para un mismo día y despensa; la variedad
/// entre días sale de penalizar suavemente las combinaciones de ayer.
#[must_use]
pub fn elegir_menu(
    candidatas: &[RecetaCatalogo],
    meta_kcal: f64,
    meta_proteina: f64,
    semilla: u64,
) -> Vec<RecetaCatalogo> {
    elegir_menu_variado(candidatas, meta_kcal, meta_proteina, semilla, &|_| 0)
}

/// Penalización por cada vez que una receta ya aparece en el plan. Equivale a unas
/// 120 kcal de desvío: basta para que la semana no repita el mismo menú siete
/// veces, pero no para preferir una receta que deje la proteína muy corta. La
/// rotación por semilla sola (como mucho 72 puntos) no alcanzaba con metas altas.
const PENALIZACION_REPETIDA: f64 = 120.0;

/// Como [`elegir_menu`], pero penaliza las recetas que `usos` dice ya planificadas.
#[must_use]
pub fn elegir_menu_variado(
    candidatas: &[RecetaCatalogo],
    meta_kcal: f64,
    meta_proteina: f64,
    semilla: u64,
    usos: &dyn Fn(&str) -> u32,
) -> Vec<RecetaCatalogo> {
    let de = |m: &str| -> Vec<&RecetaCatalogo> {
        candidatas.iter().filter(|r| r.momento == m).collect()
    };
    let (d, a, c, s) = (de("breakfast"), de("lunch"), de("dinner"), de("snack"));
    let mut mejor: Option<(f64, Vec<RecetaCatalogo>)> = None;
    for (i, x) in d.iter().enumerate() {
        for (j, y) in a.iter().enumerate() {
            for (k, z) in c.iter().enumerate() {
                for l in 0..=s.len() {
                    let mut v = vec![*x, *y, *z];
                    if let Some(w) = s.get(l) {
                        v.push(w);
                    }
                    let kcal: f64 = v.iter().map(|r| r.kcal).sum();
                    let prot: f64 = v.iter().map(|r| r.proteina).sum();
                    let rotacion = ((i + 3 * j + 7 * k + 11 * l) as u64 + semilla) % 13;
                    let puntos = (kcal - meta_kcal).abs()
                        + (meta_proteina - prot).max(0.0) * 8.0
                        + v.iter()
                            .map(|r| 100.0 - f64::from(r.coincidencia))
                            .sum::<f64>()
                            * 0.5
                        + rotacion as f64 * 6.0
                        + v.iter().map(|r| f64::from(usos(&r.id))).sum::<f64>()
                            * PENALIZACION_REPETIDA;
                    if mejor.as_ref().is_none_or(|(p, _)| puntos < *p) {
                        mejor = Some((puntos, v.into_iter().cloned().collect()));
                    }
                }
            }
        }
    }
    mejor.map(|(_, v)| v).unwrap_or_default()
}

/// El menú sugerido para hoy, a partir de las metas del día.
///
/// # Errors
///
/// [`ScError::NotFound`] sin perfil.
pub fn menu_del_dia(db: &BaseDeDatos) -> ScResult<MenuSugerido> {
    let dia = fechas::clave(fechas::hoy());
    let metas = {
        let mut conn = db.conexion()?;
        let tx = db::lectura_coherente(&mut conn)?;
        crate::perfil::exigir(&tx)?;
        comida::metas_del_dia(&tx, &dia)?
    };
    let todas = recetas(db, &FiltroRecetas::default())?;
    let semilla = {
        use chrono::Datelike;
        u64::from(fechas::hoy().ordinal())
    };
    let comidas = elegir_menu(&todas, metas.kcal as f64, metas.proteina_g, semilla);
    Ok(MenuSugerido {
        kcal: formulas::fijo(comidas.iter().map(|r| r.kcal).sum(), 0),
        proteina: formulas::fijo(comidas.iter().map(|r| r.proteina).sum(), 1),
        comidas,
        meta_kcal: metas.kcal,
        meta_proteina: metas.proteina_g,
    })
}

/// Un nutriente al que le falta para llegar a su meta de hoy y cómo cubrirlo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct AyudaNutriente {
    /// `proteina`, `fibra`, `potasio` o `magnesio`.
    pub nutriente: String,
    pub falta: f64,
    pub opciones: Vec<OpcionNutriente>,
}

/// Un alimento que cubre lo que falta, con la porción que haría falta.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct OpcionNutriente {
    pub alimento_id: i64,
    pub nombre: String,
    pub gramos: f64,
    pub kcal: f64,
    /// Qué parte de lo que falta cubre, de 0 a 100.
    pub parte: f64,
}

/// Los gramos que harían falta, llevados a algo que se sirve: de media porción a
/// una y media, sin pasar de 250 g y en múltiplos de 5.
fn cantidad_razonable(gramos: f64, porcion: f64) -> f64 {
    let tope = (porcion * 1.5).min(250.0);
    let g = gramos.clamp((porcion / 2.0).min(tope), tope);
    ((g / 5.0).ceil() * 5.0).max(5.0)
}

/// Lo que falta hoy de proteína, fibra, potasio y magnesio, con hasta tres
/// alimentos del catálogo en cantidades que alguien se come: entre media porción
/// y porción y media. Si con eso no se cubre, lo dice la parte que aporta.
///
/// # Errors
///
/// [`ScError::NotFound`] sin perfil.
pub fn ayudante(db: &BaseDeDatos) -> ScResult<Vec<AyudaNutriente>> {
    let dia = fechas::clave(fechas::hoy());
    let mut conn = db.conexion()?;
    let tx = db::lectura_coherente(&mut conn)?;
    crate::perfil::exigir(&tx)?;
    let t = comida::totales(&tx, &dia)?;
    let m = comida::metas_del_dia(&tx, &dia)?;
    let faltas = [
        ("proteina", m.proteina_g - t.proteina, "protein_per100g"),
        ("fibra", m.fibra_g - t.fibra, "fiber_per100g"),
        ("potasio", m.potasio_mg - t.potasio, "potassium_mg_per100g"),
        (
            "magnesio",
            m.magnesio_mg - t.magnesio,
            "magnesium_mg_per100g",
        ),
    ];
    let mut salida = Vec::new();
    for (nombre, falta, columna) in faltas {
        if falta <= 0.0 {
            continue;
        }
        let mut st = tx
            .prepare(&format!(
                "SELECT id, name, {columna}, kcal_per100g, default_serving_grams, is_favorite
                 FROM food_items
                 WHERE {columna} > 0 AND kcal_per100g > 20 AND default_serving_grams >= 20
                   AND coalesce(nova_group, 3) IN (1, 3) AND source <> 'ai_fallback'
                   AND sodium_mg_per100g < 900"
            ))
            .map_err(fallo)?;
        let mut opciones = st
            .query_map([], |f| {
                let por100: f64 = f.get(2)?;
                let kcal100: f64 = f.get(3)?;
                let porcion: f64 = f.get(4)?;
                let favorito: bool = f.get(5)?;
                let gramos = cantidad_razonable(falta / por100 * 100.0, porcion);
                let kcal = kcal100 * gramos / 100.0;
                let parte = (por100 * gramos / 100.0 / falta).min(1.0);
                // Lo que cubre, menos lo que cuesta en calorías; a igualdad, lo que gusta.
                let puntos = parte - kcal / 900.0 + if favorito { 0.1 } else { 0.0 };
                Ok((
                    puntos,
                    OpcionNutriente {
                        alimento_id: f.get(0)?,
                        nombre: f.get(1)?,
                        gramos,
                        kcal: formulas::fijo(kcal, 0),
                        parte: formulas::fijo(parte * 100.0, 0),
                    },
                ))
            })
            .map_err(fallo)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(fallo)?;
        opciones.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.nombre.cmp(&b.1.nombre)));
        // Tres cosas distintas, no tres clases de frijol.
        let mut familias = BTreeSet::new();
        let opciones = opciones
            .into_iter()
            .map(|(_, o)| o)
            .filter(|o| familias.insert(o.nombre.split_whitespace().next().map(str::to_lowercase)))
            .take(3)
            .collect();
        salida.push(AyudaNutriente {
            nutriente: nombre.to_owned(),
            falta: formulas::fijo(falta, 1),
            opciones,
        });
    }
    Ok(salida)
}

/// Un día del banco semanal de calorías.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct DiaBanco {
    pub dia: String,
    pub meta: i64,
    pub consumido: f64,
    pub pasado: bool,
}

/// El banco semanal: lo que la semana permite, lo gastado y lo que queda por día.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct BancoSemanal {
    pub dias: Vec<DiaBanco>,
    pub meta_semana: i64,
    pub consumido: f64,
    /// Lo que queda repartido entre hoy y los días que faltan.
    pub por_dia_restante: f64,
}

/// Reparte lo que queda de la semana entre los días que faltan (hoy incluido).
#[must_use]
pub fn repartir(dias: &[DiaBanco]) -> (i64, f64, f64) {
    let meta: i64 = dias.iter().map(|d| d.meta).sum();
    // Un día pasado sin nada anotado no fue un ayuno: se da por cumplido, para no
    // repartir calorías que seguramente ya se comieron.
    let gastado: f64 = dias
        .iter()
        .filter(|d| d.pasado)
        .map(|d| {
            if d.consumido > 0.0 {
                d.consumido
            } else {
                d.meta as f64
            }
        })
        .sum();
    let quedan = dias.iter().filter(|d| !d.pasado).count().max(1);
    let total: f64 = dias.iter().map(|d| d.consumido).sum();
    (
        meta,
        total,
        formulas::fijo(((meta as f64) - gastado) / quedan as f64, 0),
    )
}

/// El banco de la semana en curso (de lunes a domingo).
///
/// # Errors
///
/// [`ScError::NotFound`] sin perfil.
pub fn banco(db: &BaseDeDatos) -> ScResult<BancoSemanal> {
    use chrono::Datelike;
    let hoy = fechas::hoy();
    let lunes = fechas::mas_dias(hoy, -i64::from(hoy.weekday().num_days_from_monday()));
    let mut conn = db.conexion()?;
    let tx = db::lectura_coherente(&mut conn)?;
    crate::perfil::exigir(&tx)?;
    let mut dias = Vec::with_capacity(7);
    for n in 0..7 {
        let d = fechas::mas_dias(lunes, n);
        let clave = fechas::clave(d);
        dias.push(DiaBanco {
            meta: comida::metas_del_dia(&tx, &clave)?.kcal,
            consumido: formulas::fijo(comida::totales(&tx, &clave)?.kcal, 0),
            pasado: d < hoy,
            dia: clave,
        });
    }
    let (meta_semana, consumido, por_dia_restante) = repartir(&dias);
    Ok(BancoSemanal {
        dias,
        meta_semana,
        consumido,
        por_dia_restante,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    #[test]
    fn el_catalogo_calcula_sus_cifras_con_la_tabla_de_referencia() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let todas = recetas(&db, &FiltroRecetas::default()).unwrap();
        assert!(todas.len() >= 20);
        let avena = todas
            .iter()
            .find(|r| r.id == "avena_platano_canela")
            .unwrap();
        // 50 g de avena, 200 ml de leche, 100 g de plátano y 10 g de chía.
        assert!((300.0..=500.0).contains(&avena.kcal), "{}", avena.kcal);
        assert!(todas.iter().all(|r| r.kcal > 0.0 && r.proteina >= 0.0));
    }

    #[test]
    fn la_busqueda_encuentra_por_nombre_e_ingrediente_sin_tildes_ni_sintaxis_fts() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let por = |q: &str| {
            recetas(
                &db,
                &FiltroRecetas {
                    consulta: Some(q.into()),
                    ..FiltroRecetas::default()
                },
            )
            .unwrap()
        };
        assert!(por("salmon")
            .iter()
            .any(|r| r.id == "salmon_batata_esparragos"));
        assert!(por("lentejas").iter().any(|r| r.id == "lentejas_guisadas"));
        assert!(por("\" OR * NEAR(").is_empty() || !por("\" OR * NEAR(").is_empty());
    }

    #[test]
    fn el_modo_nevera_ordena_por_coincidencia_y_dice_que_falta() {
        let db = BaseDeDatos::en_memoria().unwrap();
        for k in ["Apple with skin", "Peanut butter"] {
            marcar(&db, k, true).unwrap();
        }
        let v = recetas(
            &db,
            &FiltroRecetas {
                por_despensa: true,
                ..FiltroRecetas::default()
            },
        )
        .unwrap();
        assert_eq!(v[0].id, "manzana_mantequilla_mani");
        assert_eq!(v[0].coincidencia, 100);
        assert!(v[0].faltan.is_empty());
        assert!(v[1].coincidencia < 100);
        assert_eq!(marcar(&db, "Piedra", true), Err(ScError::NotFound));
    }

    #[test]
    fn el_modo_cocina_escala_las_cantidades_y_conserva_los_temporizadores() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let uno = detalle(&db, "pollo_arroz_brocoli", 1).unwrap();
        let cuatro = detalle(&db, "pollo_arroz_brocoli", 4).unwrap();
        assert_eq!(
            cuatro.ingredientes[0].gramos,
            uno.ingredientes[0].gramos * 4.0
        );
        assert_eq!(cuatro.receta.raciones, uno.receta.raciones * 4);
        assert!(uno.pasos.iter().any(|p| p.minutos > 0));
        assert_eq!(
            detalle(&db, "pollo_arroz_brocoli", 9),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn una_receta_comida_se_anota_como_sus_ingredientes() {
        let db = base_con_perfil();
        comida::sembrar(&db).unwrap();
        let r = registrar(&db, "manzana_mantequilla_mani", 1.0, "snack").unwrap();
        assert_eq!(r.ids.len(), 2);
    }

    #[test]
    fn el_menu_se_acerca_a_la_meta_y_trae_un_plato_por_momento() {
        let db = base_con_perfil();
        let m = menu_del_dia(&db).unwrap();
        let momentos: BTreeSet<&str> = m.comidas.iter().map(|r| r.momento.as_str()).collect();
        assert!(
            momentos.contains("breakfast")
                && momentos.contains("lunch")
                && momentos.contains("dinner")
        );
        assert!((m.kcal - m.meta_kcal as f64).abs() < m.meta_kcal as f64 * 0.6);
    }

    #[test]
    fn lo_que_falta_se_propone_en_porciones_que_se_comen() {
        assert_eq!(cantidad_razonable(1200.0, 30.0), 45.0, "no 400 g de queso");
        assert_eq!(cantidad_razonable(3.0, 100.0), 50.0);
        assert_eq!(cantidad_razonable(132.0, 100.0), 135.0);
        assert_eq!(cantidad_razonable(900.0, 250.0), 250.0);
        let db = base_con_perfil();
        comida::sembrar(&db).unwrap();
        let v = ayudante(&db).unwrap();
        assert_eq!(v.len(), 4);
        for a in v {
            assert_eq!(a.opciones.len(), 3, "{}", a.nutriente);
            for o in a.opciones {
                assert!(o.gramos <= 250.0 && o.parte > 0.0 && o.parte <= 100.0);
            }
        }
    }

    #[test]
    fn el_banco_reparte_lo_que_queda_entre_los_dias_que_faltan() {
        let d = |meta, consumido, pasado| DiaBanco {
            dia: String::new(),
            meta,
            consumido,
            pasado,
        };
        let dias = vec![
            d(2000, 2500.0, true),
            d(2000, 1500.0, true),
            d(2000, 0.0, false),
            d(2000, 0.0, false),
        ];
        assert_eq!(repartir(&dias), (8000, 4000.0, 2000.0));
        let dias = vec![d(2000, 0.0, true), d(2000, 0.0, false)];
        assert_eq!(repartir(&dias).2, 2000.0, "sin anotar no es ayuno");
    }

    #[test]
    fn todo_ingrediente_de_receta_tiene_su_producto_de_tienda() {
        let c = catalogo().unwrap();
        for (k, _) in c.recetas.iter().flat_map(|r| &r.ingredientes) {
            assert!(EN_TIENDA.contains_key(k), "falta «{k}» en compra.json");
        }
        let arroz = en_tienda("Cooked white rice", 600.0);
        assert_eq!((arroz.gramos, arroz.unidades), (220.0, None));
        let huevos = en_tienda("Whole egg, boiled or scrambled", 210.0);
        assert_eq!((huevos.gramos, huevos.unidades), (250.0, Some(5)));
        let huevos = en_tienda("Whole egg, boiled or scrambled", 105.0);
        assert_eq!(huevos.unidades, Some(2), "5 g no son otro huevo");
    }

    #[test]
    fn la_categoria_agrupa_la_lista_de_la_compra() {
        assert_eq!(categoria("Cooked lentils"), CategoriaCompra::Legumbres);
        assert_eq!(
            categoria("Grilled chicken breast"),
            CategoriaCompra::Proteinas
        );
        assert_eq!(
            categoria("Plain Greek yogurt, unsweetened"),
            CategoriaCompra::Lacteos
        );
        assert_eq!(categoria("Tomato"), CategoriaCompra::FrutasYVerduras);
        assert_eq!(categoria("Cooked brown rice"), CategoriaCompra::Cereales);
        assert_eq!(
            categoria("Extra virgin olive oil"),
            CategoriaCompra::Despensa
        );
    }
}
