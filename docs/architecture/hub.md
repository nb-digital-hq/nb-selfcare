# Distribución con NB Hub

> **Estado:** Implementado.

El [ADR-013](../adr/013-hub-distribution.md) define la integración. Hub detecta y abre el ejecutable,
verifica el catálogo editorial con la clave pública de SelfCare y administra únicamente los binarios del tar Linux
x86_64. `nb.selfcare` es el propietario; no se anuncia un recurso de salud ni un enlace de capacidades al host.

El paquete administrado tiene raíz `usr/`, ejecutable `bin/nb-selfcare`, licencia, NOTICE, avisos de terceros y
entrada de escritorio. Su contrato es `selfcare_linux_v1`. La marca del gestor vive en `usr/bin/` y no se
exporta en las copias personales. Los datos y su migración permanecen en las rutas estándar de SelfCare.

Rust detecta la marca junto al ejecutable canónico e informa `gestionadaPorHub` por el comando `salud`.
La interfaz muestra quién administra las actualizaciones. Ambas operaciones independientes, buscar e instalar,
comprueban la autoridad antes de consultar la red. La presencia de una marca dañada también bloquea su uso.

## Catálogo editorial

`node scripts/catalogo-hub.mjs <bundle> <salida> [unix-seconds]` reúne los cuatro formatos, sus firmas,
tamaños y SHA-256. Los nombres de publicación usan puntos en lugar de espacios, conservando los bytes firmados.
Solo el tar declara gestión administrada. También genera `latest.json` para el actualizador independiente, con el mismo tar y firma. No inventa
entradas Windows/macOS sin sus paquetes. El JSON de catálogo esquema 1 caduca a los catorce días y se firma por separado
con la clave de SelfCare. Generar el catálogo no lo publica ni habilita ninguna conexión.

La clave privada no entra en argumentos, repositorio ni salida. El catálogo se publica con cada versión
([publicación](../developer/releases.md)).

## Comprobación en Linux

El catálogo y el tar firmados pasaron el verificador de propietario, el almacén de metadatos, la caché y el
gestor de instalación reales. La retirada comprobó que SQLite externo al almacén se conserva. En la ventana
de Hub se comprobaron las tres tarjetas, la detección de SelfCare administrado, apertura mediante su
botón, proceso con perfil aislado y retirada confirmada conservando la base. El host pasó autenticación,
permisos, renovación y revocación; SelfCare no añadió recursos de salud al catálogo de capacidades.

Windows y macOS no se han comprobado en un equipo real.

## Inicio con el sistema

El autoinicio independiente conserva la ruta del ejecutable actual. El almacén de Hub usa rutas por
versión; sustituir y retirar una copia puede dejar esa referencia antigua. Por eso una copia administrada no crea
entradas de inicio de sesión; `inicio_con_sistema` lo rechaza y Ajustes lo explica, aunque permite retirar una entrada previa. La
instalación independiente conserva el autoinicio. Hub no modifica las preferencias privadas de SelfCare.

## NB Hub en segundo plano

Mientras NB SelfCare está abierta, `vigia_hub` mantiene NB Hub en marcha sin ventana, como un lanzador: si Hub está
instalado y no corre, lo arranca con `--segundo-plano`, y si se cierra a la fuerza lo vuelve a arrancar. Solo respeta
el cierre hecho desde «Salir de NB Hub» y espera mientras Hub se actualiza. Sin Hub instalado no hace nada: NB SelfCare
funciona completa por su cuenta. El acuerdo entre ambos (carpeta compartida, cerrojo y marcas) está descrito en el
contrato de residencia de NB Hub.

## Ecosistema de NB Hub 1.1

Contrato: `integracion-suite.md` de NB Hub (versión `nb_suite::CONTRATO = "1.1"`). Módulos en `src-tauri/src/suite.rs`,
`copia_cifrada.rs`, `puentes.rs` y `precios_capital.rs`.

| Pieza | Qué hace NB SelfCare |
|---|---|
| Buzón del tablero | Publica `nb.selfcare.json` cuando cambian los datos (recálculo cada 3 s, como mucho una escritura por cambio): `metas` (`nombre`, `progreso`, `objetivo`, `unidad`: calorías, proteína, agua y sueño), `habitosHoy`, `copia` y, como campos añadidos, `anillo` (`progreso` 0–1 y sus `partes`), `rachaDias` y `ayunoHoras`. Acciones: `abrir` y `buscar`. |
| Órdenes | Sondeo cada 500 ms. `abrir` acepta una ruta `nb-selfcare://<sección>?…` o un texto; solo secciones de una lista cerrada. Una orden de más de dos minutos se descarta. La ventana se muestra y navega por el evento `suite:abrir`. |
| NB Spotlight | Responde con alimentos, recetas y ejercicios del catálogo local con la forma del contrato `nb-selfcare://<vista>/<id>` (`comida/…`, `cocina/…`, `rutinas/…`); `abrir` recibe `{"ruta": "nb-selfcare://…"}`, valida la vista contra una lista cerrada y descarta espacios y controles. |
| Agenda de Vida | `datos.agenda`: chequeos preventivos activos con próxima fecha (día completo), el ayuno en curso con su fin previsto y, solo si se activa, las tomas pendientes del día con título genérico. |
| Copias `.nbbackup` | Característica `copias`: `nb_backup::automatico` con la clave de app `nb.selfcare` (`ClaveApp`, llavero `NB Backup App v1`, cuenta `nb.selfcare`), la frecuencia de la copia automática y cinco copias conservadas en una carpeta elegida. La clave se pide a NB Hub con `nb_suite::acceso::clave_app` (característica `hub`, concesión que NB Hub deja en el llavero al vincular NB SelfCare) antes de cada copia que la necesite y con el botón «Pedir la clave a NB Hub»; se guarda en el llavero propio para funcionar sin NB Hub. Como respaldo manual se pega la clave (64 hexadecimales) o la frase de la Llave Soberana, de la que solo se guarda la clave derivada. NB Hub abre estas copias con la frase. |
| Presencia | Al arrancar publica `nb-digital/apps/nb.selfcare.json` con `nb_suite::presencia::anunciar_en` y lee la de las demás con `presencia::leer_en` (`NB_SUITE_DIR` sustituye la carpeta). |
| Puentes con apps | `nb-digital/puentes/`: lee `nb.capital/precios-v1.json` y publica `nb.selfcare/compra-v1.json`, `sesiones-v1.json` y `lecturas-v1.json` (esquema 1, `propietario: "nb.selfcare"`). Todo opcional y solo con la otra app instalada. |

