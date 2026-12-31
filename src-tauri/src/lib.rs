//! Runtime de NB SelfCare.
//!
//! Contratos: docs/adr/README.md. Cada dominio vive en su módulo, y los comandos
//! del puente están en [`comandos`]: ninguno es síncrono, porque en Tauri un
//! comando sin `async` corre en el hilo de la ventana y la congela mientras dura
//! (lo vigila `scripts/check-comandos.mjs`).

pub mod anio;
pub mod autorizacion_hub;
pub mod avisos;
pub mod ayuno;
pub mod bandeja;
pub mod capacidades_compartidas;
pub mod carpeta;
pub mod causas;
pub mod cocina;
pub mod comandos;
pub mod comida;
pub mod copia;
pub mod copia_cifrada;
pub mod cortafuegos;
pub mod cuerpo;
pub mod cuidado;
pub mod db;
pub mod diario;
pub mod enlace_hub;
pub mod error;
pub mod evolucion;
pub mod fechas;
pub mod formulas;
mod frase;
pub mod frecuencia_compartida;
pub mod geometria;
pub mod hitos;
pub mod hoy;
pub mod hub;
pub mod idioma;
pub mod importador;
pub mod net;
pub mod nibi;
pub mod paridad;
pub mod paths;
pub mod pdf;
pub mod perfil;
pub mod planificador;
pub mod precios_capital;
pub mod preferencias;
pub mod puentes;
pub mod recetas;
pub mod rutinas;
pub mod sincronizacion;
pub mod suite;
pub mod telemetry;
pub mod texto;
pub mod ventana;
pub mod vigia_hub;

use std::sync::{Arc, Mutex};

use crate::db::BaseDeDatos;
use crate::net::Red;
use crate::paths::Rutas;

/// Estado compartido del runtime.
pub struct Estado {
    pub rutas: Rutas,
    pub red: Arc<Red>,
    pub db: BaseDeDatos,
    pub avisos: avisos::Servicio,
    /// La copia elegida para restaurar: la ruta se queda en el proceso y no
    /// cruza el puente (ADR-004).
    pub copia_elegida: Mutex<Option<std::path::PathBuf>>,
    /// El lote leído por el importador, a la espera de confirmación. Como la
    /// copia elegida, la ruta del archivo nunca cruza el puente.
    pub importacion: Mutex<Option<importador::Lote>>,
    /// Conexión local con SelfCare Mobile (ADR-014).
    pub enlace: Arc<sincronizacion::enlace::Enlace>,
    /// Enlace local con NB Hub y sus permisos (ADR-015). Sin Hub la
    /// aplicación funciona igual: solo deja de anunciarse.
    pub enlace_hub: Arc<enlace_hub::Servicio>,
    /// La frecuencia de la copia automática, el único recurso que se comparte.
    pub frecuencia_copia: Option<frecuencia_compartida::RecursoFrecuencia>,
}

/// Muestra un aviso del sistema. Si el escritorio no tiene servicio de
/// notificaciones, queda en el registro sin contenido.
fn notificar(app: &tauri::AppHandle, titulo: &str, cuerpo: &str) {
    use tauri_plugin_notification::NotificationExt;
    if app
        .notification()
        .builder()
        .title(titulo)
        .body(cuerpo)
        .show()
        .is_err()
    {
        tracing::info!("el sistema no mostró el aviso");
    }
}

/// Arranca la aplicación.
///
/// Sin carpeta de datos o sin base no hay nada que mostrar: en vez de cerrarse sin
/// decir nada, enseña un diálogo con el código del fallo y sale.
///
/// # Panics
///
/// Si Tauri no consigue crear la ventana.
pub fn run() {
    let contexto = tauri::generate_context!();
    let rutas = match Rutas::resolver() {
        Ok(rutas) => rutas,
        Err(error) => return avisar_de_que_no_se_pudo_abrir(contexto, error.code()),
    };
    let registro = telemetry::init(&rutas.registros);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "arranca NB SelfCare");
    match BaseDeDatos::abrir(&rutas.base_de_datos()) {
        Ok(db) => arrancar(contexto, rutas, db, registro),
        Err(error) => {
            tracing::error!(codigo = error.code(), "no se pudo abrir la base de datos");
            avisar_de_que_no_se_pudo_abrir(contexto, error.code());
        }
    }
}

