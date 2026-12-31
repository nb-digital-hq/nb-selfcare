//! Los comandos del puente.
//!
//! Todos son `async` y devuelven [`ScResult`]: ni corren en el hilo de la ventana
//! ni devuelven cadenas como error. El trabajo con la base va a un hilo de
//! bloqueo con [`en_db`].

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::Estado;

/// Ejecuta un trabajo con la base fuera del hilo de la ventana.
async fn en_db<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&BaseDeDatos) -> ScResult<T> + Send + 'static,
) -> ScResult<T> {
    let db = estado.db.clone();
    tauri::async_runtime::spawn_blocking(move || trabajo(&db))
        .await
        .map_err(|_| ScError::Internal)?
}

/// Lo que responde el runtime cuando se le pregunta si está vivo.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct InformeDeSalud {
    pub version: String,
    pub gestionada_por_hub: bool,
}

#[tauri::command]
pub async fn salud() -> ScResult<InformeDeSalud> {
    Ok(InformeDeSalud {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        gestionada_por_hub: crate::hub::gestionada(),
    })
}

/// Si la aplicación se abrió al iniciar sesión: entonces la interfaz no muestra
/// la ventana al terminar de pintarse.
#[tauri::command]
pub async fn arranque_en_segundo_plano() -> ScResult<bool> {
    Ok(crate::ventana::en_segundo_plano())
}

/// La interfaz no pudo mostrar la ventana: queda en el registro.
#[tauri::command]
pub async fn registrar_ventana_no_visible() -> ScResult<()> {
    tracing::error!("la interfaz no pudo mostrar la ventana principal");
    Ok(())
}

// --- Preferencias ------------------------------------------------------------

#[tauri::command]
pub async fn apariencia(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::preferencias::Apariencia> {
    en_db(&estado, crate::preferencias::apariencia).await
}

#[tauri::command]
pub async fn guardar_preferencia(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    clave: String,
    valor: serde_json::Value,
) -> ScResult<()> {
    let es_idioma = clave == "idioma";
    en_db(&estado, move |db| {
        crate::preferencias::guardar(db, &clave, &valor)
    })
    .await?;
    if es_idioma {
        crate::bandeja::actualizar(&app);
    }
    Ok(())
}

#[tauri::command]
pub async fn avisos_ajustes(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::preferencias::AjustesAvisos> {
    en_db(&estado, crate::preferencias::avisos).await
}

#[tauri::command]
pub async fn guardar_avisos(
    estado: tauri::State<'_, Estado>,
    ajustes: crate::preferencias::AjustesAvisos,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::preferencias::guardar_avisos(db, &ajustes)
    })
    .await
}

#[tauri::command]
pub async fn avisos_posponer(estado: tauri::State<'_, Estado>, minutos: i64) -> ScResult<()> {
    estado.avisos.posponer(minutos);
    Ok(())
}

#[tauri::command]
pub async fn politica_red(estado: tauri::State<'_, Estado>) -> ScResult<crate::net::PoliticaDeRed> {
    Ok(estado.red.politica())
}

#[tauri::command]
pub async fn cambiar_politica_red(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    politica: crate::net::PoliticaDeRed,
) -> ScResult<()> {
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::preferencias::cambiar_politica(db, &red, politica)
    })
    .await?;
    // El enlace sigue a la política: se cierra al retirarla y se reabre al concederla.
    if estado
        .red
        .politica()
        .comprobar(crate::net::Servicio::Sincronizacion)
        .is_ok()
    {
        let _ = abrir_enlace(&app, &estado).await;
    } else {
        estado.enlace.cerrar().await;
    }
    Ok(())
}

/// Una copia administrada por NB Hub cambia de carpeta en cada versión: una entrada de
/// inicio apuntaría a un ejecutable retirado. Ahí solo se permite retirar la entrada.
fn autoinicio_permitido(gestionada: bool, activar: Option<bool>) -> bool {
    !(gestionada && activar == Some(true))
}

/// Si la aplicación se abre al iniciar sesión.
#[tauri::command]
pub async fn inicio_con_sistema(app: AppHandle, activar: Option<bool>) -> ScResult<bool> {
    use tauri_plugin_autostart::ManagerExt;
    if !autoinicio_permitido(crate::hub::gestionada(), activar) {
        return Err(ScError::ComponentUnavailable);
    }
    let gestor = app.autolaunch();
    if let Some(a) = activar {
        let r = if a { gestor.enable() } else { gestor.disable() };
        r.map_err(|_| ScError::ComponentUnavailable)?;
    }
    gestor
        .is_enabled()
        .map_err(|_| ScError::ComponentUnavailable)
}

/// La autorización se cambia exclusivamente desde la política explícita de red.
/// Consultar o instalar no vuelve a activar servicios revocados.
fn red_de_actualizaciones<R: tauri::Runtime>(
    app: &AppHandle<R>,
) -> std::sync::Arc<crate::net::Red> {
    std::sync::Arc::clone(&app.state::<Estado>().red)
}

#[tauri::command]
pub async fn actualizacion_buscar(app: AppHandle) -> ScResult<Option<crate::net::Actualizacion>> {
    let red = red_de_actualizaciones(&app);
    crate::net::buscar_actualizacion(&app, &red).await
}

/// Instala la versión más nueva y reinicia la aplicación con ella.
#[tauri::command]
pub async fn actualizacion_instalar(app: AppHandle) -> ScResult<()> {
    let red = red_de_actualizaciones(&app);
    if crate::net::instalar_actualizacion(&app, &red).await? {
        app.restart();
    }
    Ok(())
}

// --- Perfil y Hoy -----------------------------------------------------------

#[tauri::command]
pub async fn hoy(estado: tauri::State<'_, Estado>) -> ScResult<crate::hoy::Hoy> {
    en_db(&estado, crate::hoy::hoy).await
}

#[tauri::command]
pub async fn perfil_bienvenida(
    estado: tauri::State<'_, Estado>,
    respuestas: crate::perfil::Bienvenida,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::comida::sembrar(db)?;
        crate::perfil::completar_bienvenida(db, &respuestas)
    })
    .await
}

#[tauri::command]
pub async fn perfil_cambiar(
    estado: tauri::State<'_, Estado>,
    cambio: crate::perfil::CambioPerfil,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::perfil::cambiar(db, &cambio)).await
}

// --- Comida ----------------------------------------------------------------

#[tauri::command]
pub async fn comida_dia(
    estado: tauri::State<'_, Estado>,
    dia: String,
) -> ScResult<crate::comida::DiaComida> {
    en_db(&estado, move |db| crate::comida::dia(db, &dia)).await
}

#[tauri::command]
pub async fn comida_buscar(
    estado: tauri::State<'_, Estado>,
    consulta: String,
    limit: u32,
) -> ScResult<Vec<crate::comida::Alimento>> {
    en_db(&estado, move |db| {
        crate::comida::buscar(&*db.conexion()?, &consulta, i64::from(limit))
    })
    .await
}

