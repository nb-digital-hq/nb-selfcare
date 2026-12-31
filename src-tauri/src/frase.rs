//! De una frase a alimentos con su cantidad («Dos huevos y un café con leche»).
//!
//! El vocabulario vive en `semilla/frases.json` y las frases de prueba en
//! `semilla/frases-casos.json`: NB SelfCare Mobile lleva copias idénticas y
//! aplica estas mismas reglas (`meal_phrase.dart`), así que una misma frase da
//! lo mismo en las dos apps. No hay modelo de lenguaje: lo que no se entiende
//! se deja como está y la persona lo corrige.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::idioma::Idioma;

/// Un alimento leído de la frase, con macros de respaldo por 100 g si no está
/// en el catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Leido {
    pub termino: String,
    pub gramos: f64,
    /// Cuántas porciones son, si la frase no dijo cuánto pesaba: entonces manda
    /// la porción del alimento del catálogo y `gramos` es solo el respaldo.
    pub raciones: Option<f64>,
    pub kcal: f64,
    pub proteina: f64,
    pub carbohidratos: f64,
    pub grasa: f64,
}

#[derive(Deserialize)]
struct Pieza {
    raices: Vec<String>,
    gramos: f64,
    nombre: Option<String>,
}

#[derive(Deserialize)]
struct Plato {
    nombres: Vec<String>,
    gramos: f64,
    v: [f64; 4],
}

#[derive(Deserialize)]
struct Categoria {
    raices: Vec<String>,
    gramos: f64,
    v: [f64; 4],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Lexico {
    miles: char,
    conectores: Vec<String>,
    con: Vec<String>,
    modificadores: Vec<String>,
    relleno: Vec<String>,
    omitir: Vec<String>,
    reemplazos: Vec<(String, String)>,
    articulos: Vec<String>,
    de: Vec<String>,
    numeros: HashMap<String, f64>,
    medio: Vec<String>,
    cuarto: Vec<String>,
    multiplos: HashMap<String, f64>,
    unidades: HashMap<String, f64>,
    medidas: HashMap<String, (f64, f64)>,
    raciones: Vec<String>,
    por_racion: Vec<String>,
    liquidos: Vec<String>,
    adornos: Vec<String>,
    compuestos: Vec<String>,
    alias: HashMap<String, String>,
    piezas: Vec<Pieza>,
    platos: Vec<Plato>,
    categorias: Vec<Categoria>,
    corte: Vec<String>,
    cabeza_al_final: bool,
    #[serde(skip)]
    portugues: bool,
    /// Las expresiones que no se parten aunque lleven «con» o «y», ya en raíces
    /// y de la más larga a la más corta.
    #[serde(skip)]
    juntas: Vec<Vec<String>>,
}

static LEXICOS: LazyLock<HashMap<String, Lexico>> = LazyLock::new(|| {
    let mut todos: HashMap<String, Lexico> =
        serde_json::from_str(include_str!("../semilla/frases.json")).unwrap_or_default();
    for (codigo, lx) in &mut todos {
        lx.portugues = codigo == "pt";
        let pt = lx.portugues;
        let raices = |v: &mut Vec<String>| v.iter_mut().for_each(|p| *p = raiz(p, pt));
        raices(&mut lx.por_racion);
        raices(&mut lx.liquidos);
        raices(&mut lx.raciones);
        lx.piezas.iter_mut().for_each(|p| raices(&mut p.raices));
        lx.categorias.iter_mut().for_each(|c| raices(&mut c.raices));
        lx.medidas = lx.medidas.drain().map(|(k, v)| (raiz(&k, pt), v)).collect();
        lx.multiplos = lx
            .multiplos
            .drain()
            .map(|(k, v)| (raiz(&k, pt), v))
            .collect();
        lx.alias = lx
            .alias
            .drain()
            .map(|(k, v)| (raices_de(&k, pt).join(" "), v))
            .collect();
        lx.juntas = lx
            .compuestos
            .iter()
            .chain(lx.platos.iter().flat_map(|p| &p.nombres))
            .map(|c| raices_de(c, pt))
            .filter(|r| r.len() > 1)
            .collect();
        lx.juntas.sort_by_key(|r| std::cmp::Reverse(r.len()));
    }
    todos
});

fn lexico(i: Idioma) -> Option<&'static Lexico> {
    LEXICOS.get(match i {
        Idioma::Es => "es",
        Idioma::En => "en",
        Idioma::Pt => "pt",
    })
}

