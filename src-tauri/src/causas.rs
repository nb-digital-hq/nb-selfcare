//! ¿Por qué me siento así? Causa y efecto en tus propios registros.
//!
//! Es un motor determinista y local: compara tus días en dos grupos (por
//! ejemplo, los días con café después del límite y los demás) y mira si la noche
//! o el día siguiente fueron distintos. Solo habla cuando hay bastantes días en
//! cada grupo y la diferencia es apreciable; aun así lo presenta como algo que
//! «tiende a pasar» en tus datos, nunca como una causa demostrada ni un
//! diagnóstico. Se descartó un modelo estadístico más fino: con meses de datos
//! de una sola persona, una comparación de medias clara se explica mejor y se
//! equivoca de formas más fáciles de entender.

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::{diario, fechas, formulas, perfil};

/// Días mínimos en cada grupo para decir algo.
const MINIMO_POR_GRUPO: usize = 5;

/// Lo que se sabe de un día para comparar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dia {
    pub dia: String,
    /// mg de cafeína tomados después del límite del día.
    pub cafeina_tarde_mg: f64,
    pub cafeina_mg: f64,
    /// Horas dormidas la noche que empieza ese día (la del día siguiente).
    pub sueno_siguiente_h: Option<f64>,
    pub fibra_g: Option<f64>,
    pub kcal_ultra: Option<f64>,
    pub kcal: Option<f64>,
    pub energia: Option<f64>,
    pub animo: Option<f64>,
    pub energia_siguiente: Option<f64>,
    pub molestia_digestiva: Option<f64>,
    pub molestia_siguiente: Option<f64>,
    pub entreno_min: f64,
    pub agua_ml: f64,
    pub ayuno_completado: bool,
}

/// Un hallazgo para contar con palabras. El texto lo arma la interfaz con la
/// clave y las cifras, en el idioma elegido.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Hallazgo {
    /// `cafeTardeSueno`, `fibraEnergia`, `entrenoAnimo`, `aguaEnergia`,
    /// `ultraprocesadoDigestion`, `ayunoEnergia`, `suenoEnergia`.
    pub clave: String,
    /// La media del efecto en los días del grupo.
    pub con: f64,
    /// La media en los demás días.
    pub sin: f64,
    pub dias_con: u32,
    pub dias_sin: u32,
    /// `true` si la diferencia va a mejor (más sueño, más energía, menos molestia).
    pub favorable: bool,
}

/// Una hora de la curva de cafeína de hoy.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PuntoCafeina {
    /// Minutos desde la medianoche de hoy; pasan de 1440 tras medianoche.
    pub minuto: i64,
    pub mg: f64,
}

/// Lo que muestra la vista: hallazgos, la curva del café y cuántos días hay.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Causas {
    pub hallazgos: Vec<Hallazgo>,
    pub dias_con_datos: u32,
    pub curva_cafeina: Vec<PuntoCafeina>,
    /// Minuto de la hora de dormir objetivo, en la misma escala que la curva.
    pub dormir: i64,
    /// Minuto del límite sugerido para la última taza.
    pub limite: i64,
    /// Lo que la persona puede tener en sangre al dormir sin que se note.
    pub tolerable_mg: f64,
}

