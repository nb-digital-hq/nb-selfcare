//! Preferencias de la aplicación: apariencia, idioma, avisos y red.
//!
//! Viven en la tabla `preferencias` como JSON. La interfaz solo puede escribir
//! las claves de [`validar`], cada una con su tipo: una clave nueva se añade aquí
//! con su validación, no se acepta a ciegas lo que llegue del webview. La
//! política de red tiene su propio camino ([`cambiar_politica`]) porque además
//! de guardarse se aplica a la puerta en el acto.

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::net::{PoliticaDeRed, Red};

/// Las tipografías que viajan con la aplicación (`src/fuentes.css`).
pub const TIPOGRAFIAS: [&str; 5] = [
    "Inter",
    "Fira Sans",
    "IBM Plex Sans",
    "Atkinson Hyperlegible",
    "Source Sans 3",
];

/// El tema de fábrica: el oscuro oficial de NB SelfCare en el catálogo de la suite.
pub const TEMA_DE_FABRICA: &str = "selfcare_pulso_nocturno";

/// La tipografía de fábrica, la misma que en el resto de la suite de escritorio.
pub const TIPOGRAFIA_DE_FABRICA: &str = "Inter";

/// Las escalas que ofrece el control segmentado de Ajustes, en porcentaje.
pub const ESCALAS: [f64; 6] = [75.0, 90.0, 100.0, 110.0, 125.0, 150.0];

/// Los lenguajes de diseño de la suite; el primero es el de fábrica.
pub const LENGUAJES: [&str; 3] = ["material", "cupertino", "fluent"];

/// Los prefijos del catálogo de cien temas: un id con uno de ellos ya es actual.
const PREFIJOS_DE_TEMA: [&str; 8] = [
    "selfcare_",
    "hub_",
    "books_",
    "sound_",
    "capital_",
    "vault_",
    "memory_",
    "personal_",
];

/// Los identificadores del catálogo anterior de veinticuatro temas, compartido
/// con el teléfono, y su equivalente en el catálogo de la suite. Una preferencia
/// guardada o restaurada con uno de ellos abre con su equivalente, sin error.
const TEMAS_ANTERIORES: [(&str, &str); 25] = [
    ("samsung_dark", "selfcare_pulso_nocturno"),
    ("samsung_light", "selfcare_lino_carmesi"),
    ("material_you", "selfcare_pulso_nocturno"),
    ("salvia_lino", "selfcare_salvia_lino"),
    ("arcilla_nocturna", "hub_arcilla_nocturna"),
    ("negro_oled", "personal_oled_hielo"),
    ("nxtpaper_color_paper", "vault_papel_color"),
    ("nxtpaper_eink_light", "personal_eink_alto_claro"),
    ("nxtpaper_eink_dark", "personal_eink_alto_oscuro"),
    ("nxtpaper_sepia", "books_papel_sepia"),
    ("zafiro_profundo", "vault_zafiro_profundo"),
    ("amatista_zen", "selfcare_amatista_zen"),
    ("atardecer_dorado", "personal_synthwave_atardecer"),
    ("cyberpunk_neon", "personal_cyberpunk_neon"),
    ("bosque_boreal", "selfcare_bosque_boreal"),
    ("rubi_carmesi", "personal_oled_rubi"),
    ("cerezo_sakura", "memory_sakura_nocturno"),
    ("bronce_antiguo", "capital_bronce_antiguo"),
    ("hielo_artico", "sound_glacial_azul"),
    ("lavanda_calma", "selfcare_lavanda_calma"),
    ("menta_cristalina", "selfcare_menta_cristalina"),
    ("duna_sahara", "hub_piedra_arena"),
    ("nebulosa_cosmica", "sound_crepusculo_violeta"),
    ("titanio_minimal", "hub_titanio_industrial"),
    ("coral_abisal", "selfcare_coral_abisal"),
];

/// El id actual de un tema guardado: el mismo si ya es del catálogo, su
/// equivalente si es del anterior y el de fábrica si no se reconoce.
#[must_use]
pub fn migrar_tema(id: &str) -> String {
    if PREFIJOS_DE_TEMA.iter().any(|p| id.starts_with(p)) {
        return id.to_owned();
    }
    TEMAS_ANTERIORES
        .iter()
        .find(|(antes, _)| *antes == id)
        .map_or(TEMA_DE_FABRICA, |(_, ahora)| ahora)
        .to_owned()
}