#[tauri::command]
pub async fn comida_alimento(
    estado: tauri::State<'_, Estado>,
    id: i64,
) -> ScResult<crate::comida::Alimento> {
    en_db(&estado, move |db| crate::comida::alimento(db, id)).await
}

#[tauri::command]
pub async fn comida_registrar(
    estado: tauri::State<'_, Estado>,
    alimento: i64,
    gramos: f64,
    comida: String,
) -> ScResult<crate::comida::Registrado> {
    en_db(&estado, move |db| {
        crate::comida::registrar(db, alimento, gramos, &comida)
    })
    .await
}

/// Cota: veinte partes por frase (`comida::proponer`).
#[tauri::command]
pub async fn comida_proponer(
    estado: tauri::State<'_, Estado>,
    frase: String,
) -> ScResult<Vec<crate::comida::Propuesta>> {
    en_db(&estado, move |db| crate::comida::proponer(db, &frase)).await
}

#[tauri::command]
pub async fn comida_registrar_frase(
    estado: tauri::State<'_, Estado>,
    frase: String,
    comida: String,
) -> ScResult<crate::comida::Registrado> {
    en_db(&estado, move |db| {
        crate::comida::registrar_frase(db, &frase, &comida)
    })
    .await
}

#[tauri::command]
pub async fn comida_repetir_ayer(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::comida::Registrado> {
    en_db(&estado, crate::comida::repetir_ayer).await
}

#[tauri::command]
pub async fn comida_borrar(estado: tauri::State<'_, Estado>, ids: Vec<i64>) -> ScResult<()> {
    en_db(&estado, move |db| crate::comida::borrar(db, &ids)).await
}

#[tauri::command]
pub async fn comida_favorito(
    estado: tauri::State<'_, Estado>,
    id: i64,
    favorito: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::comida::favorito(db, id, favorito)).await
}

#[tauri::command]
pub async fn comida_crear(
    estado: tauri::State<'_, Estado>,
    alimento: crate::comida::NuevoAlimento,
) -> ScResult<crate::comida::Alimento> {
    en_db(&estado, move |db| crate::comida::crear(db, &alimento)).await
}

#[tauri::command]
pub async fn comida_beber(estado: tauri::State<'_, Estado>, ml: i64) -> ScResult<i64> {
    en_db(&estado, move |db| crate::comida::beber(db, ml)).await
}

#[tauri::command]
pub async fn comida_borrar_vaso(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::comida::borrar_vaso(db, id)).await
}

/// Cota: cien combos (`comida::combos`).
#[tauri::command]
pub async fn comida_combos(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::comida::Combo>> {
    en_db(&estado, crate::comida::combos).await
}

#[tauri::command]
pub async fn comida_guardar_combo(
    estado: tauri::State<'_, Estado>,
    nombre: String,
    dia: String,
    comida: String,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::comida::guardar_combo(db, &nombre, &dia, &comida)
    })
    .await
}

#[tauri::command]
pub async fn comida_registrar_combo(
    estado: tauri::State<'_, Estado>,
    combo: i64,
    escala: f64,
    comida: String,
) -> ScResult<crate::comida::Registrado> {
    en_db(&estado, move |db| {
        crate::comida::registrar_combo(db, combo, escala, &comida)
    })
    .await
}

#[tauri::command]
pub async fn comida_borrar_combo(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::comida::borrar_combo(db, id)).await
}

/// Busca un código de barras en el catálogo y, con consentimiento, en Open Food
/// Facts (que solo recibe el código).
#[tauri::command]
pub async fn comida_codigo(
    estado: tauri::State<'_, Estado>,
    codigo: String,
) -> ScResult<crate::comida::Alimento> {
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::comida::por_codigo_de_barras(db, &red, &codigo)
    })
    .await
}

/// Busca por texto en Open Food Facts, con consentimiento; solo sale la consulta.
/// Cota: 20 productos por consulta (`comida::buscar_en_linea`).
#[tauri::command]
pub async fn comida_buscar_en_linea(
    estado: tauri::State<'_, Estado>,
    consulta: String,
) -> ScResult<Vec<crate::comida::Alimento>> {
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::comida::buscar_en_linea(db, &red, &consulta)
    })
    .await
}

// --- Cuerpo ----------------------------------------------------------------

#[tauri::command]
pub async fn cuerpo_resumen(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::cuerpo::ResumenCuerpo> {
    en_db(&estado, crate::cuerpo::resumen).await
}

#[tauri::command]
pub async fn cuerpo_pesar(
    estado: tauri::State<'_, Estado>,
    peso: f64,
) -> ScResult<crate::cuerpo::ResultadoPesaje> {
    en_db(&estado, move |db| crate::cuerpo::pesar(db, peso)).await
}

#[tauri::command]
pub async fn cuerpo_parece_de_otra_persona(
    estado: tauri::State<'_, Estado>,
    peso: f64,
) -> ScResult<Option<f64>> {
    en_db(&estado, move |db| {
        crate::cuerpo::parece_de_otra_persona(db, peso)
    })
    .await
}

#[tauri::command]
pub async fn cuerpo_cinta(
    estado: tauri::State<'_, Estado>,
    cinta: crate::cuerpo::Cinta,
) -> ScResult<f64> {
    en_db(&estado, move |db| crate::cuerpo::medir_cinta(db, cinta)).await
}

#[tauri::command]
pub async fn cuerpo_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuerpo::borrar(db, id)).await
}

#[tauri::command]
pub async fn cuerpo_entrenar(
    estado: tauri::State<'_, Estado>,
    categoria: crate::cuerpo::Categoria,
    intensidad: crate::cuerpo::Intensidad,
    minutos: i64,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuerpo::entrenar(db, categoria, intensidad, minutos).map(|r| r.0)
    })
    .await
}

#[tauri::command]
pub async fn cuerpo_borrar_entreno(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuerpo::borrar_entreno(db, id)).await
}

#[tauri::command]
pub async fn cuerpo_calibrar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::cuerpo::IntentoCalibracion> {
    en_db(&estado, crate::cuerpo::calibrar_ahora).await
}

// --- Ayuno -----------------------------------------------------------------

#[tauri::command]
pub async fn ayuno_estado(estado: tauri::State<'_, Estado>) -> ScResult<crate::ayuno::EstadoAyuno> {
    en_db(&estado, crate::ayuno::estado).await
}

#[tauri::command]
pub async fn ayuno_comprobar(
    estado: tauri::State<'_, Estado>,
    horas: i64,
) -> ScResult<Option<crate::ayuno::Aviso>> {
    en_db(&estado, move |db| crate::ayuno::comprobar(db, horas)).await
}

#[tauri::command]
pub async fn ayuno_empezar(
    estado: tauri::State<'_, Estado>,
    protocolo: String,
    horas: i64,
    hace_minutos: i64,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::ayuno::empezar(db, &protocolo, horas, hace_minutos)
    })
    .await
}

#[tauri::command]
pub async fn ayuno_terminar(estado: tauri::State<'_, Estado>) -> ScResult<crate::ayuno::Terminado> {
    en_db(&estado, crate::ayuno::terminar).await
}