fn media(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

/// Compara el efecto entre los días del grupo y los demás. `umbral` es la
/// diferencia mínima de medias, en las unidades del efecto, para mencionarlo.
fn comparar(
    clave: &str,
    dias: &[Dia],
    en_grupo: impl Fn(&Dia) -> Option<bool>,
    efecto: impl Fn(&Dia) -> Option<f64>,
    umbral: f64,
    mas_es_mejor: bool,
) -> Option<Hallazgo> {
    let (mut con, mut sin) = (Vec::new(), Vec::new());
    for d in dias {
        if let (Some(g), Some(e)) = (en_grupo(d), efecto(d)) {
            if g {
                con.push(e);
            } else {
                sin.push(e);
            }
        }
    }
    if con.len() < MINIMO_POR_GRUPO || sin.len() < MINIMO_POR_GRUPO {
        return None;
    }
    let (a, b) = (media(&con)?, media(&sin)?);
    ((a - b).abs() >= umbral).then(|| Hallazgo {
        clave: clave.to_owned(),
        con: formulas::fijo(a, 1),
        sin: formulas::fijo(b, 1),
        dias_con: u32::try_from(con.len()).unwrap_or(u32::MAX),
        dias_sin: u32::try_from(sin.len()).unwrap_or(u32::MAX),
        favorable: (a > b) == mas_es_mejor,
    })
}

/// Los hallazgos de unos días, de mayor a menor diferencia relativa.
#[must_use]
pub fn hallazgos(dias: &[Dia]) -> Vec<Hallazgo> {
    let mut v: Vec<Hallazgo> = [
        comparar(
            "cafeTardeSueno",
            dias,
            |d| Some(d.cafeina_tarde_mg >= 40.0),
            |d| d.sueno_siguiente_h,
            0.4,
            true,
        ),
        comparar(
            "fibraEnergia",
            dias,
            |d| d.fibra_g.map(|f| f >= 25.0),
            |d| d.energia,
            0.5,
            true,
        ),
        comparar(
            "entrenoAnimo",
            dias,
            |d| Some(d.entreno_min >= 20.0),
            |d| d.animo,
            0.5,
            true,
        ),
        comparar(
            "aguaEnergia",
            dias,
            |d| d.kcal.map(|_| d.agua_ml >= 1500.0),
            |d| d.energia,
            0.5,
            true,
        ),
        comparar(
            "ultraprocesadoDigestion",
            dias,
            |d| match (d.kcal_ultra, d.kcal) {
                (Some(u), Some(k)) if k > 0.0 => Some(u / k >= 0.3),
                _ => None,
            },
            |d| d.molestia_siguiente,
            0.5,
            false,
        ),
        comparar(
            "ayunoEnergia",
            dias,
            |d| Some(d.ayuno_completado),
            |d| d.energia_siguiente,
            0.5,
            true,
        ),
        comparar(
            "suenoEnergia",
            dias,
            |d| d.sueno_siguiente_h.map(|h| h >= 7.0),
            |d| d.energia_siguiente,
            0.5,
            true,
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    v.sort_by(|a, b| {
        let r = |h: &Hallazgo| (h.con - h.sin).abs() / h.sin.abs().max(1.0);
        r(b).total_cmp(&r(a))
    });
    v
}

fn por_dia(conn: &Connection, sql: &str, desde: &str) -> ScResult<BTreeMap<String, f64>> {
    let mut st = conn.prepare(sql).map_err(fallo)?;
    let v = st
        .query_map([desde], |f| {
            Ok((f.get::<_, String>(0)?, f.get::<_, Option<f64>>(1)?))
        })
        .map_err(fallo)?
        .filter_map(Result::ok)
        .filter_map(|(d, v)| Some((d, v?)))
        .collect();
    Ok(v)
}

/// Reúne los días de los últimos `n` días.
///
/// # Errors
///
/// [`ScError::InvalidInput`] fuera de 14–366 días.
pub fn reunir(conn: &Connection, n: u32) -> ScResult<Vec<Dia>> {
    if !(14..=366).contains(&n) {
        return Err(ScError::InvalidInput);
    }
    let hoy = fechas::hoy();
    let desde = fechas::clave(fechas::mas_dias(hoy, -i64::from(n)));
    let (dormir_min, corte_h) = perfil::leer(conn)?.map_or((23 * 60, 8.0), |f| {
        (f.perfil.hora_dormir, f.perfil.corte_cafeina_h)
    });
    let limite = (dormir_min - (corte_h * 60.0).round() as i64).rem_euclid(24 * 60);
    let cafe_total = por_dia(conn, "SELECT date_key, sum(caffeine_mg) FROM caffeine_logs WHERE date_key >= ?1 GROUP BY date_key", &desde)?;
    let cafe_tarde = {
        let mut st = conn
            .prepare(
                "SELECT date_key, logged_at, caffeine_mg FROM caffeine_logs WHERE date_key >= ?1",
            )
            .map_err(fallo)?;
        let mut m: BTreeMap<String, f64> = BTreeMap::new();
        for fila in st
            .query_map([&desde], |f| {
                Ok((
                    f.get::<_, String>(0)?,
                    f.get::<_, String>(1)?,
                    f.get::<_, f64>(2)?,
                ))
            })
            .map_err(fallo)?
        {
            let (d, t, mg) = fila.map_err(fallo)?;
            if let Some(t) = fechas::leer(&t) {
                use chrono::Timelike;
                if i64::from(t.hour() * 60 + t.minute()) >= limite {
                    *m.entry(d).or_default() += mg;
                }
            }
        }
        m
    };
    let sueno = por_dia(conn, "SELECT date_key, sleep_duration_minutes / 60.0 FROM daily_summaries WHERE date_key >= ?1 AND sleep_duration_minutes > 0", &desde)?;
    let agua = por_dia(conn, "SELECT date_key, sum(volume_ml) FROM hydration_logs WHERE date_key >= ?1 GROUP BY date_key", &desde)?;
    let comida = {
        let mut st = conn
            .prepare(
                "SELECT l.date_key, sum(l.total_kcal), sum(l.total_fiber_g),
                        sum(CASE WHEN f.nova_group = 4 THEN l.total_kcal ELSE 0 END)
                 FROM food_logs l JOIN food_items f ON f.id = l.food_item_id
                 WHERE l.date_key >= ?1 GROUP BY l.date_key",
            )
            .map_err(fallo)?;
        let v: BTreeMap<String, (f64, f64, f64)> = st
            .query_map([&desde], |f| {
                Ok((f.get::<_, String>(0)?, (f.get(1)?, f.get(2)?, f.get(3)?)))
            })
            .map_err(fallo)?
            .filter_map(Result::ok)
            .collect();
        v
    };
    let energia = por_dia(conn, "SELECT date_key, avg(energy_level) FROM journal_entries WHERE date_key >= ?1 AND energy_level IS NOT NULL GROUP BY date_key", &desde)?;
    let animo = por_dia(conn, "SELECT date_key, avg(mood_score) FROM journal_entries WHERE date_key >= ?1 AND mood_score IS NOT NULL GROUP BY date_key", &desde)?;
    let molestia = por_dia(conn, "SELECT date_key, avg(discomfort_level) FROM digestive_logs WHERE date_key >= ?1 GROUP BY date_key", &desde)?;
    let entreno = por_dia(conn, "SELECT date_key, sum(duration_minutes) FROM workout_blocks WHERE date_key >= ?1 GROUP BY date_key", &desde)?;
    let ayuno = por_dia(conn, "SELECT substr(actual_ended_at, 1, 10), max(is_completed) FROM fasting_sessions WHERE actual_ended_at IS NOT NULL AND substr(actual_ended_at, 1, 10) >= ?1 GROUP BY substr(actual_ended_at, 1, 10)", &desde)?;
    let mut dias = Vec::with_capacity(n as usize);
    for i in 0..=i64::from(n) {
        let d = fechas::mas_dias(hoy, -i64::from(n) + i);
        let clave = fechas::clave(d);
        let siguiente = fechas::clave(fechas::mas_dias(d, 1));
        let c = comida.get(&clave);
        dias.push(Dia {
            cafeina_tarde_mg: cafe_tarde.get(&clave).copied().unwrap_or(0.0),
            cafeina_mg: cafe_total.get(&clave).copied().unwrap_or(0.0),
            sueno_siguiente_h: sueno.get(&siguiente).copied(),
            fibra_g: c.map(|c| c.1),
            kcal_ultra: c.map(|c| c.2),
            kcal: c.map(|c| c.0),
            energia: energia.get(&clave).copied(),
            animo: animo.get(&clave).copied(),
            energia_siguiente: energia.get(&siguiente).copied(),
            molestia_digestiva: molestia.get(&clave).copied(),
            molestia_siguiente: molestia.get(&siguiente).copied(),
            entreno_min: entreno.get(&clave).copied().unwrap_or(0.0),
            agua_ml: agua.get(&clave).copied().unwrap_or(0.0),
            ayuno_completado: ayuno.get(&clave).is_some_and(|v| *v > 0.0),
            dia: clave,
        });
    }
    Ok(dias)
}

/// La curva de cafeína de hoy cada media hora, de las 6:00 a dos horas después
/// de la hora de dormir objetivo.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn curva_cafeina(conn: &Connection) -> ScResult<(Vec<PuntoCafeina>, i64, i64)> {
    let hoy = fechas::hoy();
    let inicio = fechas::inicio(hoy);
    let (dormir_min, corte_h) = perfil::leer(conn)?.map_or((23 * 60, 8.0), |f| {
        (f.perfil.hora_dormir, f.perfil.corte_cafeina_h)
    });
    let dormir = if dormir_min < 12 * 60 {
        dormir_min + 24 * 60
    } else {
        dormir_min
    };
    let ayer = fechas::clave(fechas::mas_dias(hoy, -1));
    let mut st = conn
        .prepare("SELECT logged_at, caffeine_mg FROM caffeine_logs WHERE date_key >= ?1")
        .map_err(fallo)?;
    let tomas: Vec<(i64, f64)> = st
        .query_map([ayer], |f| {
            Ok((f.get::<_, String>(0)?, f.get::<_, f64>(1)?))
        })
        .map_err(fallo)?
        .filter_map(Result::ok)
        .filter_map(|(t, mg)| Some(((fechas::leer(&t)? - inicio).num_minutes(), mg)))
        .collect();
    let puntos = (12..=(dormir + 120) / 30)
        .map(|k| {
            let minuto = k * 30;
            let mg: f64 = tomas
                .iter()
                .filter(|(t, _)| *t <= minuto)
                .map(|(t, mg)| diario::residuo(*mg, (minuto - t) as f64 / 60.0))
                .sum();
            PuntoCafeina {
                minuto,
                mg: formulas::fijo(mg, 1),
            }
        })
        .collect();
    Ok((puntos, dormir, dormir - (corte_h * 60.0).round() as i64))
}

/// Lo que muestra la vista de causa y efecto.
///
/// # Errors
///
/// Los de almacenamiento.
pub fn causas(db: &BaseDeDatos) -> ScResult<Causas> {
    let mut conn = db.conexion()?;
    let tx = db::lectura_coherente(&mut conn)?;
    let dias = reunir(&tx, 120)?;
    let con_datos = dias
        .iter()
        .filter(|d| d.kcal.is_some() || d.energia.is_some() || d.sueno_siguiente_h.is_some())
        .count();
    let (curva, dormir, limite) = curva_cafeina(&tx)?;
    Ok(Causas {
        hallazgos: hallazgos(&dias),
        dias_con_datos: u32::try_from(con_datos).unwrap_or(u32::MAX),
        curva_cafeina: curva,
        dormir,
        limite,
        tolerable_mg: diario::MAX_AL_DORMIR,
    })
}

/// Lo que la persona quiere probar en el simulador.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Escenario {
    /// Minuto del día de la última taza.
    pub ultima_taza: i64,
    /// mg por taza (un café filtrado ronda los 95).
    pub mg_por_taza: f64,
    pub tazas: u32,
    /// Cambio diario de calorías respecto de lo habitual (negativo, menos).
    pub cambio_kcal: f64,
    /// Semanas que se mantiene el cambio.
    pub semanas: u32,
}

/// Lo que saldría del escenario.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Simulacion {
    pub cafeina_al_dormir_mg: f64,
    pub por_encima_de_lo_tolerable: bool,
    /// Kilos de cambio aproximado del peso en las semanas pedidas.
    pub cambio_peso_kg: f64,
}

