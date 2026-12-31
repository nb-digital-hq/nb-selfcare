//! La hora y las fechas: de dónde salen y cómo se guardan.
//!
//! **La hora sale de un solo sitio** (Constitución, regla 4): ninguna regla llama
//! a `Local::now()` por su cuenta, sino a [`ahora`], que en las pruebas se puede
//! fijar por hilo. Así una prueba de "a medianoche cambia el día" no depende de
//! cuándo se ejecute.
//!
//! **El formato es el de NB SelfCare Mobile** (ADR-004): las fechas se guardan
//! como texto ISO-8601 con la diferencia horaria local detrás de un espacio
//! (`2026-01-02T08:30:05.123 -05:00`), que es lo que escribe Drift en el
//! teléfono, y los días como `YYYY-MM-DD`. Al leer se aceptan además las
//! variantes que puede traer una copia: con `Z`, sin diferencia horaria y el
//! `CURRENT_TIMESTAMP` de SQLite (que es UTC).

use chrono::{
    DateTime, Duration, FixedOffset, Local, NaiveDate, NaiveDateTime, Offset as _, TimeZone, Utc,
};

#[cfg(test)]
thread_local! {
    static FIJADA: std::cell::Cell<Option<NaiveDateTime>> = const { std::cell::Cell::new(None) };
}

/// La hora local de ahora, sin zona: todas las reglas razonan en la hora de
/// quien usa la aplicación.
#[must_use]
pub fn ahora() -> NaiveDateTime {
    #[cfg(test)]
    if let Some(f) = FIJADA.with(std::cell::Cell::get) {
        return f;
    }
    Local::now().naive_local()
}

/// Fija la hora de este hilo. Solo en las pruebas.
#[cfg(test)]
pub fn fijar(hora: NaiveDateTime) {
    FIJADA.with(|c| c.set(Some(hora)));
}

/// El día de hoy.
#[must_use]
pub fn hoy() -> NaiveDate {
    ahora().date()
}

/// La clave de un día, como la guarda el teléfono: `YYYY-MM-DD`.
#[must_use]
pub fn clave(dia: NaiveDate) -> String {
    dia.format("%Y-%m-%d").to_string()
}

/// El día de una clave `YYYY-MM-DD`.
#[must_use]
pub fn de_clave(clave: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(clave.get(..10)?, "%Y-%m-%d").ok()
}

/// Segundos que la hora local de `zona` va por delante de UTC en `hora`.
///
/// Al adelantar el reloj hay horas que no existen (en parte de América, la propia
/// medianoche). Para ellas vale la diferencia de justo antes del salto: escribir `+00:00`
/// las mandaba al día anterior al leerlas, también en una fecha de nacimiento.
fn desfase_en<Z: TimeZone>(zona: &Z, hora: NaiveDateTime) -> i32 {
    zona.from_local_datetime(&hora)
        .earliest()
        .or_else(|| {
            zona.from_local_datetime(&(hora - Duration::hours(3)))
                .latest()
        })
        .map_or(0, |h| h.offset().fix().local_minus_utc())
}

/// La misma hora en UTC, para medir tiempo de verdad y no diferencias de reloj.
fn en_utc<Z: TimeZone>(zona: &Z, hora: NaiveDateTime) -> NaiveDateTime {
    hora - Duration::seconds(i64::from(desfase_en(zona, hora)))
}

fn transcurrido_en<Z: TimeZone>(zona: &Z, desde: NaiveDateTime, hasta: NaiveDateTime) -> Duration {
    en_utc(zona, hasta) - en_utc(zona, desde)
}

fn sumar_en<Z: TimeZone>(zona: &Z, hora: NaiveDateTime, tiempo: Duration) -> NaiveDateTime {
    zona.from_utc_datetime(&(en_utc(zona, hora) + tiempo))
        .naive_local()
}

/// El tiempo que pasó de verdad entre dos horas locales. Restarlas a secas suma o quita
/// una hora cuando en medio cambió el horario de verano: un ayuno de 16 horas salía de 15
/// o de 17. El teléfono también cuenta instantes, así que los dos dan lo mismo.
#[must_use]
pub fn transcurrido(desde: NaiveDateTime, hasta: NaiveDateTime) -> Duration {
    transcurrido_en(&Local, desde, hasta)
}

/// La hora local que será (o fue, con un tiempo negativo) pasado ese tiempo real.
#[must_use]
pub fn sumar(hora: NaiveDateTime, tiempo: Duration) -> NaiveDateTime {
    sumar_en(&Local, hora, tiempo)
}

/// Una hora local en el formato de Drift, con la diferencia horaria que tenía
/// ese momento en la zona del equipo.
#[must_use]
pub fn texto(hora: NaiveDateTime) -> String {
    let desfase = desfase_en(&Local, hora);
    let signo = if desfase < 0 { '-' } else { '+' };
    let minutos = desfase.abs() / 60;
    format!(
        "{} {signo}{:02}:{:02}",
        hora.format("%Y-%m-%dT%H:%M:%S%.3f"),
        minutos / 60,
        minutos % 60
    )
}