/// Lo que la interfaz necesita para pintarse como la dejó la persona.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Apariencia {
    /// El id de un tema.
    pub tema: String,
    pub tipografia: String,
    /// En porcentaje.
    pub escala: f64,
    /// `es`, `en` o `pt`; `None` la primera vez, cuando aún no se eligió ninguno.
    pub idioma: Option<String>,
    /// `material`, `cupertino` o `fluent`: la geometría, independiente del tema.
    pub lenguaje: String,
}

/// Cómo avisan las pausas activas y el descanso visual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct AjustesAvisos {
    /// Pausa activa cada tantos minutos de jornada; 0 la apaga.
    pub pausa_cada_min: u32,
    /// Descanso visual 20-20-20 cada tantos minutos; 0 lo apaga.
    pub vista_cada_min: u32,
    /// Inicio y fin de la jornada, en minutos desde medianoche.
    pub jornada_desde: u32,
    pub jornada_hasta: u32,
    /// Días de la jornada como en el teléfono: lunes es el bit 0 (`31` es de lunes
    /// a viernes).
    pub jornada_dias: u8,
    /// Avisos de las tomas de medicamentos y suplementos.
    pub tomas: bool,
    /// Avisos de agua cada tantos minutos dentro de la jornada; 0 los apaga.
    pub agua_cada_min: u32,
    /// Cerrar la ventana deja la aplicación en la bandeja para que los avisos
    /// sigan llegando.
    pub seguir_en_bandeja: bool,
}

impl Default for AjustesAvisos {
    fn default() -> Self {
        Self {
            pausa_cada_min: 60,
            vista_cada_min: 20,
            jornada_desde: 9 * 60,
            jornada_hasta: 18 * 60,
            jornada_dias: 31,
            tomas: true,
            agua_cada_min: 0,
            seguir_en_bandeja: true,
        }
    }
}

impl AjustesAvisos {
    fn valido(&self) -> bool {
        let cada = |v: u32| v == 0 || (10..=240).contains(&v);
        cada(self.pausa_cada_min)
            && (self.vista_cada_min == 0 || (15..=120).contains(&self.vista_cada_min))
            && cada(self.agua_cada_min)
            && self.jornada_desde < self.jornada_hasta
            && self.jornada_hasta <= 24 * 60
            && self.jornada_dias & 0x80 == 0
    }
}

pub(crate) fn leer(conn: &Connection, clave: &str) -> ScResult<Option<Value>> {
    let v: Option<String> = conn
        .query_row(
            "SELECT valor FROM preferencias WHERE clave = ?1",
            [clave],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    Ok(v.and_then(|v| serde_json::from_str(&v).ok()))
}

fn escribir(conn: &Connection, clave: &str, valor: &Value) -> ScResult<()> {
    conn.execute(
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor",
        rusqlite::params![clave, valor.to_string()],
    )
    .map_err(fallo)?;
    Ok(())
}

/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn apariencia(db: &BaseDeDatos) -> ScResult<Apariencia> {
    let conn = db.conexion()?;
    let texto = |v: Option<Value>| v.and_then(|v| v.as_str().map(str::to_owned));
    Ok(Apariencia {
        tema: texto(leer(&conn, "tema")?)
            .map_or_else(|| TEMA_DE_FABRICA.to_owned(), |t| migrar_tema(&t)),
        tipografia: texto(leer(&conn, "tipografia")?)
            .filter(|t| TIPOGRAFIAS.contains(&t.as_str()))
            .unwrap_or_else(|| TIPOGRAFIA_DE_FABRICA.to_owned()),
        escala: leer(&conn, "escala")?
            .and_then(|v| v.as_f64())
            .filter(|e| (75.0..=150.0).contains(e))
            .unwrap_or(100.0),
        idioma: texto(leer(&conn, "idioma")?)
            .filter(|i| crate::idioma::Idioma::desde_codigo(i).is_some()),
        lenguaje: texto(leer(&conn, "lenguaje")?)
            .filter(|l| LENGUAJES.contains(&l.as_str()))
            .unwrap_or_else(|| LENGUAJES[0].to_owned()),
    })
}

/// Los ajustes de los avisos; los de fábrica si no hay o no se entienden.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn avisos(db: &BaseDeDatos) -> ScResult<AjustesAvisos> {
    let conn = db.conexion()?;
    Ok(leer(&conn, "avisos")?
        .and_then(|v| serde_json::from_value::<AjustesAvisos>(v).ok())
        .filter(AjustesAvisos::valido)
        .unwrap_or_default())
}

