//! Copias automáticas cifradas `.nbbackup` (módulo `copias` de `nb-suite`, NB Hub 1.1).
//!
//! Además de la copia `.sqlite` de siempre (que el teléfono restaura tal cual), NB SelfCare
//! puede dejar en una carpeta elegida por la persona una copia cifrada con su **Llave
//! Soberana**, la misma frase de 12 o 24 palabras que usa NB Hub. El formato, la política
//! (`nb_backup::automatico`), los nombres (`nb.selfcare-AAAAMMDDTHHMMSSZ.nbbackup`) y la
//! rotación son los de NB Hub: NB Hub y cualquier app de la suite la verifican y la abren.
//!
//! * La frecuencia es la misma de la copia automática (que NB Hub ya sincroniza por el
//!   enlace local, `frecuencia_compartida`); se conservan las cinco más recientes.
//! * La frase se guarda solo en el llavero del sistema (servicio de `nb-backup`, cuenta
//!   `nb.selfcare`), nunca en la base, en preferencias, en copias ni en registros. Sin llavero
//!   no hay copia cifrada: jamás se guarda en claro.
//! * La carpeta se recuerda en un archivo propio de la instalación (no en la base, para que
//!   no viaje en las copias ni al teléfono) y nunca cruza el puente: Ajustes solo ve su nombre.

use std::path::{Path, PathBuf};

use nb_suite::nb_backup::automatico::{self, Frecuencia, Politica};
use nb_suite::nb_backup::{ClaveApp, SovereignKey};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::paths::Rutas;

/// Identificador de la app en `.nbbackup` y cuenta del llavero.
const APP: &str = "nb.selfcare";
/// Copias cifradas que se conservan, como las `.sqlite` automáticas.
pub const CONSERVAR: u16 = 5;
const AJUSTE: &str = "copia-cifrada.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Ajuste {
    carpeta: Option<PathBuf>,
}

fn leer_ajuste(rutas: &Rutas) -> Ajuste {
    std::fs::read(rutas.datos.join(AJUSTE))
        .ok()
        .filter(|b| b.len() <= 16 * 1024)
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// La carpeta elegida, si sigue existiendo.
#[must_use]
pub fn carpeta(rutas: &Rutas) -> Option<PathBuf> {
    leer_ajuste(rutas).carpeta.filter(|c| c.is_dir())
}

/// Recuerda (o, con `None`, olvida) la carpeta de las copias cifradas.
///
/// # Errors
///
/// [`ScError::PathNotAllowed`] si está dentro de los datos de la aplicación;
/// [`ScError::StorageFailure`] si no se puede guardar.
pub fn fijar_carpeta(rutas: &Rutas, carpeta: Option<&Path>) -> ScResult<()> {
    let carpeta = match carpeta {
        Some(c) => {
            let c = c.canonicalize().map_err(|_| ScError::FileNotFound)?;
            // Dentro de los datos de la app la copia se perdería con ellos.
            if let Ok(datos) = rutas.datos.canonicalize() {
                if c.starts_with(datos) {
                    return Err(ScError::PathNotAllowed);
                }
            }
            if !c.is_dir() {
                return Err(ScError::PathNotAllowed);
            }
            Some(c)
        }
        None => None,
    };
    let b = serde_json::to_vec(&Ajuste { carpeta }).map_err(|_| ScError::Internal)?;
    let destino = rutas.datos.join(AJUSTE);
    let temporal = rutas.datos.join(format!("{AJUSTE}.tmp"));
    std::fs::write(&temporal, b).map_err(|_| ScError::StorageFailure)?;
    std::fs::rename(&temporal, destino).map_err(|_| {
        let _ = std::fs::remove_file(&temporal);
        ScError::StorageFailure
    })
}

/// Guarda la clave de copias de NB SelfCare (`backup_app_key` del contrato de NB Hub):
/// la entregada por NB Hub en hexadecimal o, como respaldo manual, la derivada de la frase de
/// la Llave Soberana. La frase nunca se guarda: solo la clave derivada para `nb.selfcare`,
/// que no abre copias de otras apps ni permite recuperar la frase.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si no es una frase BIP-39 ni una clave de 64 hexadecimales;
/// [`ScError::ComponentUnavailable`] si el sistema no tiene llavero.
pub fn guardar_llave(frase_o_clave: &str) -> ScResult<()> {
    let clave = clave_desde(frase_o_clave)?;
    // Una custodia anterior (también la de frase de versiones previas) se retira primero.
    let _ = ClaveApp::olvidar(APP);
    let _ = SovereignKey::forget(APP);
    clave
        .guardar(APP)
        .map_err(|_| ScError::ComponentUnavailable)
}

/// La clave de app a partir de lo que se escribió: hexadecimal de NB Hub o frase.
fn clave_desde(texto: &str) -> ScResult<ClaveApp> {
    let t = texto.trim();
    if t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return ClaveApp::from_hex(APP, &t.to_ascii_lowercase()).map_err(|_| ScError::InvalidInput);
    }
    SovereignKey::parse(t)
        .and_then(|k| k.derivar_app(APP))
        .map_err(|_| ScError::InvalidInput)
}