/// Lee una fecha guardada y la devuelve en hora local. `None` si no se entiende.
#[must_use]
pub fn leer(texto: &str) -> Option<NaiveDateTime> {
    let t = texto.trim();
    // `2026-01-02T08:30:05.123 -05:00`: el formato de Drift para horas locales.
    if let Some((base, desfase)) = t.rsplit_once(' ') {
        if desfase.starts_with(['+', '-']) && desfase.len() == 6 {
            let conjunto = format!("{base}{desfase}");
            if let Ok(h) =
                DateTime::<FixedOffset>::parse_from_str(&conjunto, "%Y-%m-%dT%H:%M:%S%.f%:z")
            {
                return Some(h.with_timezone(&Local).naive_local());
            }
        }
    }
    // Con `Z` o con la diferencia pegada: RFC 3339.
    if let Ok(h) = DateTime::parse_from_rfc3339(t) {
        return Some(h.with_timezone(&Local).naive_local());
    }
    // Sin zona: hora local tal cual (Drift con horas locales antiguas).
    for formato in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%dT%H:%M"] {
        if let Ok(h) = NaiveDateTime::parse_from_str(t, formato) {
            return Some(h);
        }
    }
    // `CURRENT_TIMESTAMP` de SQLite: UTC con un espacio en medio.
    if let Ok(h) = NaiveDateTime::parse_from_str(t, "%Y-%m-%d %H:%M:%S") {
        return Some(
            Utc.from_utc_datetime(&h)
                .with_timezone(&Local)
                .naive_local(),
        );
    }
    // Solo el día.
    de_clave(t).and_then(|d| d.and_hms_opt(0, 0, 0))
}

/// Minutos desde la medianoche de una hora local.
#[must_use]
pub fn minutos_del_dia(hora: NaiveDateTime) -> u32 {
    use chrono::Timelike as _;
    hora.hour() * 60 + hora.minute()
}

/// El día de la semana como bit del teléfono: lunes es el bit 0 y domingo el 6
/// (`127` son todos los días).
#[must_use]
pub fn bit_del_dia(dia: NaiveDate) -> u8 {
    use chrono::Datelike as _;
    1 << dia.weekday().num_days_from_monday()
}

/// Días completos entre dos horas, como `Duration::inDays` de Dart (trunca).
#[must_use]
pub fn dias_entre(desde: NaiveDateTime, hasta: NaiveDateTime) -> i64 {
    (hasta - desde).num_days()
}

/// Edad en años con decimales, como `calculateDynamicAge` del teléfono.
#[must_use]
pub fn edad(nacimiento: NaiveDateTime, referencia: NaiveDateTime) -> f64 {
    let dias = (referencia - nacimiento).num_days();
    if dias > 0 {
        dias as f64 / 365.25
    } else {
        0.0
    }
}

/// Años cumplidos, los que se dicen en voz alta. Dividir días entre 365,25 deja a algunas
/// personas con un año menos justo el día de su cumpleaños.
#[must_use]
pub fn anios_cumplidos(nacimiento: NaiveDate, dia: NaiveDate) -> i64 {
    dia.years_since(nacimiento).map_or(0, i64::from)
}

/// Medianoche de un día.
#[must_use]
pub fn inicio(dia: NaiveDate) -> NaiveDateTime {
    dia.and_hms_opt(0, 0, 0).unwrap_or_default()
}