#[tauri::command]
pub async fn ayuno_ajustar(estado: tauri::State<'_, Estado>, hace_minutos: i64) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::ayuno::ajustar_inicio(db, hace_minutos)
    })
    .await
}

#[tauri::command]
pub async fn ayuno_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::ayuno::borrar(db, id)).await
}

// --- Cuidado ---------------------------------------------------------------

#[tauri::command]
pub async fn cuidado_resumen(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::cuidado::ResumenCuidado> {
    en_db(&estado, crate::cuidado::resumen).await
}

#[tauri::command]
pub async fn tratamiento_guardar(
    estado: tauri::State<'_, Estado>,
    id: Option<i64>,
    tratamiento: crate::cuidado::BorradorTratamiento,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuidado::guardar_tratamiento(db, id, &tratamiento)
    })
    .await
}

/// Pausa o reanuda (`activo`) o borra (`activo = None`) un tratamiento.
#[tauri::command]
pub async fn tratamiento_estado(
    estado: tauri::State<'_, Estado>,
    id: i64,
    activo: Option<bool>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuidado::tratamiento_activo(db, id, activo)
    })
    .await
}

#[tauri::command]
pub async fn tratamiento_reponer(
    estado: tauri::State<'_, Estado>,
    id: i64,
    unidades: f64,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuidado::reponer(db, id, unidades)).await
}

#[tauri::command]
pub async fn toma_marcar(
    estado: tauri::State<'_, Estado>,
    tratamiento: i64,
    hora: Option<i64>,
    tomada: Option<bool>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuidado::marcar_toma(db, tratamiento, hora, tomada)
    })
    .await
}

#[tauri::command]
pub async fn habito_crear(
    estado: tauri::State<'_, Estado>,
    nombre: String,
    icono: String,
    dias: i64,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuidado::crear_habito(db, &nombre, &icono, dias)
    })
    .await
}

#[tauri::command]
pub async fn habito_quitar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    borrar: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuidado::quitar_habito(db, id, borrar)
    })
    .await
}

#[tauri::command]
pub async fn habito_marcar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    hecho: bool,
) -> ScResult<Option<crate::nibi::Recompensa>> {
    en_db(&estado, move |db| {
        crate::cuidado::marcar_habito(db, id, hecho)
    })
    .await
}

#[tauri::command]
pub async fn sesion_completar(
    estado: tauri::State<'_, Estado>,
    tipo: String,
    variante: String,
    segundos: i64,
) -> ScResult<Option<crate::nibi::Recompensa>> {
    en_db(&estado, move |db| {
        crate::cuidado::completar_sesion(db, &tipo, &variante, segundos)
    })
    .await
}

#[tauri::command]
pub async fn vital_medir(
    estado: tauri::State<'_, Estado>,
    tipo: String,
    principal: f64,
    secundario: Option<f64>,
    contexto: Option<String>,
) -> ScResult<String> {
    en_db(&estado, move |db| {
        crate::cuidado::medir(db, &tipo, principal, secundario, contexto.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn sintoma_registrar(
    estado: tauri::State<'_, Estado>,
    clave: String,
    intensidad: i64,
    notas: Option<String>,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuidado::sentir(db, &clave, intensidad, notas.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn chequeo_hecho(
    estado: tauri::State<'_, Estado>,
    id: i64,
    dia: String,
) -> ScResult<Option<crate::nibi::Recompensa>> {
    en_db(&estado, move |db| {
        crate::cuidado::chequeo_hecho(db, id, &dia)
    })
    .await
}

#[tauri::command]
pub async fn chequeo_ajustar(
    estado: tauri::State<'_, Estado>,
    id: Option<i64>,
    nombre: Option<String>,
    meses: i64,
    activo: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuidado::ajustar_chequeo(db, id, nombre.as_deref(), meses, activo)
    })
    .await
}

#[tauri::command]
pub async fn sustancia_consumir(
    estado: tauri::State<'_, Estado>,
    clave: String,
    unidades: i64,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuidado::consumir(db, &clave, unidades)
    })
    .await
}

#[tauri::command]
pub async fn sustancia_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::cuidado::borrar_consumo(db, id)).await
}

#[tauri::command]
pub async fn libre_crear(
    estado: tauri::State<'_, Estado>,
    contador: crate::cuidado::NuevoContador,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuidado::crear_contador(db, &contador)
    })
    .await
}

#[tauri::command]
pub async fn libre_editar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    contador: crate::cuidado::NuevoContador,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuidado::editar_contador(db, id, &contador)
    })
    .await
}

#[tauri::command]
pub async fn libre_ganas(
    estado: tauri::State<'_, Estado>,
    id: i64,
) -> ScResult<Option<crate::nibi::Recompensa>> {
    en_db(&estado, move |db| crate::cuidado::ganas_superadas(db, id)).await
}

#[tauri::command]
pub async fn libre_reiniciar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuidado::reiniciar_contador(db, id)
    })
    .await
}

#[tauri::command]
pub async fn libre_celebrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<Option<i64>> {
    en_db(&estado, move |db| crate::cuidado::celebrar_si_toca(db, id)).await
}

#[tauri::command]
pub async fn libre_quitar(estado: tauri::State<'_, Estado>, id: i64, borrar: bool) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::cuidado::quitar_contador(db, id, borrar)
    })
    .await
}

#[tauri::command]
pub async fn bienestar_guardar(
    estado: tauri::State<'_, Estado>,
    respuestas: Vec<i64>,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::cuidado::bienestar(db, &respuestas)
    })
    .await
}

// --- Diario ----------------------------------------------------------------

#[tauri::command]
pub async fn diario_entradas(
    estado: tauri::State<'_, Estado>,
    limit: u32,
) -> ScResult<Vec<crate::diario::Entrada>> {
    en_db(&estado, move |db| {
        crate::diario::entradas(&*db.conexion()?, i64::from(limit))
    })
    .await
}

#[tauri::command]
pub async fn diario_escribir(
    estado: tauri::State<'_, Estado>,
    entrada: crate::diario::NuevaEntrada,
) -> ScResult<Option<crate::nibi::Recompensa>> {
    en_db(&estado, move |db| crate::diario::escribir(db, &entrada)).await
}

#[tauri::command]
pub async fn diario_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::diario::borrar(db, id)).await
}

#[tauri::command]
pub async fn diario_sugerir(texto: String) -> ScResult<crate::texto::Sugerencia> {
    Ok(crate::texto::leer_diario(&texto, crate::idioma::actual()))
}

#[tauri::command]
pub async fn noche_anotar(
    estado: tauri::State<'_, Estado>,
    noche: crate::diario::Noche,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::diario::anotar_noche(db, noche)).await
}

#[tauri::command]
pub async fn cafeina_tomar(
    estado: tauri::State<'_, Estado>,
    fuente: String,
    mg: f64,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::diario::tomar_cafeina(db, &fuente, mg)
    })
    .await
}

#[tauri::command]
pub async fn ciclo(estado: tauri::State<'_, Estado>) -> ScResult<Option<crate::diario::Ciclo>> {
    en_db(&estado, |db| crate::diario::ciclo(&*db.conexion()?)).await
}