/// Retira la clave del llavero. Las copias ya hechas siguen abriéndose con la frase en NB Hub.
///
/// # Errors
///
/// [`ScError::ComponentUnavailable`] si el llavero no responde.
pub fn olvidar_llave() -> ScResult<()> {
    let _ = SovereignKey::forget(APP);
    ClaveApp::olvidar(APP).map_err(|_| ScError::ComponentUnavailable)
}

/// Pide la clave de copias a NB Hub por el canal de acceso de la app (`nb_suite::acceso`,
/// concesión que NB Hub deja en el llavero al vincular NB SelfCare) y la guarda en el llavero
/// propio, de modo que las copias siguen funcionando sin NB Hub. Devuelve `true` si la obtuvo.
/// Sin vínculo, con el host apagado o con la Llave Soberana bloqueada no hace nada: se
/// reintenta en la siguiente pasada, y la clave manual sigue sirviendo como respaldo.
pub fn pedir_a_hub() -> bool {
    if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
        return false;
    }
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return false;
    };
    match rt.block_on(nb_suite::acceso::clave_app(APP)) {
        Ok(Some(hex)) => match ClaveApp::from_hex(APP, &hex) {
            Ok(c) => {
                let _ = SovereignKey::forget(APP);
                c.guardar(APP).is_ok()
            }
            Err(_) => false,
        },
        Ok(None) => false,
        Err(e) => {
            tracing::debug!(codigo = %e, "clave de copias de NB Hub no disponible");
            false
        }
    }
}

fn llave() -> Option<SovereignKey> {
    ClaveApp::cargar(APP)
        .ok()
        .filter(|c| c.app() == APP)
        .map(|c| c.llave())
        // Custodia de frase de una versión previa: se sigue usando, derivando la de la app.
        .or_else(|| {
            SovereignKey::load(APP)
                .ok()
                .and_then(|k| k.derivar_app(APP).ok())
                .map(|c| c.llave())
        })
}

/// La política de `nb-backup` que corresponde a la frecuencia en días de la copia automática.
#[must_use]
pub fn politica(dias: u32, destino: PathBuf) -> Politica {
    Politica {
        app: APP.into(),
        frecuencia: match dias {
            0 => Frecuencia::Desactivada,
            1 => Frecuencia::Diaria,
            7 => Frecuencia::Semanal,
            _ => Frecuencia::Mensual,
        },
        destino,
        conservar: CONSERVAR,
    }
}

/// Segundos UNIX de una copia por su nombre ordenable (`nb.selfcare-20261221T153000Z.nbbackup`).
#[must_use]
pub fn marca_de(nombre: &str) -> Option<u64> {
    let sello = nombre
        .strip_prefix("nb.selfcare-")?
        .strip_suffix(".nbbackup")?;
    let n = chrono::NaiveDateTime::parse_from_str(sello, "%Y%m%dT%H%M%SZ").ok()?;
    u64::try_from(n.and_utc().timestamp()).ok()
}

/// La copia cifrada más reciente de la carpeta elegida, en segundos UNIX.
#[must_use]
pub fn ultima(rutas: &Rutas) -> Option<u64> {
    let dir = carpeta(rutas)?;
    automatico::existentes(&dir, APP)
        .last()
        .and_then(|p| p.file_name()?.to_str().and_then(marca_de))
}

fn ahora_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Hace la copia cifrada si toca (o siempre, con `forzar`). Devuelve el nombre del archivo.
///
/// Sin carpeta, sin llave o sin perfil no hace nada y no es un error: es opcional.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede exportar o escribir;
/// [`ScError::BackupInvalid`] si `nb-backup` rechaza la exportación.
pub fn si_toca(db: &BaseDeDatos, rutas: &Rutas, forzar: bool) -> ScResult<Option<String>> {
    if carpeta(rutas).is_some() && llave().is_none() {
        pedir_a_hub();
    }
    let (Some(destino), Some(llave)) = (carpeta(rutas), llave()) else {
        return Ok(None);
    };
    let dias = crate::copia::leer_frecuencia(&*db.conexion()?)?;
    let pol = politica(if forzar && dias == 0 { 7 } else { dias }, destino);
    let ahora = ahora_unix();
    let ultima = if forzar { None } else { ultima(rutas) };
    if !automatico::toca(&pol, ultima, ahora) {
        return Ok(None);
    }
    let hay_perfil: bool = db
        .conexion()?
        .query_row("SELECT count(*) > 0 FROM user_profiles", [], |f| f.get(0))
        .map_err(crate::db::fallo)?;
    if !hay_perfil {
        return Ok(None);
    }
    // La exportación en claro vive solo en la caché privada y se borra pase lo que pase.
    std::fs::create_dir_all(&rutas.cache).map_err(|_| ScError::StorageFailure)?;
    let plano = rutas
        .cache
        .join(format!("nbbackup-{}.sqlite", std::process::id()));
    struct Borrar<'a>(&'a Path);
    impl Drop for Borrar<'_> {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(self.0);
        }
    }
    let _borrar = Borrar(&plano);
    crate::copia::exportar(db, &plano)?;
    let hecho = automatico::ejecutar(&llave, &pol, &plano, ahora, ultima).map_err(|e| {
        tracing::warn!(codigo = ?e, "nb-backup rechazó la copia cifrada");
        ScError::BackupInvalid
    })?;
    Ok(hecho.and_then(|(ruta, _)| ruta.file_name()?.to_str().map(str::to_owned)))
}

