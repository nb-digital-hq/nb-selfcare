//! El analizador de texto determinista (ADR-009) del diario: de una entrada a
//! ánimo, energía y estrés. Las frases de comida las lee [`crate::frase`].
//!
//! Es el mismo vocabulario y las mismas reglas que NB SelfCare Mobile
//! (`text_assistant.dart`), en español, inglés y portugués. No hay modelo de
//! lenguaje: lo que no entiende lo deja como está, y la persona lo corrige.

use regex::Regex;
use serde::Serialize;
use ts_rs::TS;

use crate::idioma::Idioma;

struct Lexico {
    positivas: &'static [&'static str],
    negativas: &'static [&'static str],
    energia_alta: &'static [&'static str],
    energia_baja: &'static [&'static str],
    estres: &'static [&'static str],
    calma: &'static [&'static str],
}

const ES: Lexico = Lexico {
    positivas: &[
        "feliz",
        "contento",
        "tranquilo",
        "paz",
        "motivado",
        "alegría",
        "logro",
        "orgullo",
        "bien",
        "excelente",
    ],
    negativas: &[
        "triste",
        "desanimado",
        "mal",
        "enojado",
        "frustrado",
        "tristeza",
        "difícil",
        "duda",
    ],
    energia_alta: &[
        "energía",
        "fuerza",
        "vitalidad",
        "activo",
        "ágil",
        "imparable",
        "entrené",
    ],
    energia_baja: &[
        "cansado",
        "agotado",
        "fatiga",
        "pesado",
        "sueño",
        "exhausto",
        "sin fuerza",
    ],
    estres: &[
        "estrés",
        "estresado",
        "agobio",
        "presión",
        "tensión",
        "urgente",
        "ansiedad",
        "sobrecarga",
    ],
    calma: &["relajado", "descanso", "tranquilidad"],
};

const EN: Lexico = Lexico {
    positivas: &[
        "happy",
        "glad",
        "calm",
        "peace",
        "motivated",
        "joy",
        "proud",
        "good",
        "great",
        "excellent",
    ],
    negativas: &[
        "sad",
        "down",
        "bad",
        "angry",
        "frustrated",
        "sadness",
        "hard",
        "difficult",
        "doubt",
    ],
    energia_alta: &[
        "energy",
        "strong",
        "vitality",
        "active",
        "unstoppable",
        "trained",
        "workout",
    ],
    energia_baja: &[
        "tired",
        "exhausted",
        "fatigue",
        "heavy",
        "sleepy",
        "drained",
    ],
    estres: &[
        "stress",
        "stressed",
        "overwhelmed",
        "pressure",
        "tension",
        "urgent",
        "anxiety",
        "overload",
    ],
    calma: &["relaxed", "rest", "rested", "tranquil"],
};

const PT: Lexico = Lexico {
    positivas: &[
        "feliz",
        "contente",
        "tranquilo",
        "paz",
        "motivado",
        "alegria",
        "conquista",
        "orgulho",
        "bem",
        "ótimo",
        "excelente",
    ],
    negativas: &[
        "triste",
        "desanimado",
        "mal",
        "irritado",
        "frustrado",
        "tristeza",
        "difícil",
        "dúvida",
    ],
    energia_alta: &[
        "energia",
        "força",
        "vitalidade",
        "ativo",
        "ágil",
        "imparável",
        "treinei",
    ],
    energia_baja: &[
        "cansado",
        "esgotado",
        "fadiga",
        "pesado",
        "sono",
        "exausto",
        "sem força",
    ],
    estres: &[
        "estresse",
        "stress",
        "estressado",
        "sobrecarregado",
        "pressão",
        "tensão",
        "urgente",
        "ansiedade",
    ],
    calma: &["relaxado", "descanso", "tranquilidade"],
};

fn lexico(i: Idioma) -> &'static Lexico {
    match i {
        Idioma::Es => &ES,
        Idioma::En => &EN,
        Idioma::Pt => &PT,
    }
}

/// Lo que se sugiere para una entrada del diario.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Sugerencia {
    pub animo: i64,
    pub energia: i64,
    pub estres: i64,
    /// Códigos estables (`calma_interior`…); la interfaz los traduce.
    pub etiquetas: Vec<String>,
    /// `great`, `stress`, `tired`, `default` o `empty`.
    pub lectura: String,
}

/// Sugiere ánimo, energía, estrés y etiquetas para una entrada del diario.
#[must_use]
pub fn leer_diario(texto: &str, idioma: Idioma) -> Sugerencia {
    let texto = texto.trim();
    if texto.is_empty() {
        return Sugerencia {
            animo: 3,
            energia: 3,
            estres: 2,
            etiquetas: vec!["calma".into()],
            lectura: "empty".into(),
        };
    }
    let lx = lexico(idioma);
    let bajo = texto.to_lowercase();
    let contiene = |p: &&&str| {
        Regex::new(&format!(r"(^|[^\p{{L}}]){}", regex::escape(p))).is_ok_and(|r| r.is_match(&bajo))
    };
    let (mut animo, mut energia, mut estres) = (3i64, 3i64, 2i64);
    let mut etiquetas = Vec::new();
    let pos = lx.positivas.iter().filter(contiene).count() as i64;
    let neg = lx.negativas.iter().filter(contiene).count() as i64;
    if pos > neg {
        animo = (3 + pos).clamp(1, 5);
        etiquetas.push("calma_interior");
    } else if neg > pos {
        animo = (3 - neg).clamp(1, 5);
        etiquetas.push("gestion_emocional");
    }
    if lx.energia_alta.iter().any(|p| contiene(&p)) {
        energia = 5;
        etiquetas.push("alta_energia");
    } else if lx.energia_baja.iter().any(|p| contiene(&p)) {
        energia = 2;
        etiquetas.push("recuperacion_fisica");
    }
    if lx.estres.iter().any(|p| contiene(&p)) {
        estres = 4;
        etiquetas.push("sobrecarga_mental");
    } else if lx.calma.iter().any(|p| contiene(&p)) {
        estres = 1;
        etiquetas.push("descanso_reparador");
    }
    if etiquetas.is_empty() {
        etiquetas.push("reflexion_personal");
    }
    let lectura = if animo >= 4 && energia >= 4 {
        "great"
    } else if estres >= 4 {
        "stress"
    } else if energia <= 2 {
        "tired"
    } else {
        "default"
    };
    Sugerencia {
        animo,
        energia,
        estres,
        etiquetas: etiquetas.into_iter().take(3).map(str::to_owned).collect(),
        lectura: lectura.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_diario_sugiere_sin_juzgar() {
        let s = leer_diario("Hoy me sentí feliz y con mucha energía", Idioma::Es);
        assert_eq!((s.animo, s.energia, s.lectura.as_str()), (4, 5, "great"));
        let s = leer_diario("Mucho estrés en el trabajo, estoy cansado", Idioma::Es);
        assert_eq!((s.estres, s.energia), (4, 2));
        assert_eq!(leer_diario("", Idioma::Es).lectura, "empty");
    }

    #[test]
    fn una_palabra_dentro_de_otra_no_cuenta() {
        // "mal" no está en "animal": la palabra tiene que empezar ahí.
        assert_eq!(leer_diario("vi un animal", Idioma::Es).animo, 3);
    }
}