#[tauri::command]
pub async fn ciclo_empezar(
    estado: tauri::State<'_, Estado>,
    dia: String,
    largo: i64,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::diario::empezar_ciclo(db, &dia, largo)
    })
    .await
}

// --- NB Hub -----------------------------------------------------------

#[tauri::command]
pub async fn hub_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::enlace_hub::EstadoEnlaceHub> {
    let servicio = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || servicio.estado())
        .await
        .map_err(|_| ScError::Internal)?
}

/// Ajustes → NB Hub: contrato, módulos compilados, tablero, precios de NB Capital y copia
/// cifrada. Consulta el llavero, por eso fuera del hilo de la ventana.
#[tauri::command]
pub async fn suite_estado(estado: tauri::State<'_, Estado>) -> ScResult<crate::suite::EstadoSuite> {
    let (db, rutas) = (estado.db.clone(), estado.rutas.clone());
    tauri::async_runtime::spawn_blocking(move || Ok(crate::suite::estado(&db, &rutas)))
        .await
        .map_err(|_| ScError::Internal)?
}

/// Enciende o apaga una función con otra app de la suite. Encender exige que esa app esté
/// instalada (`COMPONENT_UNAVAILABLE` si no).
#[tauri::command]
pub async fn suite_puente(
    estado: tauri::State<'_, Estado>,
    puente: crate::puentes::Puente,
    activo: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::puentes::fijar(db, puente, activo)).await
}

/// Pide la clave de copias a NB Hub (`backup_app_key`). `false` si NB Hub no la entregó.
#[tauri::command]
pub async fn copia_cifrada_desde_hub() -> ScResult<bool> {
    tauri::async_runtime::spawn_blocking(crate::copia_cifrada::pedir_a_hub)
        .await
        .map_err(|_| ScError::Internal)
}

/// Guarda la Llave Soberana en el llavero. La frase no se registra ni se devuelve.
#[tauri::command]
pub async fn copia_cifrada_llave(frase: String) -> ScResult<()> {
    if frase.len() > 400 {
        return Err(ScError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || crate::copia_cifrada::guardar_llave(&frase))
        .await
        .map_err(|_| ScError::Internal)?
}

#[tauri::command]
pub async fn copia_cifrada_olvidar() -> ScResult<()> {
    tauri::async_runtime::spawn_blocking(crate::copia_cifrada::olvidar_llave)
        .await
        .map_err(|_| ScError::Internal)?
}

/// Elige (con el diálogo nativo) o, con `quitar`, olvida la carpeta de las copias cifradas.
/// Devuelve `false` si la persona cerró el diálogo.
#[tauri::command]
pub async fn copia_cifrada_carpeta(app: AppHandle, titulo: String, quitar: bool) -> ScResult<bool> {
    if titulo.len() > 200 {
        return Err(ScError::InvalidInput);
    }
    let rutas = app.state::<Estado>().rutas.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if quitar {
            crate::copia_cifrada::fijar_carpeta(&rutas, None)?;
            return Ok(true);
        }
        use tauri_plugin_dialog::DialogExt;
        let Some(elegida) = app
            .dialog()
            .file()
            .set_title(&titulo)
            .blocking_pick_folder()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        crate::copia_cifrada::fijar_carpeta(&rutas, Some(&elegida))?;
        Ok(true)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Hace ahora la copia cifrada. Devuelve el nombre del archivo, o `None` sin llave o carpeta.
#[tauri::command]
pub async fn copia_cifrada_ahora(estado: tauri::State<'_, Estado>) -> ScResult<Option<String>> {
    let rutas = estado.rutas.clone();
    en_db(&estado, move |db| {
        crate::copia_cifrada::si_toca(db, &rutas, true)
    })
    .await
}

#[tauri::command]
pub async fn hub_responder(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: String,
    permitir: bool,
) -> ScResult<()> {
    estado.enlace_hub.responder(&id, permitir).await?;
    crate::enlace_hub::notificar(&app);
    Ok(())
}

#[tauri::command]
pub async fn hub_revocar(app: AppHandle, estado: tauri::State<'_, Estado>) -> ScResult<()> {
    let servicio = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || servicio.revocar())
        .await
        .map_err(|_| ScError::Internal)??;
    crate::enlace_hub::notificar(&app);
    Ok(())
}

#[tauri::command]
pub async fn hub_permitir_solicitudes(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
) -> ScResult<()> {
    let servicio = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || servicio.permitir_solicitudes())
        .await
        .map_err(|_| ScError::Internal)??;
    crate::enlace_hub::notificar(&app);
    Ok(())
}

/// Cambia cada cuántos días se hace la copia automática, contra la revisión que
/// vio la interfaz: si NB Hub la cambió antes, responde con el conflicto.
#[tauri::command]
pub async fn copia_frecuencia(
    estado: tauri::State<'_, Estado>,
    dias: u32,
    revision: crate::frecuencia_compartida::RevisionCopia,
) -> ScResult<crate::frecuencia_compartida::CambioFrecuenciaCopia> {
    let recurso = estado
        .frecuencia_copia
        .clone()
        .ok_or(ScError::ComponentUnavailable)?;
    en_db(&estado, move |_| {
        crate::frecuencia_compartida::cambiar(&recurso, revision, dias)
    })
    .await
}

#[tauri::command]
pub async fn copia_frecuencia_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::frecuencia_compartida::FrecuenciaCopia> {
    let recurso = estado
        .frecuencia_copia
        .clone()
        .ok_or(ScError::ComponentUnavailable)?;
    en_db(&estado, move |_| {
        crate::frecuencia_compartida::consultar(&recurso)
    })
    .await
}

// --- Copias ----------------------------------------------------------------

/// Guarda una copia donde la persona elija. `false` si canceló.
#[tauri::command]
pub async fn copia_exportar(app: AppHandle) -> ScResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(destino) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Guardar una copia de seguridad",
                "Save a backup",
                "Salvar um backup",
            ))
            .add_filter("SQLite", &["sqlite"])
            .set_file_name(crate::copia::nombre_de_copia())
            .blocking_save_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        crate::copia::exportar(&db, &destino).map(|()| true)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Elige una copia y la comprueba sin tocar nada. La ruta se queda en el
