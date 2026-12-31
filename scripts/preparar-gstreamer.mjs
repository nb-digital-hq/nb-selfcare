#!/usr/bin/env node
/**
 * Prepara los complementos de GStreamer que viajan dentro del AppImage.
 *
 * La Sala de calma genera su sonido con Web Audio, y WebKitGTK lo entrega al sistema con
 * GStreamer: sin él dentro del AppImage, la sesión seguiría en silencio. El complemento de
 * `linuxdeploy` copiaría **todos** los del sistema, incluidos los GPL (`-ugly`, `-libav`),
 * así que se le da una carpeta con la lista cerrada de abajo: solo `gstreamer`, `-base` y
 * `-good`, LGPL-2.1 o posterior y cargados dinámicamente. El mismo método que NB Books.
 *
 * Deja los complementos y el explorador en `target/gstreamer` y dice las dos variables que
 * lee `linuxdeploy`. Falla si falta alguno: el AppImage arrancaría y no sonaría.
 *
 * Uso: node scripts/preparar-gstreamer.mjs
 */

import {
  appendFileSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  rmSync
} from 'node:fs';
import { join, resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..');
const DESTINO = join(
  process.env.CARGO_TARGET_DIR ?? join(ROOT, 'src-tauri/target'),
  'gstreamer'
);

/**
 * Los complementos que la aplicación usa, y para qué. Añadir uno exige comprobar
 * de qué paquete viene: solo `gstreamer`, `-base` y `-good`.
 */
const NECESARIOS = {
  coreelements: 'los elementos básicos de cualquier tubería',
  app: 'appsrc y appsink, por donde WebKit entrega el audio',
  playback: 'playbin y decodebin, que WebKit comprueba al arrancar',
  typefindfunctions: 'averiguar qué formato es cada archivo',
  audioconvert: 'convertir entre formatos de muestra',
  audioresample: 'cambiar la frecuencia de muestreo',
  volume: 'el volumen',
  audiofx: 'los filtros que WebKit busca al arrancar',
  autodetect: 'elegir la salida de audio del sistema',
  pulseaudio: 'la salida por PulseAudio o PipeWire',
  alsa: 'la salida por ALSA, cuando no hay servidor de sonido'
};

const CARPETAS = [
  process.env.GST_PLUGIN_SYSTEM_PATH,
  '/usr/lib/x86_64-linux-gnu/gstreamer-1.0',
  '/usr/lib/aarch64-linux-gnu/gstreamer-1.0',
  '/usr/lib64/gstreamer-1.0',
  '/usr/lib/gstreamer-1.0'
].filter(Boolean);

const EXPLORADORES = [
  '/usr/lib/x86_64-linux-gnu/gstreamer1.0/gstreamer-1.0/gst-plugin-scanner',
  '/usr/lib/aarch64-linux-gnu/gstreamer1.0/gstreamer-1.0/gst-plugin-scanner',
  '/usr/libexec/gstreamer-1.0/gst-plugin-scanner',
  '/usr/lib/gstreamer-1.0/gst-plugin-scanner'
];

const origen = CARPETAS.find((c) => existsSync(join(c, 'libgstcoreelements.so')));
if (!origen) {
  console.error('No se encuentra la carpeta de complementos de GStreamer del sistema.');
  console.error(`Buscada en: ${CARPETAS.join(', ')}`);
  process.exit(1);
}
const explorador = EXPLORADORES.find((e) => existsSync(e));
if (!explorador) {
  console.error(
    'No se encuentra gst-plugin-scanner, que GStreamer necesita para cargar complementos.'
  );
  process.exit(1);
}

rmSync(DESTINO, { recursive: true, force: true });
const complementos = join(DESTINO, 'plugins');
const ayudantes = join(DESTINO, 'helpers');
mkdirSync(complementos, { recursive: true });
mkdirSync(ayudantes, { recursive: true });

const faltan = [];
for (const nombre of Object.keys(NECESARIOS)) {
  const archivo = `libgst${nombre}.so`;
  const de = join(origen, archivo);
  if (!existsSync(de)) {
    faltan.push(`${archivo} (${NECESARIOS[nombre]})`);
    continue;
  }
  copyFileSync(de, join(complementos, archivo));
}
if (faltan.length > 0) {
  console.error('\nFaltan complementos de GStreamer en el sistema que construye:\n');
  for (const f of faltan) console.error(`  ${f}`);
  console.error(
    '\nSin ellos el AppImage arrancaría y no sonaría. Instala gst-plugins-base y -good.\n'
  );
  process.exit(1);
}
copyFileSync(explorador, join(ayudantes, 'gst-plugin-scanner'));

const variables = [`GSTREAMER_PLUGINS_DIR=${complementos}`, `GSTREAMER_HELPERS_DIR=${ayudantes}`];
if (process.env.GITHUB_ENV) {
  appendFileSync(process.env.GITHUB_ENV, `${variables.join('\n')}\n`);
}
console.log(
  `GStreamer: ${Object.keys(NECESARIOS).length} complementos de ${origen}, y el explorador.`
);
for (const v of variables) console.log(v);