/// Un simulador simple y honesto: la cafeína que queda al dormir con la vida
/// media de 5,5 h, y el cambio de peso con 7700 kcal por kilo. No pretende más.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con valores fuera de rango.
pub fn simular(db: &BaseDeDatos, e: &Escenario) -> ScResult<Simulacion> {
    if !(0..24 * 60).contains(&e.ultima_taza)
        || !(0.0..=400.0).contains(&e.mg_por_taza)
        || e.tazas > 10
        || !(-1500.0..=1500.0).contains(&e.cambio_kcal)
        || e.semanas > 52
    {
        return Err(ScError::InvalidInput);
    }
    let dormir_min = perfil::leer(&*db.conexion()?)?.map_or(23 * 60, |f| f.perfil.hora_dormir);
    let dormir = if dormir_min < 12 * 60 {
        dormir_min + 24 * 60
    } else {
        dormir_min
    };
    // Las tazas, repartidas cada dos horas hasta la última.
    let mg: f64 = (0..e.tazas)
        .map(|i| {
            let toma = e.ultima_taza - i64::from(i) * 120;
            diario::residuo(e.mg_por_taza, (dormir - toma) as f64 / 60.0)
        })
        .sum();
    Ok(Simulacion {
        cafeina_al_dormir_mg: formulas::fijo(mg, 1),
        por_encima_de_lo_tolerable: mg > diario::MAX_AL_DORMIR,
        cambio_peso_kg: formulas::fijo(
            e.cambio_kcal * 7.0 * f64::from(e.semanas) / formulas::KCAL_POR_KG_GRASA,
            1,
        ),
    })
}

