// Impide que se abra una consola además de la ventana en Windows en modo release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    evitar_glitches_dmabuf_wayland();
    nb_selfcare_lib::run();
}

/// En Linux con Wayland y WebKitGTK reciente, el renderizador DMA-BUF puede
/// mezclar texturas de fotogramas previos al alternar vistas de la interfaz.
fn evitar_glitches_dmabuf_wayland() {
    #[cfg(target_os = "linux")]
    {
        let en_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let sin_preferencia = std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
            && !std::env::var("NB_SELFCARE_DMABUF").is_ok_and(|v| v == "1");
        if en_wayland && sin_preferencia {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
}