/// Suma días a una fecha.
#[must_use]
pub fn mas_dias(dia: NaiveDate, n: i64) -> NaiveDate {
    dia + Duration::days(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(t: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(t, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    /// Una zona con un solo cambio de hora, para no depender de la del equipo.
    #[derive(Clone)]
    struct ZonaConSalto {
        /// El instante UTC del cambio.
        cuando: NaiveDateTime,
        antes: FixedOffset,
        despues: FixedOffset,
    }

    impl TimeZone for ZonaConSalto {
        type Offset = FixedOffset;

        fn from_offset(_: &FixedOffset) -> Self {
            unreachable!("las pruebas no reconstruyen la zona desde una diferencia")
        }

        fn offset_from_local_date(&self, dia: &NaiveDate) -> chrono::LocalResult<FixedOffset> {
            self.offset_from_local_datetime(&inicio(*dia))
        }

        fn offset_from_local_datetime(
            &self,
            hora: &NaiveDateTime,
        ) -> chrono::LocalResult<FixedOffset> {
            use chrono::LocalResult::{Ambiguous, None, Single};
            let de = |o: &FixedOffset| {
                *hora - Duration::seconds(i64::from(o.local_minus_utc())) < self.cuando
            };
            match (de(&self.antes), de(&self.despues)) {
                (true, true) => Single(self.antes),
                (false, false) => Single(self.despues),
                (true, false) => Ambiguous(self.antes, self.despues),
                (false, true) => None,
            }
        }

        fn offset_from_utc_date(&self, dia: &NaiveDate) -> FixedOffset {
            self.offset_from_utc_datetime(&inicio(*dia))
        }

        fn offset_from_utc_datetime(&self, hora: &NaiveDateTime) -> FixedOffset {
            if *hora < self.cuando {
                self.antes
            } else {
                self.despues
            }
        }
    }

    fn zona(cuando: &str, antes: i32, despues: i32) -> ZonaConSalto {
        let horas = |n: i32| FixedOffset::east_opt(n * 3600).unwrap();
        ZonaConSalto {
            cuando: h(cuando),
            antes: horas(antes),
            despues: horas(despues),
        }
    }

    #[test]
    fn el_cambio_de_hora_no_alarga_ni_acorta_lo_transcurrido() {
        // Se adelanta el reloj: de 20:00 a 12:00 hay 16 horas de reloj y 15 de verdad.
        let primavera = zona("2026-03-29 01:00:00", 1, 2);
        let (noche, mediodia) = (h("2026-03-28 20:00:00"), h("2026-03-29 12:00:00"));
        assert_eq!(
            transcurrido_en(&primavera, noche, mediodia),
            Duration::hours(15)
        );
        // Se atrasa: las mismas 16 de reloj son 17.
        let otono = zona("2026-10-25 01:00:00", 2, 1);
        let (noche, mediodia) = (h("2026-10-24 20:00:00"), h("2026-10-25 12:00:00"));
        assert_eq!(
            transcurrido_en(&otono, noche, mediodia),
            Duration::hours(17)
        );
        // Sin cambio en medio, la resta de siempre.
        assert_eq!(
            transcurrido_en(&otono, h("2026-07-01 20:00:00"), h("2026-07-02 12:00:00")),
            Duration::hours(16)
        );
    }

    #[test]
    fn sumar_y_medir_se_corresponden_tambien_con_un_cambio_de_hora() {
        for z in [
            zona("2026-03-29 01:00:00", 1, 2),
            zona("2026-10-25 01:00:00", 2, 1),
        ] {
            let fin = h("2026-03-29 12:00:00").max(z.cuando + Duration::hours(12));
            let inicio = sumar_en(&z, fin, Duration::hours(-16));
            assert_eq!(transcurrido_en(&z, inicio, fin), Duration::hours(16));
        }
    }

    #[test]
    fn una_medianoche_que_no_existio_no_cae_en_el_dia_anterior() {
        // Donde el reloj se adelanta a medianoche, el día empieza a la 01:00.
        let z = zona("1995-10-15 03:00:00", -3, -2);
        let nacimiento = h("1995-10-15 00:00:00");
        assert_eq!(desfase_en(&z, nacimiento), -3 * 3600);
        let leida = z.from_utc_datetime(&en_utc(&z, nacimiento)).naive_local();
        assert_eq!(leida, h("1995-10-15 01:00:00"));
    }

    #[test]
    fn lo_que_se_escribe_se_lee_igual() {
        let hora = h("2026-03-14 21:07:09");
        assert_eq!(leer(&texto(hora)), Some(hora));
    }

    #[test]
    fn se_escribe_como_drift_con_la_diferencia_horaria_detras_de_un_espacio() {
        let t = texto(h("2026-01-02 08:30:05"));
        assert!(t.starts_with("2026-01-02T08:30:05.000 "), "{t}");
        let desfase = t.rsplit_once(' ').unwrap().1;
        assert!(desfase.starts_with(['+', '-']) && desfase.len() == 6, "{t}");
    }

    #[test]
    fn se_leen_todas_las_variantes_que_puede_traer_una_copia() {
        for t in [
            "2026-01-02T08:30:05.123 -05:00",
            "2026-01-02T08:30:00.000Z",
            "2026-01-02T08:30:05.123",
            "2026-01-02 08:30:00",
            "2026-01-02",
        ] {
            assert!(leer(t).is_some(), "{t}");
        }
        assert_eq!(leer("ayer"), None);
    }

    #[test]
    fn la_hora_fijada_es_la_que_ven_las_reglas() {
        fijar(h("2026-05-01 10:00:00"));
        assert_eq!(clave(hoy()), "2026-05-01");
        assert_eq!(minutos_del_dia(ahora()), 600);
    }

    #[test]
    fn el_lunes_es_el_primer_bit_y_el_domingo_el_ultimo() {
        assert_eq!(bit_del_dia(de_clave("2026-11-16").unwrap()), 1);
        assert_eq!(bit_del_dia(de_clave("2026-11-22").unwrap()), 64);
    }

    #[test]
    fn el_anio_se_cumple_el_dia_del_cumpleanos() {
        let d = |t: &str| de_clave(t).unwrap();
        assert_eq!(anios_cumplidos(d("1990-05-10"), d("2027-05-09")), 36);
        assert_eq!(anios_cumplidos(d("1990-05-10"), d("2027-05-10")), 37);
        assert_eq!(anios_cumplidos(d("2000-02-29"), d("2026-03-01")), 26);
        assert_eq!(anios_cumplidos(d("2030-01-01"), d("2026-01-01")), 0);
    }

    #[test]
    fn la_edad_cuenta_anios_de_365_25_dias() {
        let e = edad(h("1990-01-01 00:00:00"), h("2026-01-01 00:00:00"));
        assert!((e - 36.0).abs() < 0.001, "{e}");
    }
}