/// En minúsculas, sin tildes y sin signos en los extremos.
fn norma(palabra: &str) -> String {
    palabra
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '&')
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            otra => otra,
        })
        .collect()
}

/// La raíz de una palabra: iguala singular y plural («nuez» y «nueces»,
/// «cherry» y «cherries», «pão» y «pães»). No es una palabra para mostrar.
fn raiz(palabra: &str, portugues: bool) -> String {
    let mut p = norma(palabra);
    if portugues && p.len() > 3 && (p.ends_with("oes") || p.ends_with("aes")) {
        p.truncate(p.len() - 3);
        p.push_str("ao");
        return p;
    }
    for final_ in ['s', 'e'] {
        if p.chars().count() > 3 && p.ends_with(final_) {
            p.pop();
        }
    }
    if p.ends_with('z') {
        p.pop();
        p.push('c');
    } else if p.ends_with('y') {
        p.pop();
        p.push('i');
    }
    p
}

fn raices_de(texto: &str, portugues: bool) -> Vec<String> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| raiz(p, portugues))
        .collect()
}

#[derive(Clone)]
struct Ficha {
    texto: String,
    norma: String,
    raiz: String,
}

fn tiene(lista: &[String], n: &str) -> bool {
    lista.iter().any(|p| p == n)
}

impl Lexico {
    fn ficha(&self, palabra: &str) -> Ficha {
        let texto = palabra
            .trim_matches(|c: char| !c.is_alphanumeric() && c != '&')
            .to_owned();
        Ficha {
            norma: norma(&texto),
            raiz: raiz(&texto, self.portugues),
            texto,
        }
    }

    /// El número que dice una ficha: «2», «1.5», «1/2», «dos», «media».
    fn numero(&self, f: &Ficha) -> Option<f64> {
        let n = f.norma.as_str();
        if tiene(&self.medio, n) {
            return Some(0.5);
        }
        if tiene(&self.cuarto, n) {
            return Some(0.25);
        }
        if let Some(v) = self.numeros.get(n) {
            return Some(*v);
        }
        if !n.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        if let Some((a, b)) = n.split_once('/') {
            let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
            return (b > 0.0).then_some(a / b);
        }
        // «1e10» no es una cantidad de comida.
        n.chars()
            .all(|c| c.is_ascii_digit() || c == '.')
            .then(|| n.parse().ok())
            .flatten()
    }

    /// Cantidad y unidad pegadas: «200g», «2x», «x2».
    fn pegado(&self, f: &Ficha) -> Option<(f64, Option<f64>)> {
        let n = f.norma.as_str();
        if let Some(r) = n.strip_prefix('x') {
            return r.parse().ok().map(|v| (v, None));
        }
        let corte = n.find(|c: char| !c.is_ascii_digit() && c != '.')?;
        let v: f64 = n[..corte].parse().ok()?;
        match &n[corte..] {
            "x" => Some((v, None)),
            u => self.unidades.get(u).map(|g| (v, Some(*g))),
        }
    }

    fn es_medida(&self, f: &Ficha) -> bool {
        self.unidades.contains_key(&f.norma)
            || self.medidas.contains_key(&f.raiz)
            || self.multiplos.contains_key(&f.raiz)
    }
}