/// proceso: no cruza el puente.
#[tauri::command]
pub async fn copia_elegir(app: AppHandle) -> ScResult<Option<crate::copia::Inspeccion>> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(origen) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Restaurar una copia de seguridad",
                "Restore a backup",
                "Restaurar um backup",
            ))
            .add_filter("SQLite", &["sqlite", "db"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(None);
        };
        let i = crate::copia::inspeccionar(&origen)?;
        if let Ok(mut elegida) = app.state::<Estado>().copia_elegida.lock() {
            *elegida = Some(origen);
        }
        Ok(Some(i))
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Restaura la copia elegida. Avisa a la interfaz para que recargue todo.
#[tauri::command]
pub async fn copia_restaurar(app: AppHandle) -> ScResult<crate::copia::Inspeccion> {
    let (db, rutas, red, origen) = {
        let e = app.state::<Estado>();
        let origen = e.copia_elegida.lock().ok().and_then(|mut c| c.take());
        (
            e.db.clone(),
            e.rutas.clone(),
            std::sync::Arc::clone(&e.red),
            origen,
        )
    };
    let origen = origen.ok_or(ScError::NotFound)?;
    let i = tauri::async_runtime::spawn_blocking(move || {
        let i = crate::copia::restaurar(&db, &rutas, &origen)?;
        red.cambiar_politica(crate::preferencias::politica(&db));
        let _ = crate::preferencias::cargar_idioma(&db);
        Ok::<_, ScError>(i)
    })
    .await
    .map_err(|_| ScError::Internal)??;
    let _ = app.emit("datos:cambio", ());
    crate::bandeja::actualizar(&app);
    Ok(i)
}

/// Recetas propias y del teléfono. Cota: 200 (`recetas::recetas`).
#[tauri::command]
pub async fn recetas(estado: tauri::State<'_, Estado>) -> ScResult<Vec<crate::recetas::Receta>> {
    en_db(&estado, crate::recetas::recetas).await
}

#[tauri::command]
pub async fn receta_crear(
    estado: tauri::State<'_, Estado>,
    nombre: String,
    raciones: i64,
    dia: String,
    comida: String,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::recetas::crear(db, &nombre, raciones, &dia, &comida)
    })
    .await
}

#[tauri::command]
pub async fn receta_registrar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
    raciones: f64,
    comida: String,
) -> ScResult<crate::comida::Registrado> {
    let r = en_db(&estado, move |db| {
        crate::recetas::registrar(db, id, raciones, &comida)
    })
    .await?;
    let _ = app.emit("datos:cambio", ());
    Ok(r)
}

#[tauri::command]
pub async fn receta_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::recetas::borrar(db, id)).await
}

/// Días agregados, semana frente a la anterior y relaciones entre hábitos.
#[tauri::command]
pub async fn evolucion(
    estado: tauri::State<'_, Estado>,
    dias: u32,
) -> ScResult<crate::evolucion::Evolucion> {
    en_db(&estado, move |db| crate::evolucion::evolucion(db, dias)).await
}

/// Registros de un rango de días, de cualquier origen, para revisarlos y corregirlos.
/// Cota: un año como máximo y 500 registros (`evolucion::historial`).
#[tauri::command]
pub async fn historial(
    estado: tauri::State<'_, Estado>,
    desde: String,
    hasta: String,
) -> ScResult<Vec<crate::evolucion::Movimiento>> {
    en_db(&estado, move |db| {
        crate::evolucion::historial(db, &desde, &hasta)
    })
    .await
}

#[tauri::command]
pub async fn historial_borrar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    tipo: crate::evolucion::TipoDeMovimiento,
    id: i64,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::evolucion::borrar(db, tipo, id)).await?;
    let _ = app.emit("datos:cambio", ());
    Ok(())
}

/// Abre el enlace local si la política lo permite; no concede permisos por sí solo.
pub(crate) async fn abrir_enlace(app: &AppHandle, estado: &Estado) -> ScResult<()> {
    let avisar_app = app.clone();
    let avisar: crate::sincronizacion::enlace::Avisar = std::sync::Arc::new(move || {
        let _ = avisar_app.emit("datos:cambio", ());
    });
    estado
        .enlace
        .abrir(
            std::sync::Arc::clone(&estado.red),
            estado.db.clone(),
            avisar,
        )
        .await
}

/// Si el cortafuegos deja pasar al teléfono vinculado, sin pedir nada.
#[tauri::command]
pub async fn red_permisos() -> ScResult<crate::cortafuegos::PermisosRed> {
    tokio::task::spawn_blocking(crate::cortafuegos::comprobar)
        .await
        .map_err(|_| ScError::Internal)
}

/// Pide al sistema, con su ventana de administrador, que deje pasar al teléfono
/// vinculado, y devuelve cómo queda.
#[tauri::command]
pub async fn red_permitir() -> ScResult<crate::cortafuegos::PermisosRed> {
    tokio::task::spawn_blocking(|| {
        let _ = crate::cortafuegos::pedir();
        crate::cortafuegos::comprobar()
    })
    .await
    .map_err(|_| ScError::Internal)
}

/// Estado de la conexión con el teléfono.
#[tauri::command]
pub async fn enlace_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::sincronizacion::enlace::EstadoEnlace> {
    estado.enlace.estado(&estado.red, estado.db.clone()).await
}

/// Activar concede el consentimiento general y el del servicio de sincronización
/// (una acción explícita de la persona) y abre el enlace; desactivar lo retira.
#[tauri::command]
pub async fn enlace_activar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    activar: bool,
) -> ScResult<crate::sincronizacion::enlace::EstadoEnlace> {
    let mut politica = estado.red.politica();
    if activar {
        politica.general = true;
        politica
            .servicios
            .insert(crate::net::Servicio::Sincronizacion);
    } else {
        politica
            .servicios
            .remove(&crate::net::Servicio::Sincronizacion);
    }
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::preferencias::cambiar_politica(db, &red, politica)
    })
    .await?;
    if activar {
        abrir_enlace(&app, &estado).await?;
    } else {
        estado.enlace.cerrar().await;
    }
    estado.enlace.estado(&estado.red, estado.db.clone()).await
}

/// Invitación de un solo uso para emparejar un teléfono, válida cinco minutos.
#[tauri::command]
pub async fn enlace_invitar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::sincronizacion::enlace::InvitacionEnlace> {
    estado.enlace.invitar().await
}

/// Retira la autorización de un teléfono. Sus datos ya sincronizados se conservan.
#[tauri::command]
pub async fn enlace_revocar(estado: tauri::State<'_, Estado>, nodo: String) -> ScResult<()> {
    estado.enlace.revocar(nodo).await
}

/// Cambios simultáneos pendientes de decidir.
/// Cota: los 100 más antiguos; al resolverlos aparecen los siguientes.
#[tauri::command]
pub async fn sincronizacion_conflictos(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::sincronizacion::servicio::Conflicto>> {
    en_db(&estado, |db| {
        crate::sincronizacion::servicio::conflictos(&mut *db.conexion()?, 100)
    })
    .await
}

/// Conserva la versión de este equipo o la del teléfono.
#[tauri::command]
pub async fn sincronizacion_resolver(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    nodo: String,
    operacion: String,
    usar_telefono: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::sincronizacion::servicio::resolver(
            &mut *db.conexion()?,
            &nodo,
            &operacion,
            usar_telefono,
        )
    })
    .await?;
    let _ = app.emit("datos:cambio", ());
    Ok(())
}

// --- Escritorio: guardar archivos generados ------------------------------------