/// Estado para Ajustes → NB Hub.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoCopiaCifrada {
    /// La Llave Soberana está en el llavero.
    pub llave: bool,
    /// Solo el nombre de la carpeta elegida: la ruta no cruza el puente.
    pub carpeta: Option<String>,
    /// Última copia cifrada (segundos UNIX).
    #[ts(type = "number | null")]
    pub ultima: Option<u64>,
    pub conservar: u16,
}

#[must_use]
pub fn estado(_db: &BaseDeDatos, rutas: &Rutas) -> EstadoCopiaCifrada {
    let c = carpeta(rutas);
    EstadoCopiaCifrada {
        llave: llave().is_some(),
        carpeta: c
            .as_ref()
            .and_then(|c| c.file_name())
            .map(|n| n.to_string_lossy().into_owned()),
        ultima: ultima(rutas),
        conservar: CONSERVAR,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_frecuencia_de_la_copia_se_traduce_a_la_politica_de_nb_backup() {
        let d = PathBuf::from("/x");
        assert_eq!(politica(0, d.clone()).frecuencia, Frecuencia::Desactivada);
        assert_eq!(politica(1, d.clone()).frecuencia, Frecuencia::Diaria);
        assert_eq!(politica(7, d.clone()).frecuencia, Frecuencia::Semanal);
        assert_eq!(politica(30, d.clone()).frecuencia, Frecuencia::Mensual);
        assert_eq!(politica(7, d).conservar, CONSERVAR);
    }

    #[test]
    fn el_nombre_de_nb_backup_da_la_marca_de_tiempo() {
        let n = automatico::nombre(APP, 1_766_331_000);
        assert_eq!(marca_de(&n), Some(1_766_331_000));
        assert_eq!(marca_de("nb.sound-20261221T153000Z.nbbackup"), None);
        assert_eq!(marca_de("nb.selfcare-ayer.nbbackup"), None);
    }

    #[test]
    fn una_frase_invalida_no_llega_al_llavero() {
        assert_eq!(guardar_llave("no es una frase"), Err(ScError::InvalidInput));
    }

    #[test]
    fn la_carpeta_no_puede_estar_dentro_de_los_datos_y_se_recuerda_fuera_de_la_base() {
        let base = std::env::temp_dir().join(format!("sc-cifrada-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let rutas = Rutas::bajo(&base.join("perfil")).unwrap();
        assert_eq!(
            fijar_carpeta(&rutas, Some(&rutas.datos)),
            Err(ScError::PathNotAllowed)
        );
        let fuera = base.join("copias");
        std::fs::create_dir_all(&fuera).unwrap();
        fijar_carpeta(&rutas, Some(&fuera)).unwrap();
        assert_eq!(carpeta(&rutas), Some(fuera.canonicalize().unwrap()));
        assert_eq!(ultima(&rutas), None);
        std::fs::write(fuera.join(automatico::nombre(APP, 1_766_331_000)), b"x").unwrap();
        assert_eq!(ultima(&rutas), Some(1_766_331_000));
        fijar_carpeta(&rutas, None).unwrap();
        assert_eq!(carpeta(&rutas), None);
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn la_copia_cifrada_se_abre_con_la_misma_llave_que_nb_hub() {
        // El flujo completo sin llavero: exportar, cifrar con la política y verificar.
        let base = std::env::temp_dir().join(format!("sc-cifrada-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let db = crate::perfil::pruebas::base_con_perfil();
        let plano = base.join("plano.sqlite");
        crate::copia::exportar(&db, &plano).unwrap();
        let frase = SovereignKey::generate(12).unwrap();
        // NB SelfCare cifra con su clave de app; NB Hub la abre con la frase.
        let clave = clave_desde(&frase.reveal()).unwrap();
        assert_eq!(
            clave_desde(&clave.to_hex().to_ascii_uppercase())
                .unwrap()
                .to_hex(),
            clave.to_hex()
        );
        assert!(clave_desde("no es una llave").is_err());
        let llave = clave.llave();
        let pol = politica(7, base.join("destino"));
        let (ruta, m) = automatico::ejecutar(&llave, &pol, &plano, 1_766_331_000, None)
            .unwrap()
            .unwrap();
        assert_eq!(m.app, APP);
        assert_eq!(
            nb_suite::nb_backup::verify(&frase, &ruta).unwrap().sha256,
            m.sha256
        );
        assert!(
            automatico::ejecutar(&llave, &pol, &plano, 1_766_331_001, Some(1_766_331_000))
                .unwrap()
                .is_none()
        );
        std::fs::remove_dir_all(base).unwrap();
    }
}