/// # Errors
///
/// [`ScError::InvalidInput`] si los valores no tienen sentido.
pub fn guardar_avisos(db: &BaseDeDatos, a: &AjustesAvisos) -> ScResult<()> {
    if !a.valido() {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    escribir(
        &conn,
        "avisos",
        &serde_json::to_value(a).map_err(|_| ScError::Internal)?,
    )
}

/// Comprueba que un valor vale para su clave. Las claves fuera de la lista se
/// rechazan.
fn validar(clave: &str, valor: &Value) -> ScResult<()> {
    let ok = match clave {
        "tema" => valor.as_str().is_some_and(|t| {
            !t.is_empty()
                && t.len() <= 64
                && t.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        }),
        "tipografia" => valor.as_str().is_some_and(|t| TIPOGRAFIAS.contains(&t)),
        "escala" => valor
            .as_f64()
            .is_some_and(|e| ESCALAS.iter().any(|v| (v - e).abs() < f64::EPSILON)),
        "lenguaje" => valor.as_str().is_some_and(|l| LENGUAJES.contains(&l)),
        "idioma" => valor
            .as_str()
            .is_some_and(|i| crate::idioma::Idioma::desde_codigo(i).is_some()),
        // Los interruptores de los puentes con otras apps: sin esta rama, encender
        // cualquiera desde Ajustes fallaba con `PATH_NOT_ALLOWED`.
        k if crate::puentes::es_preferencia(k) => valor.is_boolean(),
        _ => return Err(ScError::PathNotAllowed),
    };
    if ok {
        Ok(())
    } else {
        Err(ScError::InvalidInput)
    }
}

/// # Errors
///
/// - [`ScError::PathNotAllowed`] si la clave no es una de las que la interfaz
///   puede cambiar.
/// - [`ScError::InvalidInput`] si el valor no vale para esa clave.
pub fn guardar(db: &BaseDeDatos, clave: &str, valor: &Value) -> ScResult<()> {
    validar(clave, valor)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    escribir(&tx, clave, valor)?;
    // El tema también en el perfil: el teléfono usa el mismo catálogo de la suite,
    // así que una copia o la sincronización abren con el mismo tema.
    if clave == "tema" {
        tx.execute("UPDATE user_profiles SET theme_mode = ?1", [valor.as_str()])
            .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)?;
    if clave == "idioma" {
        if let Some(i) = valor.as_str().and_then(crate::idioma::Idioma::desde_codigo) {
            crate::idioma::fijar(i);
            // Los alimentos de partida siguen al idioma de la interfaz.
            crate::comida::retraducir_semilla(db)?;
        }
    }
    Ok(())
}

/// Fija el idioma del runtime con el que está guardado. Se llama al arrancar.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn cargar_idioma(db: &BaseDeDatos) -> ScResult<()> {
    let conn = db.conexion()?;
    if let Some(i) = leer(&conn, "idioma")?
        .as_ref()
        .and_then(Value::as_str)
        .and_then(crate::idioma::Idioma::desde_codigo)
    {
        crate::idioma::fijar(i);
    }
    Ok(())
}