/// Números en cifras uniformes y separadores sueltos: «1,5 kg, pan» queda en
/// «1.5 kg , pan».
fn preparar(texto: &str, miles: char) -> String {
    let c: Vec<char> = texto.chars().collect();
    let digito = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let mut s = String::with_capacity(texto.len() + 16);
    for (i, &x) in c.iter().enumerate() {
        match x {
            '.' | ',' if i > 0 && digito(i - 1) && digito(i + 1) => {
                let tres = digito(i + 2) && digito(i + 3) && !digito(i + 4);
                if !(x == miles && tres) {
                    s.push('.');
                }
            }
            ',' | ';' | '\n' | '.' | '+' => s.push_str(" , "),
            '½' => s.push_str(" 1/2 "),
            '¼' => s.push_str(" 1/4 "),
            '¾' => s.push_str(" 3/4 "),
            '&' => s.push_str(" & "),
            '(' | ')' => s.push(' '),
            otro => s.push(otro),
        }
    }
    s
}

fn empieza_con(fichas: &[Ficha], raices: &[String]) -> bool {
    fichas.len() >= raices.len() && raices.iter().zip(fichas).all(|(r, f)| *r == f.raiz)
}

/// Parte la frase en un trozo por alimento.
fn partir(texto: &str, lx: &Lexico) -> Vec<Vec<Ficha>> {
    let mut fichas: Vec<Ficha> = preparar(texto, lx.miles)
        .split_whitespace()
        .map(|p| {
            if p == "," {
                Ficha {
                    texto: ",".into(),
                    norma: ",".into(),
                    raiz: ",".into(),
                }
            } else {
                lx.ficha(p)
            }
        })
        .filter(|f| !f.norma.is_empty())
        .collect();
    let cambios = lx
        .omitir
        .iter()
        .map(|o| (o.as_str(), ""))
        .chain(lx.reemplazos.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    for (de, a) in cambios {
        let raices = raices_de(de, lx.portugues);
        while let Some(i) = (0..fichas.len()).find(|&i| empieza_con(&fichas[i..], &raices)) {
            let nueva = (!a.is_empty()).then(|| lx.ficha(a));
            fichas.splice(i..i + raices.len(), nueva);
        }
    }

    let mut trozos = vec![Vec::new()];
    let mut i = 0;
    while i < fichas.len() {
        let f = &fichas[i];
        if let Some(junta) = lx.juntas.iter().find(|j| empieza_con(&fichas[i..], j)) {
            if let Some(t) = trozos.last_mut() {
                t.extend_from_slice(&fichas[i..i + junta.len()]);
            }
            i += junta.len();
            continue;
        }
        let sigue = fichas.get(i + 1);
        let corta = if f.norma == "," {
            true
        } else if tiene(&lx.conectores, &f.norma) {
            // «dos y media», «un kilo y medio de papa», «una arepa y media».
            let mitad = sigue.is_some_and(|s| tiene(&lx.medio, &s.norma))
                && (i > 0 && (lx.numero(&fichas[i - 1]).is_some() || lx.es_medida(&fichas[i - 1]))
                    || fichas.get(i + 2).is_none_or(|s| {
                        s.norma == ","
                            || tiene(&lx.conectores, &s.norma)
                            || tiene(&lx.con, &s.norma)
                            || tiene(&lx.de, &s.norma)
                    }));
            if mitad {
                if let Some(t) = trozos.last_mut() {
                    t.push(lx.ficha("&"));
                }
                i += 1;
                continue;
            }
            true
        } else {
            tiene(&lx.con, &f.norma) && !sigue.is_some_and(|s| tiene(&lx.modificadores, &s.norma))
        };
        if corta {
            trozos.push(Vec::new());
        } else if let Some(t) = trozos.last_mut() {
            t.push(f.clone());
        }
        i += 1;
    }
    trozos
}

/// Lee un trozo: cantidad, medida y nombre.
fn leer_trozo(mut fichas: Vec<Ficha>, lx: &Lexico) -> Option<Leido> {
    // «y media» que vino con el trozo.
    let mut suma = 0.0;
    if let Some(i) = fichas.iter().position(|f| f.norma == "&") {
        if fichas
            .get(i + 1)
            .is_some_and(|f| tiene(&lx.medio, &f.norma))
        {
            fichas.drain(i..i + 2);
            suma = 0.5;
        }
    }
    let sobra = |f: &Ficha| tiene(&lx.relleno, &f.norma);
    let enlace = |f: &Ficha| tiene(&lx.articulos, &f.norma) || tiene(&lx.de, &f.norma);

    let mut i = 0;
    let mut cantidad: Option<f64> = None;
    let mut peso: Option<f64> = None;
    let mut medida: Option<(f64, f64)> = None;
    while let Some(f) = fichas.get(i) {
        if peso.is_some() || medida.is_some() {
            if !enlace(f) {
                break;
            }
        } else if let Some(n) = lx.numero(f) {
            // «1 1/2» suma; «half a cup» conserva la mitad; «200 un…» no pasa.
            cantidad = Some(match cantidad {
                Some(c) if f.norma.contains('/') => c + n,
                Some(c) => c * n,
                None => n,
            });
        } else if let Some((n, unidad)) = lx.pegado(f).filter(|_| cantidad.is_none()) {
            cantidad = Some(n);
            peso = unidad;
        } else if let Some(m) = lx.multiplos.get(&f.raiz) {
            cantidad = Some(cantidad.unwrap_or(1.0) * m);
        } else if let Some(g) = lx.unidades.get(&f.norma).filter(|_| cantidad.is_some()) {
            peso = Some(*g);
        } else if let Some(m) = lx.medidas.get(&f.raiz) {
            medida = Some(*m);
        } else if tiene(&lx.raciones, &f.raiz) || f.norma == "x" {
            cantidad = cantidad.or(Some(1.0));
        } else if sobra(f) && !enlace(f) {
            // «a las 8 comí pollo»: ese 8 no era una cantidad.
            cantidad = None;
        } else if !enlace(f) && !sobra(f) {
            break;
        }
        i += 1;
    }
    let mut nombre = fichas.split_off(i.min(fichas.len()));

    // La cantidad detrás: «arroz 150 g», «huevos x2».
    if cantidad.is_none() && peso.is_none() && medida.is_none() && nombre.len() > 1 {
        let n = nombre.len();
        if let Some((v, u)) = lx.pegado(&nombre[n - 1]) {
            (cantidad, peso) = (Some(v), u);
            nombre.truncate(n - 1);
        } else if let Some(v) = lx.numero(&nombre[n - 1]) {
            cantidad = Some(v);
            nombre.truncate(n - 1);
        } else if n > 2 {
            if let (Some(v), Some(g)) = (
                lx.numero(&nombre[n - 2]),
                lx.unidades.get(&nombre[n - 1].norma),
            ) {
                (cantidad, peso) = (Some(v), Some(*g));
                nombre.truncate(n - 2);
            }
        }
    }
    nombre.retain(|f| !tiene(&lx.adornos, &f.norma));
    while nombre.last().is_some_and(|f| enlace(f) || sobra(f)) {
        nombre.pop();
    }
    let cabeza = nombre.first()?;

    let clave = nombre
        .iter()
        .map(|f| f.raiz.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let plato = lx.platos.iter().find(|p| {
        p.nombres
            .iter()
            .any(|n| raices_de(n, lx.portugues).join(" ") == clave)
    });
    let pieza = lx.piezas.iter().find(|p| tiene(&p.raices, &cabeza.raiz));
    let categoria = lx
        .categorias
        .iter()
        .find(|c| nombre.iter().any(|f| tiene(&c.raices, &f.raiz)));

    let racion = match (plato, pieza, categoria) {
        (Some(p), _, _) => p.gramos,
        // Sin decir cuántas, «almendras» es un puñado y no una sola.
        (_, Some(p), _) if p.gramos >= 30.0 => p.gramos,
        (_, _, Some(c)) => c.gramos,
        _ => 100.0,
    };
    let cuantas = cantidad.map_or(1.0 + suma, |c| c + suma);
    let (gramos, raciones) = if let Some(g) = peso {
        (cuantas * g, None)
    } else if let Some((liquido, solido)) = medida.filter(|_| !tiene(&lx.por_racion, &cabeza.raiz))
    {
        let g = if tiene(&lx.liquidos, &cabeza.raiz) {
            liquido
        } else {
            solido
        };
        (cuantas * g, None)
    } else if let (Some(p), None, true) = (pieza, plato, cantidad.is_some() || suma > 0.0) {
        (cuantas * p.gramos, None)
    } else {
        (cuantas * racion, Some(cuantas))
    };
    // «0 g de arroz» no es una comida; lo enorme es un error de dictado.
    if !gramos.is_finite() || gramos <= 0.0 {
        return None;
    }

    let termino = plato
        .and_then(|p| p.nombres.first().cloned())
        .or_else(|| lx.alias.get(&clave).cloned())
        .or_else(|| pieza.filter(|_| nombre.len() == 1)?.nombre.clone())
        .unwrap_or_else(|| {
            nombre
                .iter()
                .map(|f| {
                    f.texto
                        .chars()
                        .filter(|c| c.is_alphanumeric() || *c == '-')
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join(" ")
        });
    let [kcal, proteina, carbohidratos, grasa] = plato
        .map(|p| p.v)
        .or_else(|| categoria.map(|c| c.v))
        .unwrap_or(GENERICO);
    Some(Leido {
        termino,
        gramos: gramos.clamp(1.0, 5000.0),
        raciones,
        kcal,
        proteina,
        carbohidratos,
        grasa,
    })
}

/// Lo que se supone de un alimento del que no se sabe nada, por 100 g.
pub const GENERICO: [f64; 4] = [130.0, 4.0, 20.0, 3.0];

/// Lee los alimentos de una frase («200 g de pollo y una manzana»).
#[must_use]
pub fn leer(texto: &str, idioma: Idioma) -> Vec<Leido> {
    let Some(lx) = lexico(idioma) else {
        return Vec::new();
    };
    partir(texto, lx)
        .into_iter()
        .filter_map(|t| leer_trozo(t, lx))
        .collect()
}

/// Un alimento del catálogo, con lo justo para elegirlo.
pub struct Candidato {
    pub id: i64,
    pub nombre: String,
    pub favorito: bool,
    /// Es una estimación anterior de una frase, no un alimento con sus datos.
    pub estimado: bool,
}

/// El alimento del catálogo que mejor corresponde a un término, si hay alguno.
///
/// Tiene que llevar todas sus palabras. Entre varios gana el que se llama igual,
/// luego el que *es* eso («Leche entera» y no «Café con leche» para «leche») y
/// luego el favorito.
#[must_use]
pub fn elegir(termino: &str, candidatos: &[Candidato], idioma: Idioma) -> Option<i64> {
    let lx = lexico(idioma)?;
    let buscar = |texto: &str| -> Option<i64> {
        let (pedido, cabeza) = palabras(texto, lx);
        let cabeza = cabeza?;
        let mut mejor: Option<(f64, i64)> = None;
        for c in candidatos {
            let (nombre, suya) = palabras(&c.nombre, lx);
            if !pedido.iter().all(|p| nombre.contains(p)) {
                continue;
            }
            let mut puntos = -0.1 * nombre.len() as f64;
            if nombre.len() == pedido.len() {
                puntos += 4.0;
            }
            if suya.as_ref() == Some(&cabeza) {
                puntos += 3.0;
            }
            if c.favorito {
                puntos += 2.0;
            }
            if c.estimado {
                puntos -= 1.0;
            }
            if mejor.is_none_or(|(p, id)| puntos > p || (puntos == p && c.id < id)) {
                mejor = Some((puntos, c.id));
            }
        }
        mejor.map(|(_, id)| id)
    };
    // «papa con sal» no está; «papa», sí.
    buscar(termino).or_else(|| {
        let v: Vec<&str> = termino.split_whitespace().collect();
        let i = v.iter().position(|p| tiene(&lx.corte, &norma(p)))?;
        (i > 0).then(|| buscar(&v[..i].join(" "))).flatten()
    })
}

/// Las raíces de un nombre, sin enlaces, y cuál de ellas dice qué es.
fn palabras(nombre: &str, lx: &Lexico) -> (Vec<String>, Option<String>) {
    let mut v = Vec::new();
    let mut principal = Vec::new();
    let mut cortado = false;
    for trozo in nombre.split_whitespace() {
        if trozo.starts_with(['(', '/']) || tiene(&lx.corte, &norma(trozo)) {
            cortado = !v.is_empty();
        }
        for p in trozo.split(|c: char| !c.is_alphanumeric()) {
            let n = norma(p);
            if n.is_empty() || tiene(&lx.de, &n) || tiene(&lx.articulos, &n) || tiene(&lx.corte, &n)
            {
                continue;
            }
            let r = raiz(p, lx.portugues);
            if !cortado {
                principal.push(r.clone());
            }
            v.push(r);
        }
        if trozo.ends_with(',') {
            cortado = true;
        }
    }
    let cabeza = if lx.cabeza_al_final {
        principal.pop()
    } else {
        principal.into_iter().next()
    };
    (v, cabeza)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Caso {
        idioma: String,
        frase: String,
        esperado: Vec<(String, f64, Option<f64>)>,
    }

    #[test]
    fn lee_las_mismas_frases_que_el_celular() {
        let casos: Vec<Caso> =
            serde_json::from_str(include_str!("../semilla/frases-casos.json")).unwrap();
        assert!(casos.len() >= 30);
        for c in casos {
            let idioma = match c.idioma.as_str() {
                "en" => Idioma::En,
                "pt" => Idioma::Pt,
                _ => Idioma::Es,
            };
            let v: Vec<_> = leer(&c.frase, idioma)
                .into_iter()
                .map(|l| (l.termino, l.gramos.round(), l.raciones))
                .collect();
            assert_eq!(v, c.esperado, "{}", c.frase);
        }
    }

    #[test]
    fn cero_gramos_no_es_una_comida_y_lo_enorme_se_acota() {
        assert!(leer("0 g de arroz", Idioma::Es).is_empty());
        assert_eq!(leer("90000 g de arroz", Idioma::Es)[0].gramos, 5000.0);
        assert!(leer("   ", Idioma::Es).is_empty());
        assert!(leer("y y con con ,,, 200 g de", Idioma::Es).is_empty());
    }

    #[test]
    fn lo_desconocido_se_estima_por_su_familia() {
        let v = leer("fresas silvestres y res sudada", Idioma::Es);
        assert_eq!(v[0].kcal, GENERICO[0], "«fresas» no lleva «res» dentro");
        assert_eq!(v[1].kcal, 210.0);
    }

    #[test]
    fn elige_lo_que_es_y_no_lo_que_lo_lleva() {
        let c = |id, nombre: &str, favorito| Candidato {
            id,
            nombre: nombre.into(),
            favorito,
            estimado: false,
        };
        let es = [
            c(1, "Café con leche", true),
            c(2, "Leche entera", false),
            c(3, "Clara de huevo", false),
            c(4, "Huevo entero cocido o revuelto", true),
            c(5, "Papaya", false),
            c(6, "Papa cocida con piel", false),
        ];
        assert_eq!(elegir("leche", &es, Idioma::Es), Some(2));
        assert_eq!(elegir("cafés con leche", &es, Idioma::Es), Some(1));
        assert_eq!(elegir("huevo cocido", &es, Idioma::Es), Some(4));
        assert_eq!(elegir("papas", &es, Idioma::Es), Some(6));
        assert_eq!(elegir("papa con sal", &es, Idioma::Es), Some(6));
        assert_eq!(elegir("quinotto", &es, Idioma::Es), None);
        let en = [
            c(1, "Milk chocolate", false),
            c(2, "Whole milk", false),
            c(3, "Coffee with milk", true),
        ];
        assert_eq!(elegir("milk", &en, Idioma::En), Some(2));
    }
}
