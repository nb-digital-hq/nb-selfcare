# Sesiones guiadas con figura y sonido propios

> **Estado:** Aceptado.

## Contexto

Las rutinas eran una lista de nombres y las pausas, texto. Hacer un ejercicio que no se conoce exige verlo, pero las
fotos y los vídeos de catálogo pesan, no tienen siempre licencia clara y no se adaptan al tema ni al Modo Papel.

## Decisión

* Una **figura dibujada en código** enseña cada movimiento. `core/sesiones/figura.ts` define las articulaciones en dos
  posturas y calcula el recorrido; `Figura.svelte` lo pinta con los colores del tema.
* Un ejercicio solo lleva figura si hay un movimiento que lo enseña bien (`core/sesiones/ejercicios.ts`). Si no, se
  muestra su nombre: una postura equivocada es peor que ninguna.
* El sonido de la Sala de calma y de los avisos se **sintetiza** con Web Audio (`core/sesiones/sonido.ts`). No hay
  grabaciones ni descargas. Empieza solo cuando la persona lo pide.
* Los paisajes son trazados SVG (`core/sesiones/paisajes.ts`). Con «reducir movimiento» y en Modo Papel todo queda quieto.
* Una sesión terminada se guarda únicamente si la persona lo acepta, con el tiempo real.
* `scripts/exportar-movimientos.mjs` genera `assets/data/movimientos.json` de NB SelfCare Mobile: las dos apps enseñan
  la misma postura y la fuente es una sola.

## Alternativas descartadas

Vídeo o GIF por ejercicio (peso y licencia), Lottie (dependencia y archivos ajenos) y las fotos de `free-exercise-db`,
que no siguen el tema.

## Consecuencias

Añadir un movimiento es escribir dos posturas y volver a exportar. En Linux el sonido pasa por GStreamer, que la
AppImage lleva dentro ([dependencias](../architecture/dependency-policy.md#complementos-de-gstreamer-en-la-appimage)).
