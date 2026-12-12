//! ADR-015: SelfCare conserva validación y transacción; la base coordina revisiones.

use nb_capability::{Commit, OwnedResource, OwnerError, StateOwner, StoredSnapshot};
use nb_protocol::capability::{ChangeResult, Epoch, ResourceError, Revision, Sequence, Snapshot};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    copia,
    db::{self, BaseDeDatos},
    error::{ScError, ScResult},
};

pub type RecursoFrecuencia = OwnedResource<Propietario>;

pub struct Propietario {
    db: BaseDeDatos,
}

impl Propietario {
    pub fn nuevo(db: BaseDeDatos) -> Self {
        Self { db }
    }
}

fn leer(conn: &rusqlite::Connection) -> ScResult<StoredSnapshot<u32>> {
    let sequence: i64 = conn
        .query_row(
            "SELECT secuencia FROM esc_revision_de_recursos WHERE recurso='copia_frecuencia'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| ScError::StorageFailure)?;
    Ok(StoredSnapshot {
        sequence: Sequence::try_from(u64::try_from(sequence).map_err(|_| ScError::StorageFailure)?)
            .map_err(|_| ScError::StorageFailure)?,
        value: copia::leer_frecuencia(conn)?,
    })
}

fn almacenamiento(_: ScError) -> OwnerError {
    OwnerError::Persistence
}

impl StateOwner for Propietario {
    type Value = u32;
    type Command = u32;

    fn read(&mut self) -> Result<StoredSnapshot<u32>, OwnerError> {
        let mut conn = self.db.conexion().map_err(almacenamiento)?;
        let tx = db::lectura_coherente(&mut conn).map_err(almacenamiento)?;
        leer(&tx).map_err(almacenamiento)
    }

    fn compare_and_set(
        &mut self,
        expected: Sequence,
        dias: u32,
    ) -> Result<Commit<u32>, OwnerError> {
        if !copia::FRECUENCIAS.contains(&dias) {
            return Err(OwnerError::InvalidInput);
        }
        let mut conn = self.db.conexion().map_err(almacenamiento)?;
        let tx = db::transaccion_de_escritura(&mut conn).map_err(almacenamiento)?;
        let actual = leer(&tx).map_err(almacenamiento)?;
        if actual.sequence != expected {
            return Ok(Commit::Conflict(actual));
        }
        if actual.value == dias {
            return Ok(Commit::Unchanged(actual));
        }
        let siguiente = expected
            .checked_next()
            .ok_or(OwnerError::RevisionExhausted)?;
        copia::fijar_frecuencia_en(&tx, dias).map_err(almacenamiento)?;
        tx.execute(
            "UPDATE esc_revision_de_recursos SET secuencia=?1 WHERE recurso='copia_frecuencia'",
            [i64::try_from(siguiente.get()).map_err(|_| OwnerError::RevisionExhausted)?],
        )
        .map_err(|_| OwnerError::Persistence)?;
        tx.commit().map_err(|_| OwnerError::ResultUnknown)?;
        Ok(Commit::Applied(StoredSnapshot {
            sequence: siguiente,
            value: dias,
        }))
    }
}

/// Solo se construye tras abrir/migrar la base y aplicar una restauración pendiente.
pub fn nuevo(db: &BaseDeDatos) -> ScResult<RecursoFrecuencia> {
    let installation: String = db
        .conexion()?
        .query_row(
            "SELECT valor FROM instalacion WHERE clave='id_instalacion'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| ScError::StorageFailure)?;
    let key = crate::capacidades_compartidas::Adaptador::FrecuenciaCopia.clave(installation)?;
    OwnedResource::new(key, Propietario::nuevo(db.clone())).map_err(error_recurso)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct RevisionCopia {
    pub epoch: String,
    #[ts(type = "number")]
    pub sequence: u64,
}

impl TryFrom<RevisionCopia> for Revision {
    type Error = ScError;
    fn try_from(value: RevisionCopia) -> ScResult<Self> {
        Ok(Self {
            epoch: Epoch::try_from(value.epoch).map_err(|_| ScError::InvalidInput)?,
            sequence: Sequence::try_from(value.sequence).map_err(|_| ScError::InvalidInput)?,
        })
    }
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct FrecuenciaCopia {
    pub cada_dias: u32,
    pub revision: RevisionCopia,
}

impl From<&Snapshot<u32>> for FrecuenciaCopia {
    fn from(snapshot: &Snapshot<u32>) -> Self {
        Self {
            cada_dias: snapshot.value,
            revision: RevisionCopia {
                epoch: String::from(snapshot.revision.epoch.clone()),
                sequence: snapshot.revision.sequence.get(),
            },
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(tag = "resultado", content = "frecuencia", rename_all = "camelCase")]
pub enum CambioFrecuenciaCopia {
    Aplicado(FrecuenciaCopia),
    SinCambios(FrecuenciaCopia),
    Conflicto(FrecuenciaCopia),
}

pub fn consultar(recurso: &RecursoFrecuencia) -> ScResult<FrecuenciaCopia> {
    recurso
        .read()
        .map(|snapshot| FrecuenciaCopia::from(snapshot.as_ref()))
        .map_err(error_recurso)
}

pub fn cambiar(
    recurso: &RecursoFrecuencia,
    revision: RevisionCopia,
    dias: u32,
) -> ScResult<CambioFrecuenciaCopia> {
    match recurso
        .compare_and_set(&Revision::try_from(revision)?, dias)
        .map_err(error_recurso)?
    {
        ChangeResult::Applied(s) => Ok(CambioFrecuenciaCopia::Aplicado(FrecuenciaCopia::from(&s))),
        ChangeResult::Unchanged(s) => {
            Ok(CambioFrecuenciaCopia::SinCambios(FrecuenciaCopia::from(&s)))
        }
        ChangeResult::Conflict(s) => {
            Ok(CambioFrecuenciaCopia::Conflicto(FrecuenciaCopia::from(&s)))
        }
    }
}

pub fn error_propietario(error: OwnerError) -> ScError {
    error_recurso(ResourceError::from(error))
}

pub fn error_recurso(error: ResourceError) -> ScError {
    match error {
        ResourceError::InvalidInput => ScError::InvalidInput,
        ResourceError::Persistence | ResourceError::ResultUnknown => ScError::StorageFailure,
        ResourceError::Unavailable | ResourceError::EntropyUnavailable => {
            ScError::ComponentUnavailable
        }
        _ => ScError::Internal,
    }
}

/// El recurso publica después del commit; el listener también recibe cambios del enlace local.
pub fn escuchar(app: tauri::AppHandle, recurso: RecursoFrecuencia) {
    tauri::async_runtime::spawn(async move {
        use tauri::Emitter;
        let observation = tauri::async_runtime::spawn_blocking(move || recurso.subscribe()).await;
        let Ok(Ok((initial, mut changes))) = observation else {
            return;
        };
        let _ = app.emit(
            "copia:frecuencia",
            Some(FrecuenciaCopia::from(initial.as_ref())),
        );
        while let Ok(event) = changes.next().await {
            let value = match event {
                nb_capability::ResourceEvent::Confirmed(snapshot) => {
                    Some(FrecuenciaCopia::from(snapshot.as_ref()))
                }
                nb_capability::ResourceEvent::Unavailable(_) => None,
            };
            let _ = app.emit("copia:frecuencia", value);
        }
    });
}

/// Se activa solo por el supervisor de desarrollo; stdout conserva sus registros normales.
pub fn iniciar_enlace_si_se_pidio(
    recurso: RecursoFrecuencia,
    bloqueo: Option<tokio::sync::watch::Receiver<bool>>,
) {
    if !std::env::args_os().any(|arg| arg == "--nb-hub") {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("enlace-hub".into())
        .spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            if runtime
                .block_on(servir_heredado(recurso, tokio::io::stdin(), bloqueo))
                .is_err()
            {
                tracing::warn!("el enlace local del Hub terminó sin completarse");
            }
            runtime.shutdown_background();
        });
}

async fn servir_heredado<R: tokio::io::AsyncRead + Unpin>(
    recurso: RecursoFrecuencia,
    supervisor: R,
    bloqueo: Option<tokio::sync::watch::Receiver<bool>>,
) -> Result<(), nb_capability::port::PortError> {
    if let Some(bloqueo) = bloqueo {
        if *bloqueo.borrow() {
            return Ok(());
        }
        nb_capability::port::serve_revocable(recurso, supervisor, bloqueo).await
    } else {
        nb_capability::port::serve(recurso, supervisor).await
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Canal local real (Unix o Named Pipe), con la misma autoridad SQLite que la interfaz.
    async fn conectar(
        recurso: RecursoFrecuencia,
    ) -> (
        nb_capability::port::Client,
        tokio::io::DuplexStream,
        tokio::task::JoinHandle<Result<(), nb_capability::port::PortError>>,
    ) {
        use nb_capability::port::{Bootstrap, Client};
        use nb_protocol::{frame::write_frame, local};
        let session = local::new_session().unwrap();
        let credential = local::new_credential().unwrap();
        let (mut padre, supervisor) = tokio::io::duplex(4096);
        write_frame(
            &mut padre,
            &Bootstrap {
                session: session.clone(),
                credential: credential.clone(),
            },
        )
        .await
        .unwrap();
        let tarea = tokio::spawn(servir_heredado(recurso, supervisor, None));
        let (cliente, _) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            loop {
                if let Ok(c) =
                    Client::connect(&session, credential.clone(), std::process::id()).await
                {
                    break c;
                }
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        (cliente, padre, tarea)
    }

    #[tokio::test]
    async fn canal_bidireccional_confirma_push_conflicto_y_reconexion_sin_eco() {
        use nb_capability::port::Reply;
        use nb_capability::ResourceEvent;
        use serde_json::json;
        use tokio::time::{timeout, Duration};
        let db = BaseDeDatos::en_memoria().unwrap();
        let recurso = nuevo(&db).unwrap();
        let inicial = recurso.read().unwrap();
        let (mut cliente, padre, tarea) = conectar(recurso.clone()).await;
        let (_, mut eventos) = recurso.subscribe().unwrap();
        assert!(matches!(
            cliente
                .change(inicial.revision.clone(), json!(1))
                .await
                .unwrap(),
            Reply::Change(ChangeResult::Applied(_))
        ));
        let ResourceEvent::Confirmed(remoto) = timeout(Duration::from_secs(2), eventos.next())
            .await
            .unwrap()
            .unwrap()
        else {
            panic!("confirmación esperada")
        };
        assert_eq!(remoto.value, 1);
        assert_eq!(remoto.revision.sequence.get(), 1);
        assert_eq!(consultar(&recurso).unwrap().cada_dias, 1);
        assert!(matches!(
            cliente
                .change(inicial.revision.clone(), json!(7))
                .await
                .unwrap(),
            Reply::Change(ChangeResult::Conflict(_))
        ));
        let observacion = cliente.observe(remoto.revision.clone(), 1000);
        let cambio_nativo = async {
            tokio::task::yield_now().await;
            cambiar(
                &recurso,
                FrecuenciaCopia::from(remoto.as_ref()).revision,
                30,
            )
            .unwrap();
        };
        let (respuesta, ()) = tokio::join!(observacion, cambio_nativo);
        assert!(
            matches!(respuesta.unwrap(), Reply::Snapshot(s) if s.value == json!(30) && s.revision.sequence.get() == 2)
        );
        assert!(matches!(
            cliente
                .change(recurso.read().unwrap().revision.clone(), json!(30))
                .await
                .unwrap(),
            Reply::Change(ChangeResult::Unchanged(_))
        ));
        assert_eq!(recurso.read().unwrap().revision.sequence.get(), 2);
        drop(padre);
        timeout(Duration::from_secs(3), tarea)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(cliente.read().await.is_err());
        // SelfCare sigue siendo autónomo mientras el daemon está caído.
        cambiar(&recurso, consultar(&recurso).unwrap().revision, 7).unwrap();
        let (mut nuevo_cliente, nuevo_padre, nueva_tarea) = conectar(recurso.clone()).await;
        assert!(
            matches!(nuevo_cliente.read().await.unwrap(), Reply::Snapshot(s) if s.value == json!(7) && s.revision.sequence.get() == 3)
        );
        assert!(matches!(
            nuevo_cliente
                .change(inicial.revision.clone(), json!(1))
                .await
                .unwrap(),
            Reply::Change(ChangeResult::Conflict(_))
        ));
        drop(nuevo_padre);
        timeout(Duration::from_secs(3), nueva_tarea)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
    }

    #[tokio::test]
    async fn activar_permisos_persistentes_retira_el_puerto_heredado_y_sus_clientes() {
        use nb_capability::port::{Bootstrap, Client};
        use nb_protocol::{frame::write_frame, local};
        use std::time::Duration;
        use tokio::time::{sleep, timeout};
        let db = BaseDeDatos::en_memoria().unwrap();
        let resource = nuevo(&db).unwrap();
        let before = resource.read().unwrap();
        let session = local::new_session().unwrap();
        let credential = local::new_credential().unwrap();
        let (mut parent, supervisor) = tokio::io::duplex(4096);
        write_frame(
            &mut parent,
            &Bootstrap {
                session: session.clone(),
                credential: credential.clone(),
            },
        )
        .await
        .unwrap();
        let (block, blocked) = tokio::sync::watch::channel(false);
        let task = tokio::spawn(servir_heredado(resource.clone(), supervisor, Some(blocked)));
        let (mut client, _) = timeout(Duration::from_secs(3), async {
            loop {
                if let Ok(client) =
                    Client::connect(&session, credential.clone(), std::process::id()).await
                {
                    break client;
                }
                sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        block.send_replace(true);
        timeout(Duration::from_secs(2), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(client.read().await.is_err());
        assert!(Client::connect(&session, credential, std::process::id())
            .await
            .is_err());
        assert_eq!(resource.read().unwrap().value, before.value);
        assert_eq!(resource.read().unwrap().revision, before.revision);
    }

    #[tokio::test]
    async fn renovar_el_enlace_no_escribe_y_desconectarlo_conserva_el_control_nativo() {
        use nb_capability::port::{Bootstrap, Client, Control, Reply};
        use nb_protocol::{frame::write_frame, local};
        use std::time::Duration;
        use tokio::time::{sleep, timeout};

        let db = BaseDeDatos::en_memoria().unwrap();
        let recurso = nuevo(&db).unwrap();
        let antes = consultar(&recurso).unwrap();
        let session = local::new_session().unwrap();
        let credential = local::new_credential().unwrap();
        let (mut parent, supervisor) = tokio::io::duplex(4096);
        write_frame(
            &mut parent,
            &Bootstrap {
                session: session.clone(),
                credential: credential.clone(),
            },
        )
        .await
        .unwrap();
        let task = tokio::spawn(nb_capability::port::serve(recurso.clone(), supervisor));
        let (mut client, _, renewable) = timeout(Duration::from_secs(3), async {
            loop {
                if let Ok(connection) =
                    Client::connect_with_renewal(&session, credential.clone(), std::process::id())
                        .await
                {
                    break connection;
                }
                sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        assert!(renewable);
        write_frame(&mut parent, &Control::Renew).await.unwrap();
        assert!(
            matches!(client.read().await.unwrap(), Reply::Snapshot(s) if s.revision == recurso.read().unwrap().revision)
        );
        let despues = consultar(&recurso).unwrap();
        assert_eq!(despues.revision.epoch, antes.revision.epoch);
        assert_eq!(despues.revision.sequence, antes.revision.sequence);
        drop(parent);
        timeout(Duration::from_secs(2), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(client.read().await.is_err());
        cambiar(&recurso, antes.revision, 1).unwrap();
        assert_eq!(consultar(&recurso).unwrap().cada_dias, 1);
    }

    #[test]
    fn dos_controles_no_sobrescriben_una_revision_antigua() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let recurso = nuevo(&db).unwrap();
        let inicial = consultar(&recurso).unwrap();
        let CambioFrecuenciaCopia::Aplicado(actual) =
            cambiar(&recurso, inicial.revision.clone(), 1).unwrap()
        else {
            panic!("cambio esperado")
        };
        assert_eq!(actual.cada_dias, 1);
        assert_eq!(actual.revision.sequence, 1);
        assert!(
            matches!(cambiar(&recurso, inicial.revision, 7).unwrap(), CambioFrecuenciaCopia::Conflicto(s) if s.cada_dias == 1)
        );
        assert!(
            matches!(cambiar(&recurso, actual.revision.clone(), 1).unwrap(), CambioFrecuenciaCopia::SinCambios(s) if s.revision.sequence == 1)
        );
        assert!(matches!(
            cambiar(&recurso, actual.revision, 3),
            Err(ScError::InvalidInput)
        ));
        assert_eq!(consultar(&recurso).unwrap().revision.sequence, 1);
    }

    #[test]
    fn una_revision_que_no_puede_guardarse_revierte_la_preferencia() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let recurso = nuevo(&db).unwrap();
        let antes = consultar(&recurso).unwrap();
        let mut conn = db.conexion().unwrap();
        let tx = db::transaccion_de_escritura(&mut conn).unwrap();
        tx.execute_batch("CREATE TRIGGER impedir_revision BEFORE UPDATE ON esc_revision_de_recursos BEGIN SELECT RAISE(ABORT, 'fallo de prueba'); END;").unwrap();
        tx.commit().unwrap();
        assert!(matches!(
            cambiar(&recurso, antes.revision, 1),
            Err(ScError::StorageFailure)
        ));
        let despues = consultar(&recurso).unwrap();
        assert_eq!(despues.cada_dias, antes.cada_dias);
        assert_eq!(despues.revision.sequence, 0);
    }

    #[tokio::test]
    async fn un_cambio_nativo_publica_la_misma_revision_que_el_enlace() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let recurso = nuevo(&db).unwrap();
        let (inicial, mut observador) = recurso.subscribe().unwrap();
        cambiar(
            &recurso,
            FrecuenciaCopia::from(inicial.as_ref()).revision,
            30,
        )
        .unwrap();
        let nb_capability::ResourceEvent::Confirmed(actual) = observador.next().await.unwrap()
        else {
            panic!("confirmacion esperada")
        };
        assert_eq!(actual.value, 30);
        assert_eq!(actual.revision.sequence.get(), 1);
        assert_eq!(recurso.read().unwrap().revision, actual.revision);
    }
}