/// Guarda unos bytes generados aquí (PDF, texto, JSON) donde elija la persona
/// con el selector nativo. `false` si canceló. La ruta nunca cruza el puente.
fn guardar_con_dialogo(
    app: &AppHandle,
    titulo: &str,
    filtro: (&str, &[&str]),
    nombre: &str,
    bytes: &[u8],
) -> ScResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let Some(destino) = app
        .dialog()
        .file()
        .set_title(titulo)
        .add_filter(filtro.0, filtro.1)
        .set_file_name(nombre)
        .blocking_save_file()
        .and_then(|f| f.into_path().ok())
    else {
        return Ok(false);
    };
    let mut parcial = destino.as_os_str().to_owned();
    parcial.push(".parcial");
    let parcial = std::path::PathBuf::from(parcial);
    std::fs::write(&parcial, bytes).map_err(|_| ScError::StorageFailure)?;
    std::fs::rename(&parcial, &destino).map_err(|_| {
        let _ = std::fs::remove_file(&parcial);
        ScError::StorageFailure
    })?;
    Ok(true)
}

fn hoy_para_nombre() -> String {
    crate::fechas::hoy().format("%Y-%m-%d").to_string()
}

// --- Tu año ------------------------------------------------------------------

/// Lo que hubo en un año. Cota: 366 días (`anio::anio`).
#[tauri::command]
pub async fn anio(estado: tauri::State<'_, Estado>, anio: i32) -> ScResult<crate::anio::Anio> {
    en_db(&estado, move |db| crate::anio::anio(db, anio)).await
}

/// Guarda la imagen del año donde la persona elija.
#[tauri::command]
pub async fn anio_guardar_imagen(
    app: AppHandle,
    anio: i32,
    titulo: String,
    png: Vec<u8>,
) -> ScResult<bool> {
    crate::anio::validar_imagen(&png)?;
    if titulo.chars().count() > 120 {
        return Err(ScError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        guardar_con_dialogo(
            &app,
            &titulo,
            ("PNG", &["png"]),
            &format!("nb-selfcare-{anio}.png"),
            &png,
        )
    })
    .await
    .map_err(|_| ScError::Internal)?
}

// --- Cocina ------------------------------------------------------------------

/// El catálogo filtrado. Cota: 200 (`cocina::recetas`).
#[tauri::command]
pub async fn cocina_recetas(
    estado: tauri::State<'_, Estado>,
    filtro: crate::cocina::FiltroRecetas,
) -> ScResult<Vec<crate::cocina::RecetaCatalogo>> {
    en_db(&estado, move |db| crate::cocina::recetas(db, &filtro)).await
}

#[tauri::command]
pub async fn cocina_receta(
    estado: tauri::State<'_, Estado>,
    id: String,
    escala: u32,
) -> ScResult<crate::cocina::DetalleReceta> {
    en_db(&estado, move |db| crate::cocina::detalle(db, &id, escala)).await
}

/// Los ingredientes del catálogo. Cota: los del catálogo incorporado (menos de 200).
#[tauri::command]
pub async fn cocina_ingredientes(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::cocina::IngredienteDespensa>> {
    en_db(&estado, crate::cocina::ingredientes).await
}

#[tauri::command]
pub async fn cocina_despensa(
    estado: tauri::State<'_, Estado>,
    clave: String,
    tiene: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::cocina::marcar(db, &clave, tiene)).await
}

#[tauri::command]
pub async fn cocina_registrar(
    estado: tauri::State<'_, Estado>,
    id: String,
    raciones: f64,
    momento: String,
) -> ScResult<crate::comida::Registrado> {
    en_db(&estado, move |db| {
        crate::cocina::registrar(db, &id, raciones, &momento)
    })
    .await
}

#[tauri::command]
pub async fn cocina_menu(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::cocina::MenuSugerido> {
    en_db(&estado, crate::cocina::menu_del_dia).await
}

/// Lo que falta hoy. Cota: cuatro nutrientes con tres opciones cada uno.
#[tauri::command]
pub async fn cocina_ayudante(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::cocina::AyudaNutriente>> {
    en_db(&estado, crate::cocina::ayudante).await
}

#[tauri::command]
pub async fn cocina_banco(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::cocina::BancoSemanal> {
    en_db(&estado, crate::cocina::banco).await
}

// --- Planificador y lista de la compra -----------------------------------------

/// El plan de una semana. Cota: siete días.
#[tauri::command]
pub async fn plan_semana(
    estado: tauri::State<'_, Estado>,
    dia: Option<String>,
) -> ScResult<Vec<crate::planificador::DiaPlan>> {
    en_db(&estado, move |db| {
        crate::planificador::plan(db, crate::planificador::lunes_de(dia.as_deref())?)
    })
    .await
}

#[tauri::command]
pub async fn plan_poner(
    estado: tauri::State<'_, Estado>,
    dia: String,
    momento: String,
    receta: String,
    raciones: f64,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::planificador::poner(db, &dia, &momento, &receta, raciones)
    })
    .await
}

#[tauri::command]
pub async fn plan_quitar(
    estado: tauri::State<'_, Estado>,
    dia: String,
    momento: String,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::planificador::quitar(db, &dia, &momento)
    })
    .await
}

#[tauri::command]
pub async fn plan_rellenar(estado: tauri::State<'_, Estado>, dia: Option<String>) -> ScResult<u32> {
    en_db(&estado, move |db| {
        crate::planificador::rellenar(db, crate::planificador::lunes_de(dia.as_deref())?)
    })
    .await
}

#[tauri::command]
pub async fn compra_lista(
    estado: tauri::State<'_, Estado>,
    dia: Option<String>,
) -> ScResult<crate::planificador::ListaCompra> {
    en_db(&estado, move |db| {
        crate::planificador::lista(db, crate::planificador::lunes_de(dia.as_deref())?)
    })
    .await
}

#[tauri::command]
pub async fn compra_precio(
    estado: tauri::State<'_, Estado>,
    clave: String,
    precio: Option<f64>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::planificador::fijar_precio(db, &clave, precio)
    })
    .await
}

#[tauri::command]
pub async fn compra_marcar(
    estado: tauri::State<'_, Estado>,
    semana: String,
    clave: String,
    comprado: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::planificador::marcar_comprado(db, &semana, &clave, comprado)
    })
    .await
}

/// Los textos de la lista exportada, en el idioma de la interfaz.
#[derive(Debug, Clone, serde::Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TextosLista {
    pub titulo: String,
    pub dialogo: String,
    /// Nombre visible de cada categoría, por su clave.
    pub categorias: std::collections::BTreeMap<String, String>,
}

/// Guarda la lista de la compra como texto con casillas, para llevarla al
/// teléfono (cualquier aplicación de notas o de archivos la abre).
#[tauri::command]
pub async fn compra_exportar(
    app: AppHandle,
    dia: Option<String>,
    textos: TextosLista,
) -> ScResult<bool> {
    if textos.titulo.len() > 200 || textos.categorias.len() > 12 {
        return Err(ScError::InvalidInput);
    }
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let l = crate::planificador::lista(&db, crate::planificador::lunes_de(dia.as_deref())?)?;
        let nombre_de = |c: crate::cocina::CategoriaCompra| {
            let clave = serde_json::to_value(c)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default();
            textos.categorias.get(&clave).cloned().unwrap_or(clave)
        };
        let texto = crate::planificador::como_texto(&l, &textos.titulo, &nombre_de);
        guardar_con_dialogo(
            &app,
            &textos.dialogo,
            // El nombre del filtro sigue al idioma de la interfaz.
            (
                match crate::idioma::actual() {
                    crate::idioma::Idioma::En => "Text",
                    crate::idioma::Idioma::Es | crate::idioma::Idioma::Pt => "Texto",
                },
                &["txt"],
            ),
            &format!("nb-selfcare-compra-{}.txt", l.semana),
            texto.as_bytes(),
        )
    })
    .await
    .map_err(|_| ScError::Internal)?
}

