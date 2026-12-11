//! Documentos PDF sencillos, en Rust puro.
//!
//! Se usan las fuentes estándar del formato (Helvetica), que todo lector trae:
//! así el archivo no incrusta fuentes ni depende de las del sistema, y pesa pocos
//! kilobytes. El texto se codifica en WinAnsi, que cubre el español y el
//! portugués; un carácter fuera de ese juego se sustituye por `?` en lugar de
//! romper el documento. Se descartó un motor de maquetación completo: para una
//! hoja de consulta o un resumen bastan títulos, párrafos y filas.

use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};

const ANCHO: f32 = 595.0;
const ALTO: f32 = 842.0;
const MARGEN: f32 = 48.0;

#[derive(Debug, Clone, PartialEq)]
enum Bloque {
    Titulo(String),
    Subtitulo(String),
    Seccion(String),
    Texto(String),
    Fila(String, String),
    Aviso(String),
}

/// Un documento que se escribe de arriba abajo; las páginas salen solas.
#[derive(Debug, Default, Clone)]
pub struct Documento {
    bloques: Vec<Bloque>,
}

impl Documento {
    #[must_use]
    pub fn nuevo() -> Self {
        Self::default()
    }
    pub fn titulo(&mut self, t: &str) -> &mut Self {
        self.bloques.push(Bloque::Titulo(t.to_owned()));
        self
    }
    pub fn subtitulo(&mut self, t: &str) -> &mut Self {
        self.bloques.push(Bloque::Subtitulo(t.to_owned()));
        self
    }
    pub fn seccion(&mut self, t: &str) -> &mut Self {
        self.bloques.push(Bloque::Seccion(t.to_owned()));
        self
    }
    pub fn texto(&mut self, t: &str) -> &mut Self {
        self.bloques.push(Bloque::Texto(t.to_owned()));
        self
    }
    pub fn fila(&mut self, etiqueta: &str, valor: &str) -> &mut Self {
        self.bloques
            .push(Bloque::Fila(etiqueta.to_owned(), valor.to_owned()));
        self
    }
    /// Texto en un recuadro tenue, para el aviso de que no es un diagnóstico.
    pub fn aviso(&mut self, t: &str) -> &mut Self {
        self.bloques.push(Bloque::Aviso(t.to_owned()));
        self
    }

    /// Los bytes del PDF.
    #[must_use]
    pub fn escribir(&self) -> Vec<u8> {
        let paginas = self.maquetar();
        let mut pdf = Pdf::new();
        let catalogo = Ref::new(1);
        let arbol = Ref::new(2);
        let normal = Ref::new(3);
        let negrita = Ref::new(4);
        let mut siguiente = 5;
        let mut ids = Vec::new();
        for _ in &paginas {
            ids.push((Ref::new(siguiente), Ref::new(siguiente + 1)));
            siguiente += 2;
        }
        pdf.catalog(catalogo).pages(arbol);
        pdf.pages(arbol)
            .kids(ids.iter().map(|(p, _)| *p))
            .count(i32::try_from(ids.len()).unwrap_or(i32::MAX));
        pdf.type1_font(normal)
            .base_font(Name(b"Helvetica"))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
        pdf.type1_font(negrita)
            .base_font(Name(b"Helvetica-Bold"))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
        for ((pagina, contenido), lineas) in ids.iter().zip(&paginas) {
            let mut p = pdf.page(*pagina);
            p.parent(arbol)
                .media_box(Rect::new(0.0, 0.0, ANCHO, ALTO))
                .contents(*contenido);
            p.resources()
                .fonts()
                .pair(Name(b"F1"), normal)
                .pair(Name(b"F2"), negrita);
            p.finish();
            let mut c = Content::new();
            for l in lineas {
                l.pintar(&mut c);
            }
            pdf.stream(*contenido, &c.finish());
        }
        pdf.finish()
    }

