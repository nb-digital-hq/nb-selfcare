# Módulos de pantalla grande y tablas locales

> **Estado:** Aceptado.

## Contexto

El escritorio planifica y analiza; el teléfono captura. Cocina, plan semanal, lista de la compra, rutinas, carpeta
médica e importador necesitan datos propios sin alterar el esquema 9 compartido con NB SelfCare Mobile.

## Decisión

* El esquema 10 (`V10__escritorio.sql`) crea tablas `esc_*` con `IF NOT EXISTS`, registradas como locales en
  `sincronizacion/dominio-v1.json`. No viajan por el enlace.
* Las copias exportadas declaran el esquema 9: el teléfono las abre e ignora las tablas `esc_*`. Restaurar una copia
  del teléfono conserva las tablas `esc_*` del equipo.
* El catálogo de recetas (`semilla/recetas.json`) es obra del proyecto; sus cifras se calculan con la tabla de
  alimentos incorporada. Se busca con FTS5 en una base en memoria.
* El catálogo de ejercicios procede de `free-exercise-db` (dominio público) reducido por
  `scripts/generar-ejercicios.mjs`: 876 ejercicios con nombre en español, inglés y portugués
  (`semilla/ejercicios-nombres.json`). Solo viajan los nombres y los datos de músculos, equipo y nivel; las
  instrucciones y fotos del origen no se incluyen.
* Los PDF (hoja de consulta y resumen de vida) se generan en Rust con `pdf-writer` y las fuentes estándar del formato.
* Las rutinas envían sus días de entreno al protocolo semanal compartido (`protocol_plans.workout_slots_json`), en el
  formato del teléfono. La lista de la compra se exporta como texto con casillas.

* La lista de la compra y las rutinas **sí se ven en el teléfono** (1.1.0), pero no como registros sincronizados: el
  teléfono las pide con `POST /v1/acompanante` y devuelve solo las casillas marcadas. Las tablas `esc_*` siguen siendo
  locales y las 33 entidades compartidas no cambian ([contrato](../architecture/sync-contract.md#compra-y-rutinas)).

## Alternativas descartadas

Ampliar el esquema compartido (exigiría cambiar el teléfono a la vez) y descargar catálogos en tiempo de ejecución.

## Consecuencias

Las fotos de progreso se copian a `datos/fotos/` y no entran en la copia SQLite ni viajan al teléfono.