Sin NB Hub no cambia nada: el buzón es una carpeta local que nadie lee. Un perfil de prueba (`NB_SELFCARE_TEST_DIR`)
no publica en el buzón real salvo que `NB_TABLERO_DIR` apunte a otro sitio, y busca los puentes dentro del perfil.

### Detección de las otras apps

* **NB Capital** (señal del ADR-017 de NB Capital): el archivo de presencia `nb-digital/apps/nb.capital.json`
  (esquema 1, `app` = `nb.capital`), válido solo si su `ejecutable` es una ruta absoluta que existe. El registro de
  instalaciones de NB Hub sería la primera señal, pero hoy solo administra NB Sound y NB Books.
* **NB Sound** (ADR-023 de NB Sound): solo su archivo de presencia `nb-digital/apps/nb.sound.json`, con la misma
  regla del `ejecutable`.
* **NB Books:** su archivo de presencia en `nb-digital/apps/` si existe; si no, su carpeta de datos
  (`nb-sound`, `nb-books` en `$XDG_DATA_HOME`; `NB Sound`, `NB Books` en `%APPDATA%` o `~/Library/Application
  Support`) o su carpeta en `nb-digital/puentes/`.
* **NB Hub:** `nb-digital/hub` o la carpeta del tablero.

Sin la señal el interruptor queda apagado y deshabilitado. Si la señal cae con la función encendida, el sondeo de
la suite (cada 10 s) la apaga, retira lo publicado y la lista de la compra vuelve a los precios anotados. No se
buscan ejecutables en el `PATH`.

### Qué debe hacer cada app

| App | Archivo | Uso esperado |
|---|---|---|
| NB Capital | Publica `nb.capital/precios-v1.json` (ADR-017 de NB Capital), `nb.capital/metas-v1.json` (`metas[{clave, titulo, porcentaje, fechaLimite}]`, sin montos; NB SelfCare las muestra en Ajustes → NB Hub si se activa) y su presencia en `apps/nb.capital.json`. Lee `nb.selfcare/compra-v1.json`: `semana`, `total`, `moneda`, `sinPrecio`, `porCategoria[{categoria, costo}]`. | Mostrar el costo estimado de la compra frente al presupuesto de comida. |
| NB Sound | Publica `apps/nb.sound.json` y `nb.sound/escucha-v1.json` (`esquema` 1, `propietario`, `minutosHoy`, `rachaDias`, `actualizado`); si se activa, NB SelfCare cuenta 10 minutos o más de hoy como un hábito más en `habitosHoy` (y lo publica en `musicaHoy`), ignorando un archivo de otro día. Lee `nb.selfcare/sesiones-v1.json`: `sesiones[{id, tipo (entrenamiento, respiracion, pausa), nombre, minutos, energia (alta, media, baja)}]`, `ayunoEnCurso`. | Proponer o generar listas por sesión. |
| NB Books | Debería publicar `apps/nb.books.json`. Lee `nb.selfcare/lecturas-v1.json`: `temas[{clave, nombre}]` con claves `habitos`, `nutricion`, `ayuno`, `sueno`, `prevencion`, `ejercicio`. | Proponer lecturas de su biblioteca por tema. |
| NB Hub | Muestra `metas`, `habitosHoy`, `copia` y reúne `agenda`. | Mostrar `anillo` y `rachaDias` y abrir los resultados de Spotlight con la orden `abrir` y su `accion`. |

### Huecos del contrato 1.1

* **Modelos.** NB SelfCare no usa modelos de IA (ADR-002): `modelos` no se compila.
* **Móvil.** NB SelfCare Mobile expone el proveedor `com.nb.selfcare.suite` (tablero, Spotlight, órdenes y copias
  `.nbexport`); los puentes con NB Capital, NB Sound y NB Books son solo de escritorio porque esas apps no tienen
  aún un proveedor equivalente en el teléfono (NB Sound Mobile ofrece `playlists`, pendiente de usar).
* **NB Mesh.** Con `nb_suite::acceso` el canal de datos ya es viable sin nodo propio (`enviar_mesh`/`recibir_mesh`
  por `nb.selfcare/goals.sync`), pero aún no hay quien lo consuma: NB SelfCare Mobile no habla NB Mesh y sincroniza
  metas y hábitos por su enlace propio (ADR-014). Se compila `hub` (acceso) y no `mesh` (nodo propio, solo NB Hub).

## Hitos para la futura Línea de Vida

`hitos.rs` sabe reunir hitos de cuidado, movimiento, calma y hábitos (primer día, 10, 50, 100, 365 y 1000) para la
Línea de Vida de NB Memory. **Está apagado y sin interfaz**: no escribe nada mientras la preferencia interna no sea
`true`, y la interfaz no puede cambiarla. Los hitos nunca llevan peso, medidas, tratamientos, síntomas, diario ni nada
de Libre.