    fn maquetar(&self) -> Vec<Vec<Linea>> {
        let mut paginas: Vec<Vec<Linea>> = vec![Vec::new()];
        let mut y = ALTO - MARGEN;
        let util = ANCHO - 2.0 * MARGEN;
        let poner = |paginas: &mut Vec<Vec<Linea>>, y: &mut f32, alto: f32, l: Linea| {
            if *y - alto < MARGEN {
                paginas.push(Vec::new());
                *y = ALTO - MARGEN;
            }
            *y -= alto;
            let mut l = l;
            l.y = *y;
            if let Some(p) = paginas.last_mut() {
                p.push(l);
            }
        };
        for b in &self.bloques {
            match b {
                Bloque::Titulo(t) => {
                    for t in partir(t, util, 20.0) {
                        poner(&mut paginas, &mut y, 26.0, Linea::texto(t, 20.0, true, 0.0));
                    }
                }
                Bloque::Subtitulo(t) => {
                    for t in partir(t, util, 10.0) {
                        poner(&mut paginas, &mut y, 14.0, Linea::gris(t, 10.0));
                    }
                    y -= 6.0;
                }
                Bloque::Seccion(t) => {
                    y -= 8.0;
                    poner(
                        &mut paginas,
                        &mut y,
                        18.0,
                        Linea::texto(t.clone(), 13.0, true, 0.0),
                    );
                    let mut raya = Linea::raya();
                    raya.y = y - 4.0;
                    if let Some(p) = paginas.last_mut() {
                        p.push(raya);
                    }
                    y -= 6.0;
                }
                Bloque::Texto(t) => {
                    for t in partir(t, util, 10.5) {
                        poner(
                            &mut paginas,
                            &mut y,
                            15.0,
                            Linea::texto(t, 10.5, false, 0.0),
                        );
                    }
                }
                Bloque::Fila(e, v) => {
                    let valores = partir(v, util * 0.55, 10.5);
                    for (i, v) in valores.into_iter().enumerate() {
                        let etiqueta = if i == 0 { e.clone() } else { String::new() };
                        poner(&mut paginas, &mut y, 15.0, Linea::fila(etiqueta, v));
                    }
                }
                Bloque::Aviso(t) => {
                    y -= 6.0;
                    for t in partir(t, util - 16.0, 9.0) {
                        poner(&mut paginas, &mut y, 13.0, Linea::gris(t, 9.0));
                    }
                }
            }
        }
        paginas
    }
}

#[derive(Debug, Clone)]
struct Linea {
    texto: String,
    valor: Option<String>,
    tam: f32,
    negrita: bool,
    gris: bool,
    raya: bool,
    sangria: f32,
    y: f32,
}

impl Linea {
    fn texto(texto: String, tam: f32, negrita: bool, sangria: f32) -> Self {
        Self {
            texto,
            valor: None,
            tam,
            negrita,
            gris: false,
            raya: false,
            sangria,
            y: 0.0,
        }
    }
    fn gris(texto: String, tam: f32) -> Self {
        Self {
            gris: true,
            ..Self::texto(texto, tam, false, 0.0)
        }
    }
    fn fila(etiqueta: String, valor: String) -> Self {
        Self {
            valor: Some(valor),
            ..Self::texto(etiqueta, 10.5, false, 0.0)
        }
    }
    fn raya() -> Self {
        Self {
            raya: true,
            ..Self::texto(String::new(), 0.0, false, 0.0)
        }
    }
    fn pintar(&self, c: &mut Content) {
        if self.raya {
            c.set_stroke_rgb(0.75, 0.75, 0.75)
                .set_line_width(0.6)
                .move_to(MARGEN, self.y)
                .line_to(ANCHO - MARGEN, self.y)
                .stroke();
            return;
        }
        let gris = if self.gris { 0.38 } else { 0.1 };
        c.set_fill_rgb(gris, gris, gris);
        let fuente = if self.negrita { b"F2" as &[u8] } else { b"F1" };
        c.begin_text()
            .set_font(Name(fuente), self.tam)
            .next_line(MARGEN + self.sangria, self.y)
            .show(Str(&winansi(&self.texto)))
            .end_text();
        if let Some(v) = &self.valor {
            c.begin_text()
                .set_font(Name(b"F2"), self.tam)
                .next_line(MARGEN + (ANCHO - 2.0 * MARGEN) * 0.45, self.y)
                .show(Str(&winansi(v)))
                .end_text();
        }
    }
}

/// Parte un texto en líneas que caben en `ancho` puntos con Helvetica a `tam`.
/// El ancho medio de un carácter se toma de 0,52 em: Helvetica no es
/// monoespaciada, pero para texto corriente el error es pequeño y se deja margen.
fn partir(texto: &str, ancho: f32, tam: f32) -> Vec<String> {
    let caben = ((ancho / (tam * 0.52)).floor() as usize).max(8);
    let mut lineas = Vec::new();
    for parrafo in texto.split('\n') {
        let mut actual = String::new();
        for palabra in parrafo.split_whitespace() {
            let largo = actual.chars().count() + palabra.chars().count() + 1;
            if !actual.is_empty() && largo > caben {
                lineas.push(std::mem::take(&mut actual));
            }
            if !actual.is_empty() {
                actual.push(' ');
            }
            actual.push_str(palabra);
        }
        lineas.push(actual);
    }
    lineas
}

