# Política de dependencias

> **Estado:** Aplicable.

Toda dependencia nueva requiere aprobación, finalidad concreta, licencia admitida y verificación del árbol.
Los archivos de bloqueo fijan las versiones resueltas. `deny.toml` y `generate-notices.mjs` deben admitir las mismas
licencias. No se introduce una dependencia si una implementación propia pequeña y verificable resuelve la necesidad.

| Grupo | Dependencias directas actuales |
|---|---|
| Escritorio | Tauri, dialog, updater, notification, single-instance, autostart |
| Datos | rusqlite embebido, r2d2, r2d2_sqlite, chrono |
| Contratos | serde, serde_json, thiserror, ts-rs |
| Registro | tracing, tracing-subscriber, tracing-appender |
| Red y firmas | ureq, tokio, minisign-verify, base64 |
| Enlace local | axum, tokio-rustls, rcgen, mdns-sd, if-addrs, qrcode, futures-util, keyring, sha2, getrandom |
| Analizador | regex |
| Suite NB | nb-suite con `copias` y `hub`, y de la misma exportación nb-protocol, nb-capability y nb-backup 1.1 (`vendor/nb-suite`) |
| Interfaz | Svelte, SvelteKit estático, Material 3 y API Tauri |

La lista completa se genera en [avisos de terceros](../../THIRD-PARTY-NOTICES.md). No hay motor de audio propio (lo que suena se sintetiza en la vista web), modelos
ONNX ni intérprete Python. Las excepciones de seguridad deben corresponder a dependencias reales y revisarse.

La pila del enlace local está aprobada para el contrato del ADR-014. TLS usa ring; el llavero usa los almacenes
nativos de macOS y Windows y Secret Service en Linux. No se guarda una clave en texto plano si el llavero falla.
QR y descubrimiento no llevan registros de salud.

`if-addrs` 0.15 está aprobado como dependencia directa (MIT/BSD-3-Clause); ya formaba parte del árbol de
`mdns-sd`. Enumera interfaces locales sin sondear servidores externos. `net.rs` filtra las direcciones utilizables
y no expone nombres de interfaz, direcciones MAC ni identificadores del equipo.

`serde_json` activa `float_roundtrip` para interpretar los números del protocolo con precisión binary64
consistente con Dart. No añade otro paquete; la huella usa `sha2`, ya aprobado. En Mobile utiliza `crypto`,
que ya estaba declarado. Los vectores independientes cubren también decimales y subnormales.

`nb-suite` 1.1 se consume como exportación fijada por contenido en `src-tauri/vendor/nb-suite`, generada con el
perfil `copias` de `scripts/shared-export.mjs` de NB Hub (`--output|--check <dir> --perfil copias`) y comprobada con
su `verify.mjs`. Se activan `copias`, que añade `nb-backup` y sus dependencias criptográficas (bip39 CC0-1.0,
chacha20poly1305 y hkdf MIT/Apache-2.0), y `hub`, el acceso al host de NB Hub (keyring, zeroize y tokio, ya aprobados). `mesh` y `modelos` no se compilan
([NB Hub](hub.md#ecosistema-de-nb-hub-11)). El contrato local (`nb-protocol` y `nb-capability`) sale de esa misma
exportación: hasta el 24/12/2026 venía además una copia 1.0 aparte (`vendor/nb-shared`), y el binario enlazaba las dos
versiones del protocolo; la frecuencia compartida de copias hablaba con NB Hub por la vieja.

## Complementos de GStreamer en la AppImage

WebKitGTK reproduce el sonido con GStreamer y sus complementos no vienen con el motor.

| Qué | Dato |
|---|---|
| Qué viaja | Once complementos de `gstreamer`, `gst-plugins-base` y `gst-plugins-good` y el explorador `gst-plugin-scanner`. La lista cerrada, con el porqué de cada uno, está en `scripts/preparar-gstreamer.mjs` |
| Licencia | LGPL-2.1 o posterior, todos |
| Enlazado | Dinámico: GStreamer los carga en ejecución desde su carpeta, y se pueden sustituir |
| Qué no viaja | Nada de `gst-plugins-ugly` ni `gst-libav` (GPL). Tampoco decodificadores: la app no abre archivos de audio |
| Para qué | Que la Sala de calma suene en la AppImage sin instalar nada. El `.deb` y el `.rpm` declaran los del sistema |