/// La política de red guardada; la de fábrica, que no deja salir nada, si no hay
/// ninguna o no se puede leer.
#[must_use]
pub fn politica(db: &BaseDeDatos) -> PoliticaDeRed {
    db.conexion()
        .ok()
        .and_then(|c| leer(&c, "politica_de_red").ok().flatten())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Guarda la política y la aplica a la puerta. Si no se puede guardar, la puerta
/// sigue como estaba, para que lo que se ve y lo que se cumple no se separen.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede guardar.
pub fn cambiar_politica(db: &BaseDeDatos, red: &Red, nueva: PoliticaDeRed) -> ScResult<()> {
    let conn = db.conexion()?;
    escribir(
        &conn,
        "politica_de_red",
        &serde_json::to_value(&nueva).map_err(|_| ScError::Internal)?,
    )?;
    red.cambiar_politica(nueva);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sin_preferencias_la_apariencia_es_la_de_fabrica() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let a = apariencia(&db).unwrap();
        assert_eq!(
            (a.tema.as_str(), a.tipografia.as_str(), a.escala),
            (TEMA_DE_FABRICA, TIPOGRAFIA_DE_FABRICA, 100.0)
        );
        assert_eq!(a.idioma, None);
        assert_eq!(a.lenguaje, "material");
    }

    #[test]
    fn un_tema_del_catalogo_anterior_abre_con_su_equivalente_sin_error() {
        let db = BaseDeDatos::en_memoria().unwrap();
        guardar(&db, "tema", &json!("samsung_dark")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, "selfcare_pulso_nocturno");
        guardar(&db, "tema", &json!("samsung_light")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, "selfcare_lino_carmesi");
        guardar(&db, "tema", &json!("tema_desconocido")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, TEMA_DE_FABRICA);
        guardar(&db, "tema", &json!("vault_tinta_zafiro")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, "vault_tinta_zafiro");
    }

    #[test]
    fn la_escala_solo_admite_los_pasos_del_control_y_el_lenguaje_los_tres() {
        let db = BaseDeDatos::en_memoria().unwrap();
        guardar(&db, "escala", &json!(125)).unwrap();
        assert_eq!(
            guardar(&db, "escala", &json!(117)),
            Err(ScError::InvalidInput)
        );
        guardar(&db, "lenguaje", &json!("fluent")).unwrap();
        assert_eq!(apariencia(&db).unwrap().lenguaje, "fluent");
        assert_eq!(
            guardar(&db, "lenguaje", &json!("otro")),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn los_interruptores_de_los_puentes_se_guardan_y_solo_como_si_o_no() {
        let db = BaseDeDatos::en_memoria().unwrap();
        for p in crate::puentes::PUENTES {
            crate::puentes::fijar(&db, p, false).unwrap();
            assert!(!crate::puentes::encendido(&db, p).unwrap());
        }
        guardar(&db, "puente_lectura_books", &json!(true)).unwrap();
        assert!(crate::puentes::encendido(&db, crate::puentes::Puente::LecturaBooks).unwrap());
        assert_eq!(
            guardar(&db, "puente_lectura_books", &json!("si")),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn solo_se_guardan_las_claves_de_la_lista_con_su_tipo() {
        let db = BaseDeDatos::en_memoria().unwrap();
        guardar(&db, "tema", &json!("selfcare_bosque_boreal")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, "selfcare_bosque_boreal");
        assert_eq!(
            guardar(&db, "politica_de_red", &json!({})),
            Err(ScError::PathNotAllowed)
        );
        assert_eq!(
            guardar(&db, "escala", &json!(400)),
            Err(ScError::InvalidInput)
        );
        assert_eq!(
            guardar(&db, "tema", &json!("<script>")),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn los_avisos_sin_sentido_se_rechazan_y_los_de_fabrica_son_una_jornada() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let a = avisos(&db).unwrap();
        assert_eq!(
            (a.pausa_cada_min, a.vista_cada_min, a.jornada_dias),
            (60, 20, 31)
        );
        let mut malo = a;
        malo.jornada_desde = 20 * 60;
        assert_eq!(guardar_avisos(&db, &malo), Err(ScError::InvalidInput));
        let mut bueno = a;
        bueno.pausa_cada_min = 45;
        guardar_avisos(&db, &bueno).unwrap();
        assert_eq!(avisos(&db).unwrap().pausa_cada_min, 45);
    }

    #[test]
    fn la_politica_guardada_se_aplica_a_la_puerta() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let red = Red::new(politica(&db));
        let nueva = PoliticaDeRed {
            general: true,
            servicios: [crate::net::Servicio::OpenFoodFacts].into_iter().collect(),
        };
        cambiar_politica(&db, &red, nueva.clone()).unwrap();
        assert_eq!(red.politica(), nueva);
        assert_eq!(politica(&db), nueva);
    }
}