// --- Rutinas -----------------------------------------------------------------

/// El catálogo de ejercicios filtrado. Cota: 120 (`rutinas::ejercicios`).
#[tauri::command]
pub async fn ejercicios(
    filtro: crate::rutinas::FiltroEjercicios,
) -> ScResult<Vec<crate::rutinas::Ejercicio>> {
    tauri::async_runtime::spawn_blocking(move || crate::rutinas::ejercicios(&filtro))
        .await
        .map_err(|_| ScError::Internal)?
}

/// Las rutinas guardadas. Cota: 30 (`rutinas::rutinas`).
#[tauri::command]
pub async fn rutinas(estado: tauri::State<'_, Estado>) -> ScResult<Vec<crate::rutinas::Rutina>> {
    en_db(&estado, crate::rutinas::rutinas).await
}

#[tauri::command]
pub async fn rutina_analizar(
    bloques: Vec<crate::rutinas::Bloque>,
) -> ScResult<crate::rutinas::Analisis> {
    if bloques.len() > 60 {
        return Err(ScError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || crate::rutinas::analizar(&bloques))
        .await
        .map_err(|_| ScError::Internal)?
}

#[tauri::command]
pub async fn rutina_guardar(
    estado: tauri::State<'_, Estado>,
    id: Option<i64>,
    nombre: String,
    lugar: String,
    bloques: Vec<crate::rutinas::Bloque>,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::rutinas::guardar(db, id, &nombre, &lugar, &bloques)
    })
    .await
}

#[tauri::command]
pub async fn rutina_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::rutinas::borrar(db, id)).await
}

/// Lleva los días de la rutina al protocolo compartido con el teléfono.
/// Cota: siete días.
#[tauri::command]
pub async fn rutina_al_movil(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<Vec<u8>> {
    en_db(&estado, move |db| crate::rutinas::al_protocolo(db, id)).await
}

/// Guarda la rutina como JSON para abrirla o archivarla en el teléfono.
#[tauri::command]
pub async fn rutina_exportar(app: AppHandle, id: i64, titulo: String) -> ScResult<bool> {
    if titulo.len() > 200 {
        return Err(ScError::InvalidInput);
    }
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let r = crate::rutinas::rutinas(&db)?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or(ScError::NotFound)?;
        let json = serde_json::to_vec_pretty(&serde_json::json!({
            "formato": "nb-selfcare-rutina",
            "version": 1,
            "nombre": r.nombre,
            "lugar": r.lugar,
            "bloques": r.bloques.iter().map(|b| serde_json::json!({
                "ejercicio": b.bloque.ejercicio,
                "nombre": b.nombre,
                "dia": b.bloque.dia,
                "series": b.bloque.series,
                "repeticiones": b.bloque.repeticiones,
                "descansoS": b.bloque.descanso_s,
            })).collect::<Vec<_>>(),
            "minutosPorDia": r.analisis.minutos_por_dia,
        }))
        .map_err(|_| ScError::Internal)?;
        guardar_con_dialogo(
            &app,
            &titulo,
            ("JSON", &["json"]),
            &format!("nb-selfcare-rutina-{}.json", hoy_para_nombre()),
            &json,
        )
    })
    .await
    .map_err(|_| ScError::Internal)?
}

// --- Carpeta médica -------------------------------------------------------------

#[tauri::command]
pub async fn carpeta(estado: tauri::State<'_, Estado>) -> ScResult<crate::carpeta::Carpeta> {
    en_db(&estado, crate::carpeta::carpeta).await
}

#[tauri::command]
pub async fn analitica_anotar(
    estado: tauri::State<'_, Estado>,
    resultado: crate::carpeta::NuevoResultado,
) -> ScResult<i64> {
    en_db(&estado, move |db| crate::carpeta::anotar(db, &resultado)).await
}

#[tauri::command]
pub async fn analitica_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::carpeta::borrar(db, id)).await
}

#[tauri::command]
pub async fn pregunta_anotar(estado: tauri::State<'_, Estado>, texto: String) -> ScResult<i64> {
    en_db(&estado, move |db| crate::carpeta::preguntar(db, &texto)).await
}

#[tauri::command]
pub async fn pregunta_estado(
    estado: tauri::State<'_, Estado>,
    id: i64,
    resuelta: Option<bool>,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::carpeta::pregunta_estado(db, id, resuelta)
    })
    .await
}

/// Genera la hoja de una página para la consulta y la guarda donde se elija.
#[tauri::command]
pub async fn consulta_pdf(
    app: AppHandle,
    textos: crate::carpeta::TextosHoja,
    dialogo: String,
) -> ScResult<bool> {
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let pdf = crate::carpeta::hoja_consulta(&db, &textos)?;
        guardar_con_dialogo(
            &app,
            &dialogo,
            ("PDF", &["pdf"]),
            &format!("nb-selfcare-consulta-{}.pdf", hoy_para_nombre()),
            &pdf,
        )
    })
    .await
    .map_err(|_| ScError::Internal)?
}

// --- Causa y efecto ---------------------------------------------------------------

#[tauri::command]
pub async fn causas(estado: tauri::State<'_, Estado>) -> ScResult<crate::causas::Causas> {
    en_db(&estado, crate::causas::causas).await
}

#[tauri::command]
pub async fn causas_simular(
    estado: tauri::State<'_, Estado>,
    escenario: crate::causas::Escenario,
) -> ScResult<crate::causas::Simulacion> {
    en_db(&estado, move |db| crate::causas::simular(db, &escenario)).await
}

/// El resumen de vida en PDF, guardado donde se elija.
#[tauri::command]
pub async fn resumen_pdf(
    app: AppHandle,
    textos: crate::causas::TextosResumen,
    dialogo: String,
) -> ScResult<bool> {
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let pdf = crate::causas::resumen_de_vida(&db, &textos)?;
        guardar_con_dialogo(
            &app,
            &dialogo,
            ("PDF", &["pdf"]),
            &format!("nb-selfcare-resumen-{}.pdf", hoy_para_nombre()),
            &pdf,
        )
    })
    .await
    .map_err(|_| ScError::Internal)?
}

// --- Importador de historial -------------------------------------------------------