/// UTF-8 a WinAnsi (CP-1252). Latin-1 coincide byte a byte; los 27 signos
/// propios de CP-1252 van a su byte; los espacios y guiones tipográficos que no
/// existen en CP-1252, a su equivalente simple, y unas pocas flechas y signos de
/// comparación a su forma en ASCII. Lo demás sale como `?`.
fn winansi(texto: &str) -> Vec<u8> {
    let mut fuera = Vec::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '\u{20}'..='\u{7e}' | '\u{a0}'..='\u{ff}' => {
                fuera.push(u8::try_from(u32::from(c)).unwrap_or(b'?'));
            }
            '\t' | '\u{2002}'..='\u{200a}' | '\u{202f}' | '\u{205f}' => fuera.push(b' '),
            '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2212}' => fuera.push(b'-'),
            '\u{2192}' => fuera.extend_from_slice(b"->"),
            '\u{2190}' => fuera.extend_from_slice(b"<-"),
            '\u{2265}' => fuera.extend_from_slice(b">="),
            '\u{2264}' => fuera.extend_from_slice(b"<="),
            '\u{2248}' => fuera.push(b'~'),
            otro => fuera.push(cp1252_propio(otro).unwrap_or(b'?')),
        }
    }
    fuera
}

/// Los signos de 0x80–0x9F de CP-1252.
fn cp1252_propio(c: char) -> Option<u8> {
    Some(match c {
        '\u{20ac}' => 0x80,
        '\u{201a}' => 0x82,
        '\u{0192}' => 0x83,
        '\u{201e}' => 0x84,
        '\u{2026}' => 0x85,
        '\u{2020}' => 0x86,
        '\u{2021}' => 0x87,
        '\u{02c6}' => 0x88,
        '\u{2030}' => 0x89,
        '\u{0160}' => 0x8a,
        '\u{2039}' => 0x8b,
        '\u{0152}' => 0x8c,
        '\u{017d}' => 0x8e,
        '\u{2018}' => 0x91,
        '\u{2019}' => 0x92,
        '\u{201c}' => 0x93,
        '\u{201d}' => 0x94,
        '\u{2022}' => 0x95,
        '\u{2013}' => 0x96,
        '\u{2014}' => 0x97,
        '\u{02dc}' => 0x98,
        '\u{2122}' => 0x99,
        '\u{0161}' => 0x9a,
        '\u{203a}' => 0x9b,
        '\u{0153}' => 0x9c,
        '\u{017e}' => 0x9e,
        '\u{0178}' => 0x9f,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winansi_cubre_cp1252_y_simplifica_lo_tipografico() {
        assert_eq!(
            winansi("Peso ≥ 70 kg → ok"),
            b"Peso >= 70 kg -> ok".to_vec()
        );
        assert_eq!(winansi("œ™‰"), vec![0x9c, 0x99, 0x89]);
        assert_eq!(winansi("a\u{202f}b\u{2011}c"), b"a b-c".to_vec());
        assert_eq!(winansi("ação"), vec![b'a', 0xe7, 0xe3, b'o']);
        assert_eq!(winansi("漢"), b"?".to_vec());
    }

    #[test]
    fn un_documento_largo_sale_en_varias_paginas_y_es_un_pdf() {
        let mut d = Documento::nuevo();
        d.titulo("Resumen para la consulta")
            .subtitulo("Generado en el equipo");
        for i in 0..120 {
            d.fila(&format!("Medida {i}"), "120/80 mmHg");
        }
        d.aviso("No es un diagnóstico.");
        let bytes = d.escribir();
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(d.maquetar().len() >= 3);
    }

    #[test]
    fn el_texto_en_espanol_y_portugues_cabe_en_winansi() {
        assert_eq!(
            winansi("Ñandú ação"),
            vec![0xd1, b'a', b'n', b'd', 0xfa, b' ', b'a', 0xe7, 0xe3, b'o']
        );
        assert_eq!(winansi("漢"), vec![b'?']);
        assert!(partir(&"palabra ".repeat(60), 300.0, 10.0).len() > 3);
    }
}