/// Solo el diálogo de error, sin interfaz: la ventana de la configuración nace
/// oculta y así se queda.
fn avisar_de_que_no_se_pudo_abrir(contexto: tauri::Context<tauri::Wry>, codigo: &'static str) {
    // Sin base no hay preferencia de idioma: vale la de la sesión.
    let (titulo, mensaje) = textos_del_fallo_de_arranque(idioma::de_la_sesion(), codigo);
    let resultado = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            use tauri_plugin_dialog::{DialogExt as _, MessageDialogKind};
            // El diálogo que espera respuesta no puede ir en el hilo principal: es el
            // del bucle de eventos, y sin él el diálogo nunca se pinta.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                handle
                    .dialog()
                    .message(mensaje)
                    .title(titulo)
                    .kind(MessageDialogKind::Error)
                    .blocking_show();
                handle.exit(1);
            });
            Ok(())
        })
        .run(contexto);
    if resultado.is_err() {
        // Ni siquiera hay ventana para el diálogo: queda la salida de error.
        eprintln!("NB SelfCare no pudo abrir sus datos: {codigo}");
    }
}

/// Título y cuerpo del diálogo de error de arranque en cada idioma.
fn textos_del_fallo_de_arranque(idioma: idioma::Idioma, codigo: &str) -> (&'static str, String) {
    match idioma {
        idioma::Idioma::Es => (
            "No se pudo abrir NB SelfCare",
            format!(
                "NB SelfCare no ha podido abrir tus datos.\n\nMotivo: {codigo}\n\n\
                 No se ha borrado nada: tus registros siguen donde estaban. Si el \
                 problema continúa, guarda este código y escribe a soporte."
            ),
        ),
        idioma::Idioma::En => (
            "NB SelfCare could not open",
            format!(
                "NB SelfCare could not open your data.\n\nReason: {codigo}\n\n\
                 Nothing was deleted: your records are still where they were. If the \
                 problem continues, keep this code and contact support."
            ),
        ),
        idioma::Idioma::Pt => (
            "Não foi possível abrir o NB SelfCare",
            format!(
                "O NB SelfCare não conseguiu abrir seus dados.\n\nMotivo: {codigo}\n\n\
                 Nada foi apagado: seus registros continuam onde estavam. Se o problema \
                 continuar, guarde este código e fale com o suporte."
            ),
        ),
    }
}