/// Los textos del resumen de vida, en el idioma de la interfaz.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TextosResumen {
    pub titulo: String,
    pub subtitulo: String,
    pub medias: String,
    pub hallazgos: String,
    pub sin_hallazgos: String,
    pub aviso: String,
    /// Etiqueta de cada media (`sueno`, `pasos`, `kcal`, `agua`, `energia`, `animo`).
    pub etiquetas: BTreeMap<String, String>,
    /// La frase ya redactada de cada hallazgo, por clave.
    pub frases: BTreeMap<String, String>,
}

/// El resumen de vida de los últimos 90 días, en PDF.
///
/// # Errors
///
/// [`ScError::InvalidInput`] con textos desmesurados.
pub fn resumen_de_vida(db: &BaseDeDatos, t: &TextosResumen) -> ScResult<Vec<u8>> {
    if serde_json::to_string(t).map_or(0, |s| s.len()) > 20_000 {
        return Err(ScError::InvalidInput);
    }
    let ev = crate::evolucion::evolucion(db, 90)?;
    let media_de = |f: &dyn Fn(&crate::evolucion::DiaEvolucion) -> Option<f64>| {
        let v: Vec<f64> = ev.dias.iter().filter_map(f).collect();
        media(&v)
    };
    let mut d = crate::pdf::Documento::nuevo();
    d.titulo(&t.titulo).subtitulo(&t.subtitulo);
    d.seccion(&t.medias);
    let filas: [(&str, Option<f64>, usize); 6] = [
        ("sueno", media_de(&|x| x.sueno_h), 1),
        ("pasos", media_de(&|x| x.pasos), 0),
        ("kcal", media_de(&|x| x.kcal), 0),
        ("agua", media_de(&|x| x.agua_ml), 0),
        ("energia", media_de(&|x| x.energia), 1),
        ("animo", media_de(&|x| x.animo), 1),
    ];
    for (clave, valor, decimales) in filas {
        if let Some(v) = valor {
            let etiqueta = t.etiquetas.get(clave).map_or(clave, String::as_str);
            d.fila(etiqueta, &format!("{v:.decimales$}"));
        }
    }
    d.seccion(&t.hallazgos);
    if t.frases.is_empty() {
        d.texto(&t.sin_hallazgos);
    }
    for frase in t.frases.values().take(10) {
        d.texto(&format!("• {frase}"));
    }
    d.aviso(&t.aviso);
    Ok(d.escribir())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    fn dia(cafe_tarde: f64, sueno: f64) -> Dia {
        Dia {
            cafeina_tarde_mg: cafe_tarde,
            sueno_siguiente_h: Some(sueno),
            ..Dia::default()
        }
    }

    #[test]
    fn el_cafe_de_la_tarde_con_peor_sueno_se_cuenta_solo_con_bastantes_dias() {
        let mut dias: Vec<Dia> = (0..6).map(|_| dia(120.0, 6.0)).collect();
        dias.extend((0..6).map(|_| dia(0.0, 7.5)));
        let h = hallazgos(&dias);
        assert_eq!(h[0].clave, "cafeTardeSueno");
        assert_eq!((h[0].con, h[0].sin), (6.0, 7.5));
        assert!(!h[0].favorable);
        // Con cuatro días por grupo no se dice nada.
        assert!(hallazgos(&dias[2..10]).is_empty());
    }

    #[test]
    fn una_diferencia_pequena_no_es_un_hallazgo() {
        let mut dias: Vec<Dia> = (0..8).map(|_| dia(120.0, 7.2)).collect();
        dias.extend((0..8).map(|_| dia(0.0, 7.4)));
        assert!(hallazgos(&dias).is_empty());
    }

    #[test]
    fn el_simulador_usa_la_vida_media_y_las_kcal_por_kilo() {
        let db = base_con_perfil();
        let tarde = simular(
            &db,
            &Escenario {
                ultima_taza: 18 * 60,
                mg_por_taza: 95.0,
                tazas: 1,
                cambio_kcal: -500.0,
                semanas: 4,
            },
        )
        .unwrap();
        let pronto = simular(
            &db,
            &Escenario {
                ultima_taza: 10 * 60,
                mg_por_taza: 95.0,
                tazas: 1,
                cambio_kcal: 0.0,
                semanas: 4,
            },
        )
        .unwrap();
        assert!(tarde.cafeina_al_dormir_mg > pronto.cafeina_al_dormir_mg);
        assert_eq!(tarde.cambio_peso_kg, -1.8);
        assert!(simular(
            &db,
            &Escenario {
                ultima_taza: 5000,
                mg_por_taza: 95.0,
                tazas: 1,
                cambio_kcal: 0.0,
                semanas: 1,
            }
        )
        .is_err());
    }

    #[test]
    fn la_vista_y_el_resumen_salen_aun_sin_datos() {
        let db = base_con_perfil();
        let c = causas(&db).unwrap();
        assert!(c.hallazgos.is_empty());
        assert!(!c.curva_cafeina.is_empty());
        assert!(c.limite < c.dormir);
        let pdf = resumen_de_vida(
            &db,
            &TextosResumen {
                titulo: "Resumen".into(),
                subtitulo: "90 días".into(),
                medias: "Medias".into(),
                hallazgos: "Hallazgos".into(),
                sin_hallazgos: "Aún no".into(),
                aviso: "No es un diagnóstico.".into(),
                etiquetas: BTreeMap::new(),
                frases: BTreeMap::new(),
            },
        )
        .unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
    }
}