/// Elige un archivo con el selector nativo y lo previsualiza sin guardar nada.
/// `None` si se canceló.
#[tauri::command]
pub async fn importar_elegir(
    app: AppHandle,
    titulo: String,
) -> ScResult<Option<crate::importador::VistaPrevia>> {
    use tauri_plugin_dialog::DialogExt;
    if titulo.len() > 200 {
        return Err(ScError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let Some(origen) = app
            .dialog()
            .file()
            .set_title(&titulo)
            .add_filter("ZIP, XML, CSV, JSON", &["zip", "xml", "csv", "json", "txt"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(None);
        };
        let origen = origen.canonicalize().map_err(|_| ScError::FileNotFound)?;
        let lote = crate::importador::leer(&origen)?;
        let e = app.state::<Estado>();
        let vista = crate::importador::previsualizar(&e.db, &lote)?;
        if let Ok(mut l) = e.importacion.lock() {
            *l = Some(lote);
        }
        Ok(Some(vista))
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Guarda lo nuevo del lote previsualizado. Devuelve cuántas muestras guardó.
#[tauri::command]
pub async fn importar_confirmar(app: AppHandle) -> ScResult<u32> {
    let (db, lote) = {
        let e = app.state::<Estado>();
        let lote = e.importacion.lock().ok().and_then(|mut l| l.take());
        (e.db.clone(), lote)
    };
    let lote = lote.ok_or(ScError::NotFound)?;
    let n = tauri::async_runtime::spawn_blocking(move || crate::importador::confirmar(&db, &lote))
        .await
        .map_err(|_| ScError::Internal)??;
    let _ = app.emit("datos:cambio", ());
    Ok(n)
}

#[tauri::command]
pub async fn importar_descartar(estado: tauri::State<'_, Estado>) -> ScResult<()> {
    if let Ok(mut l) = estado.importacion.lock() {
        *l = None;
    }
    Ok(())
}

// --- Paridad con el teléfono ----------------------------------------------------------

#[tauri::command]
pub async fn composicion_guardar(
    estado: tauri::State<'_, Estado>,
    composicion: crate::paridad::Composicion,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::paridad::guardar_composicion(db, &composicion)
    })
    .await
}

/// Las últimas mediciones de composición. Cota: 60.
#[tauri::command]
pub async fn composiciones(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::paridad::ComposicionDia>> {
    en_db(&estado, crate::paridad::composiciones).await
}

#[tauri::command]
pub async fn digestion_anotar(
    estado: tauri::State<'_, Estado>,
    tipo: i64,
    molestia: i64,
    nota: Option<String>,
) -> ScResult<i64> {
    en_db(&estado, move |db| {
        crate::paridad::anotar_digestion(db, tipo, molestia, nota.as_deref())
    })
    .await
}

/// Las últimas anotaciones digestivas. Cota: 60.
#[tauri::command]
pub async fn digestiones(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::paridad::Digestion>> {
    en_db(&estado, crate::paridad::digestiones).await
}

#[tauri::command]
pub async fn digestion_borrar(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<()> {
    en_db(&estado, move |db| crate::paridad::borrar_digestion(db, id)).await
}

/// Elige una foto con el selector nativo y la asocia a una entrada del diario.
/// `false` si se canceló.
#[tauri::command]
pub async fn diario_foto_poner(app: AppHandle, entrada: i64, titulo: String) -> ScResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    if titulo.len() > 200 {
        return Err(ScError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let Some(origen) = app
            .dialog()
            .file()
            .set_title(&titulo)
            .add_filter("JPEG, PNG, WebP", &["jpg", "jpeg", "png", "webp"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        let origen = origen.canonicalize().map_err(|_| ScError::FileNotFound)?;
        let e = app.state::<Estado>();
        crate::paridad::poner_foto(&e.db, &e.rutas, entrada, &origen).map(|()| true)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

#[tauri::command]
pub async fn diario_foto(estado: tauri::State<'_, Estado>, entrada: i64) -> ScResult<String> {
    let rutas = estado.rutas.clone();
    en_db(&estado, move |db| crate::paridad::foto(db, &rutas, entrada)).await
}

#[tauri::command]
pub async fn diario_foto_quitar(estado: tauri::State<'_, Estado>, entrada: i64) -> ScResult<()> {
    let rutas = estado.rutas.clone();
    en_db(&estado, move |db| {
        crate::paridad::quitar_foto(db, &rutas, entrada)
    })
    .await
}

/// Elige la foto de perfil con el selector nativo. `false` si se canceló.
#[tauri::command]
pub async fn perfil_foto_poner(app: AppHandle, titulo: String) -> ScResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    if titulo.len() > 200 {
        return Err(ScError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let Some(origen) = app
            .dialog()
            .file()
            .set_title(&titulo)
            .add_filter("JPEG, PNG, WebP", &["jpg", "jpeg", "png", "webp"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        let e = app.state::<Estado>();
        crate::paridad::poner_foto_perfil(&e.rutas, &origen).map(|()| true)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// La foto de perfil como `data:` URL; `None` si no hay ninguna.
#[tauri::command]
pub async fn perfil_foto(estado: tauri::State<'_, Estado>) -> ScResult<Option<String>> {
    let rutas = estado.rutas.clone();
    tauri::async_runtime::spawn_blocking(move || crate::paridad::foto_perfil(&rutas))
        .await
        .map_err(|_| ScError::Internal)?
}

#[tauri::command]
pub async fn protocolo(estado: tauri::State<'_, Estado>) -> ScResult<crate::paridad::Protocolo> {
    en_db(&estado, crate::paridad::protocolo).await
}

#[tauri::command]
pub async fn protocolo_guardar(
    estado: tauri::State<'_, Estado>,
    protocolo: crate::paridad::Protocolo,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::paridad::guardar_protocolo(db, &protocolo)
    })
    .await
}

#[cfg(test)]
mod contrato_de_consentimiento {
    use super::*;
    use crate::{
        avisos,
        net::{PoliticaDeRed, Red},
        paths::Rutas,
    };
    use std::sync::{Arc, Mutex};

    #[test]
    fn una_copia_administrada_no_crea_entradas_de_inicio_pero_puede_retirarlas() {
        assert!(!autoinicio_permitido(true, Some(true)));
        assert!(autoinicio_permitido(true, Some(false)));
        assert!(autoinicio_permitido(true, None));
        assert!(autoinicio_permitido(false, Some(true)));
    }

    #[test]
    fn pedir_la_red_del_actualizador_no_activa_ni_concede_servicios() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let red = Arc::new(Red::new(PoliticaDeRed::default()));
        let rutas = Rutas {
            datos: Default::default(),
            cache: Default::default(),
            registros: Default::default(),
        };
        let app = tauri::test::mock_builder()
            .manage(Estado {
                rutas,
                red: Arc::clone(&red),
                db: db.clone(),
                avisos: avisos::Servicio::default(),
                copia_elegida: Mutex::new(None),
                importacion: Mutex::new(None),
                enlace: Arc::default(),
                enlace_hub: crate::enlace_hub::Servicio::nuevo(),
                frecuencia_copia: None,
            })
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let obtenida = red_de_actualizaciones(app.handle());
        assert!(Arc::ptr_eq(&red, &obtenida));
        assert_eq!(obtenida.politica(), PoliticaDeRed::default());
        assert_eq!(crate::preferencias::politica(&db), PoliticaDeRed::default());
    }
}