/// El arranque normal, con la carpeta de datos y la base ya abiertas.
#[allow(clippy::too_many_lines)]
fn arrancar(
    contexto: tauri::Context<tauri::Wry>,
    rutas: Rutas,
    db: BaseDeDatos,
    _registro: telemetry::TelemetryGuard,
) {
    // Antes de crear la bandeja o sembrar nada: lo que el runtime nombra sale ya
    // en el idioma de la interfaz.
    if let Err(error) = preferencias::cargar_idioma(&db) {
        tracing::warn!(
            codigo = error.code(),
            "no se pudo leer el idioma; queda el de fábrica"
        );
    }
    if let Err(error) = comida::sembrar(&db) {
        tracing::error!(
            codigo = error.code(),
            "no se pudo sembrar el catálogo de alimentos"
        );
    }
    let frecuencia_copia = match frecuencia_compartida::nuevo(&db) {
        Ok(recurso) => Some(recurso),
        Err(error) => {
            tracing::warn!(
                codigo = error.code(),
                "la frecuencia compartida no está disponible"
            );
            None
        }
    };
    let servicio_hub = enlace_hub::Servicio::nuevo();
    if let Some(recurso) = &frecuencia_copia {
        match servicio_hub
            .preparar(&rutas, recurso)
            .and_then(|()| servicio_hub.bloqueo_heredado())
        {
            Ok(bloqueo) => {
                frecuencia_compartida::iniciar_enlace_si_se_pidio(recurso.clone(), bloqueo);
            }
            Err(error) => tracing::warn!(
                codigo = error.code(),
                "la política local impide el enlace heredado"
            ),
        }
    }
    let frecuencia_para_ventana = frecuencia_copia.clone();
    let hub_setup = Arc::clone(&servicio_hub);
    let rutas_hub = rutas.clone();
    let rutas_geometria = rutas.datos.clone();
    let rutas_cierre = rutas.datos.clone();
    let red = Arc::new(Red::new(preferencias::politica(&db)));
    let servicio_avisos = avisos::Servicio::default();
    let estado = Estado {
        rutas: rutas.clone(),
        red,
        db: db.clone(),
        avisos: servicio_avisos.clone(),
        copia_elegida: Mutex::new(None),
        importacion: Mutex::new(None),
        enlace: Arc::new(sincronizacion::enlace::Enlace::default()),
        enlace_hub: Arc::clone(&servicio_hub),
        frecuencia_copia,
    };

    let constructor = tauri::Builder::default();
    // Primero: abrir la aplicación otra vez trae al frente la que ya está. Con un
    // perfil de prueba aislado (`NB_SELFCARE_TEST_DIR`) no se participa: la copia
    // de prueba no debe cederle el control a la sesión real del usuario.
    let constructor = if std::env::var_os(paths::TEST_DIR_ENV).is_some() {
        constructor
    } else {
        constructor.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            bandeja::mostrar(app)
        }))
    };
    let aplicacion = constructor
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--en-segundo-plano"]),
        ))
        .plugin(net::plugin_de_actualizaciones())
        .manage(estado)
        .setup(move |app| {
            vigia_hub::iniciar(paths::TEST_DIR_ENV);
            {
                use tauri::Manager;
                // La ventana vuelve como se dejó, encajada en los monitores de ahora.
                if let Some(principal) = app.get_webview_window("main") {
                    geometria::restaurar(&principal, &rutas_geometria);
                }
                app.manage(geometria::Ultima::default());
            }
            if let Some(recurso) = frecuencia_para_ventana {
                hub_setup.iniciar(app.handle().clone(), rutas_hub, recurso.clone());
                frecuencia_compartida::escuchar(app.handle().clone(), recurso);
            }
            crate::ventana::programar_red_de_seguridad(app.handle().clone());
            bandeja::poner(app.handle(), servicio_avisos.clone());
            // Abierta al iniciar sesión: se queda en la bandeja sin ventana.
            if std::env::args().any(|a| a == "--en-segundo-plano") {
                crate::ventana::no_mostrar_al_arrancar();
            }
            let app_avisos = app.handle().clone();
            servicio_avisos.arrancar(db.clone(), move |aviso, titulo, cuerpo| {
                use tauri::Emitter;
                notificar(&app_avisos, &titulo, &cuerpo);
                let _ = app_avisos.emit("avisos:aviso", aviso);
            });
            // El enlace con el teléfono se reabre solo si la persona ya lo permitió.
            {
                use tauri::Manager;
                let app_enlace = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let e = app_enlace.state::<Estado>();
                    let _ = comandos::abrir_enlace(&app_enlace, &e).await;
                });
            }
            // NB Hub 1.1: tablero, Spotlight y Agenda de Vida por el buzón de `nb-suite`.
            crate::puentes::anunciar_presencia();
            crate::suite::iniciar(app.handle().clone(), db.clone(), rutas.clone());
            let (d, r) = (db.clone(), rutas.clone());
            let _ = std::thread::Builder::new()
                .name("copia-automatica".into())
                .spawn(move || {
                    // Al abrir, la aplicación ya lee: la copia espera a que eso pase.
                    std::thread::sleep(std::time::Duration::from_secs(90));
                    loop {
                        if let Err(error) = copia::automatica_si_toca(&d, &r) {
                            tracing::warn!(
                                codigo = error.code(),
                                "no se pudo hacer la copia automática"
                            );
                        }
                        if let Err(error) = copia_cifrada::si_toca(&d, &r, false) {
                            tracing::warn!(
                                codigo = error.code(),
                                "no se pudo hacer la copia cifrada"
                            );
                        }
                        std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
                    }
                });
            Ok(())
        })
        // Con "Seguir en la bandeja", cerrar la ventana la esconde: los avisos
        // siguen llegando. Si no, cerrar es salir.
        .on_window_event(move |ventana, evento| {
            use tauri::Manager;
            if ventana.label() != "main" {
                return;
            }
            if matches!(
                evento,
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_)
            ) {
                let app = ventana.app_handle();
                let (Some(principal), Some(ultima)) = (
                    app.get_webview_window("main"),
                    app.try_state::<geometria::Ultima>(),
                ) else {
                    return;
                };
                // Escondida o minimizada, lo que se lee no es su sitio de verdad.
                if !principal.is_visible().unwrap_or(false)
                    || principal.is_minimized().unwrap_or(false)
                {
                    return;
                }
                if let (Some(ahora), Ok(mut guardada)) =
                    (geometria::observar(&principal), ultima.0.lock())
                {
                    *guardada = Some(geometria::combinar(*guardada, ahora));
                }
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = evento {
                if let Some(g) = ventana
                    .app_handle()
                    .try_state::<geometria::Ultima>()
                    .and_then(|u| u.0.lock().ok().and_then(|g| *g))
                {
                    geometria::guardar(&rutas_cierre, &g);
                }
                let seguir = ventana
                    .app_handle()
                    .try_state::<Estado>()
                    .and_then(|e| preferencias::avisos(&e.db).ok())
                    .is_some_and(|a| a.seguir_en_bandeja);
                if seguir && ventana.app_handle().tray_by_id("nb-selfcare").is_some() {
                    api.prevent_close();
                    let _ = ventana.hide();
                } else {
                    ventana.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            comandos::salud,
            comandos::registrar_ventana_no_visible,
            comandos::arranque_en_segundo_plano,
            comandos::apariencia,
            comandos::guardar_preferencia,
            comandos::avisos_ajustes,
            comandos::guardar_avisos,
            comandos::avisos_posponer,
            comandos::politica_red,
            comandos::cambiar_politica_red,
            comandos::inicio_con_sistema,
            comandos::actualizacion_buscar,
            comandos::actualizacion_instalar,
            comandos::hoy,
            comandos::perfil_bienvenida,
            comandos::perfil_cambiar,
            comandos::comida_dia,
            comandos::comida_buscar,
            comandos::comida_alimento,
            comandos::comida_registrar,
            comandos::comida_proponer,
            comandos::comida_registrar_frase,
            comandos::comida_repetir_ayer,
            comandos::comida_borrar,
            comandos::comida_favorito,
            comandos::comida_crear,
            comandos::comida_beber,
            comandos::comida_borrar_vaso,
            comandos::comida_combos,
            comandos::comida_guardar_combo,
            comandos::comida_registrar_combo,
            comandos::comida_borrar_combo,
            comandos::comida_codigo,
            comandos::comida_buscar_en_linea,
            comandos::cuerpo_resumen,
            comandos::cuerpo_pesar,
            comandos::cuerpo_parece_de_otra_persona,
            comandos::cuerpo_cinta,
            comandos::cuerpo_borrar,
            comandos::cuerpo_entrenar,
            comandos::cuerpo_borrar_entreno,
            comandos::cuerpo_calibrar,
            comandos::ayuno_estado,
            comandos::ayuno_comprobar,
            comandos::ayuno_empezar,
            comandos::ayuno_terminar,
            comandos::ayuno_ajustar,
            comandos::ayuno_borrar,
            comandos::cuidado_resumen,
            comandos::tratamiento_guardar,
            comandos::tratamiento_estado,
            comandos::tratamiento_reponer,
            comandos::toma_marcar,
            comandos::habito_crear,
            comandos::habito_quitar,
            comandos::habito_marcar,
            comandos::sesion_completar,
            comandos::vital_medir,
            comandos::sintoma_registrar,
            comandos::chequeo_hecho,
            comandos::chequeo_ajustar,
            comandos::sustancia_consumir,
            comandos::sustancia_borrar,
            comandos::libre_crear,
            comandos::libre_editar,
            comandos::libre_ganas,
            comandos::libre_reiniciar,
            comandos::libre_celebrar,
            comandos::libre_quitar,
            comandos::bienestar_guardar,
            comandos::diario_entradas,
            comandos::diario_escribir,
            comandos::diario_borrar,
            comandos::diario_sugerir,
            comandos::noche_anotar,
            comandos::cafeina_tomar,
            comandos::ciclo,
            comandos::ciclo_empezar,
            comandos::hub_estado,
            comandos::hub_responder,
            comandos::hub_revocar,
            comandos::hub_permitir_solicitudes,
            comandos::copia_frecuencia,
            comandos::copia_frecuencia_estado,
            comandos::copia_exportar,
            comandos::copia_elegir,
            comandos::copia_restaurar,
            comandos::recetas,
            comandos::receta_crear,
            comandos::receta_registrar,
            comandos::receta_borrar,
            comandos::anio,
            comandos::anio_guardar_imagen,
            comandos::evolucion,
            comandos::historial,
            comandos::historial_borrar,
            comandos::red_permisos,
            comandos::red_permitir,
            comandos::enlace_estado,
            comandos::enlace_activar,
            comandos::enlace_invitar,
            comandos::enlace_revocar,
            comandos::sincronizacion_conflictos,
            comandos::sincronizacion_resolver,
            comandos::cocina_recetas,
            comandos::cocina_receta,
            comandos::cocina_ingredientes,
            comandos::cocina_despensa,
            comandos::cocina_registrar,
            comandos::cocina_menu,
            comandos::cocina_ayudante,
            comandos::cocina_banco,
            comandos::plan_semana,
            comandos::plan_poner,
            comandos::plan_quitar,
            comandos::plan_rellenar,
            comandos::compra_lista,
            comandos::compra_precio,
            comandos::compra_marcar,
            comandos::compra_exportar,
            comandos::suite_estado,
            comandos::suite_puente,
            comandos::copia_cifrada_desde_hub,
            comandos::copia_cifrada_llave,
            comandos::copia_cifrada_olvidar,
            comandos::copia_cifrada_carpeta,
            comandos::copia_cifrada_ahora,
            comandos::ejercicios,
            comandos::rutinas,
            comandos::rutina_analizar,
            comandos::rutina_guardar,
            comandos::rutina_borrar,
            comandos::rutina_al_movil,
            comandos::rutina_exportar,
            comandos::carpeta,
            comandos::analitica_anotar,
            comandos::analitica_borrar,
            comandos::pregunta_anotar,
            comandos::pregunta_estado,
            comandos::consulta_pdf,
            comandos::causas,
            comandos::causas_simular,
            comandos::resumen_pdf,
            comandos::importar_elegir,
            comandos::importar_confirmar,
            comandos::importar_descartar,
            comandos::composicion_guardar,
            comandos::composiciones,
            comandos::digestion_anotar,
            comandos::digestiones,
            comandos::digestion_borrar,
            comandos::diario_foto_poner,
            comandos::diario_foto,
            comandos::diario_foto_quitar,
            comandos::perfil_foto_poner,
            comandos::perfil_foto,
            comandos::protocolo,
            comandos::protocolo_guardar,
        ])
        .build(contexto)
        .expect("no se pudo arrancar la ventana de NB SelfCare");

    aplicacion.run(|app, evento| {
        if let tauri::RunEvent::Exit = evento {
            use tauri::Manager;
            if let Some(e) = app.try_state::<Estado>() {
                e.enlace_hub.detener();
            }
        }
    });
    servicio_hub.unir();
}
