#!/usr/bin/env node
/**
 * Capturas y vídeo de la documentación desde el webview real, exclusivamente con
 * el perfil sintético de QA. Inglés en la raíz, español en `es/` y portugués
 * en `pt/`, en WebP.
 *
 * La ventana se abre a pantalla completa en 2560×1440 con `GDK_SCALE=2` (1280×720
 * lógicos), sin bordes ni barras del sistema. El vídeo es una grabación continua
 * de la ventana (`x11grab`, 30 fps) mientras el recorrido usa la aplicación;
 * `NB_QA_VENTANA` lleva el identificador X11 de la ventana.
 */
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { verificarAislamiento } from './aislamiento.mjs';
import { Inspector, esperar } from './inspector.mjs';
import { sembrar } from './datos-demo.mjs';

const carpeta = verificarAislamiento();
const i = await Inspector.conectar();
const evaluar = (e) => i.evaluar(e);
/**
 * Nombre del archivo, espacio, subvista y, si hace falta, un gesto previo a la captura;
 * los nombres de archivo son los que publica NB Web.
 */
const RUTAS = [
  ['today', '/', null],
  ['food', '/comida', 'hoy'],
  ['nutrition', '/comida', 'nutricion'],
  ['kitchen', '/comida', 'cocina'],
  ['week', '/comida', 'semana'],
  ['body', '/cuerpo', 'cuerpo'],
  ['routines', '/cuerpo', 'rutinas', `document.querySelector('main .enlace-rutina').click()`],
  ['fasting', '/cuerpo', 'ayuno'],
  ['care', '/cuidado', 'cuidados'],
  ['medical-folder', '/cuidado', 'carpeta'],
  ['movement', '/movimiento', null],
  ['session', '/movimiento', null, `[...document.querySelectorAll('main article button, main section button')].find((b) => /Empezar rutina|Start workout|Começar treino/.test(b.innerText)).click()`],
  ['calm', '/calma', null],
  ['free', '/libre', null],
  ['year', '/anio', null],
  ['why', '/causas', 'patrones'],
  ['trends', '/causas', 'tendencias'],
  ['learn', '/causas', 'guia'],
  ['profile', '/perfil', null, `document.getElementById('perfil-objetivos')?.click()`],
  ['settings', '/ajustes', null]
];
// El vídeo recorre los cinco espacios y Perfil; las capturas, todas las subvistas.
const VIDEO = [
  ['/', null],
  ['/comida', 'hoy'],
  ['/comida', 'cocina'],
  ['/cuerpo', 'cuerpo'],
  ['/cuerpo', 'ayuno'],
  ['/cuidado', 'cuidados'],
  ['/movimiento', null],
  ['/calma', null],
  ['/libre', null],
  ['/anio', null],
  ['/causas', 'patrones'],
  ['/perfil', null]
];
const IDIOMAS = ['en', 'es', 'pt'];

async function hasta(expresion, ms = 15000) {
  const limite = Date.now() + ms;
  while (Date.now() < limite) {
    // Tras recargar, el inspector tarda un momento en volver a inyectar su script.
    if (await evaluar(expresion).catch(() => false)) return;
    await esperar(100);
  }
  throw new Error(`No se cumplió: ${expresion}`);
}
const invocar = (comando, args) =>
  evaluar(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)}).then(()=>true,(e)=>{throw new Error(${JSON.stringify(comando)}+': '+JSON.stringify(e))})`
  );
const ANCHO = 2560;
const ALTO = 1440;
const VENTANA = process.env.NB_QA_VENTANA;
if (!VENTANA) throw new Error('Falta NB_QA_VENTANA con el identificador X11 de la ventana');
function webp(destino, png) {
  execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', '-f', 'png_pipe', '-i', '-', '-vf', `scale=${ANCHO}:${ALTO}:flags=lanczos`, '-quality', '86', destino], {
    input: png
  });
}
async function fotograma() {
  const r = await i.enviar('Page.snapshotRect', {
    x: 0,
    y: 0,
    width: ANCHO / 2,
    height: ALTO / 2,
    coordinateSystem: 'Viewport',
    omitDeviceScaleFactor: false
  });
  return Buffer.from(r.dataURL.split(',')[1], 'base64');
}
/** Desplaza el área principal con suavidad, como lo haría una persona. */
async function recorrer(px) {
  await evaluar(`(document.querySelector('main').scrollBy({ top: ${px}, behavior: 'smooth' }), true)`);
  await esperar(1400);
}
async function navegar(ruta, vista = null) {
  if (await evaluar(`(location.pathname||'/')!==${JSON.stringify(ruta)}`)) {
    await evaluar(`document.querySelector('nav a[href="${ruta}"]').click()`);
    await hasta(`(location.pathname||'/')===${JSON.stringify(ruta)} && !!document.querySelector('main h1')`);
    await esperar(400);
  }
  if (vista) {
    const id = `${ruta.slice(1)}-${vista}`;
    await hasta(`!!document.getElementById(${JSON.stringify(id)})`);
    await evaluar(`document.getElementById(${JSON.stringify(id)}).click()`);
    await hasta(`new URLSearchParams(location.search).get('vista')===${JSON.stringify(vista)} && !document.querySelector('main .carga')`);
  }
  // Los avisos de lo que hizo la siembra no pertenecen a la captura.
  await evaluar(`(document.querySelectorAll('.pila .aviso .cerrar').forEach((b)=>b.click()), document.querySelector('main').scrollTop=0, true)`);
  if (ruta === '/perfil') {
    await hasta(`Array.from(document.querySelectorAll('main .identidad .foto img')).some((img) => img.complete && img.naturalWidth > 0)`);
  }
  await esperar(1100);
}
/** Los datos de ejemplo hablan el idioma de la captura. */
const EJEMPLOS = {
  es: ['Caminar 30 minutos', 'Leer 20 páginas', 'Estirar al despertar', 'Vitamina D', '1 cápsula', 'Tratamiento de demostración', 'Según indicación', 'Fuerza en casa', '¿Repito el análisis de glucosa en seis meses?', '¿Conviene seguir con la vitamina D en invierno?'],
  en: ['Walk for 30 minutes', 'Read 20 pages', 'Stretch on waking', 'Vitamin D', '1 capsule', 'Sample treatment', 'As directed', 'Strength at home', 'Should I repeat the glucose test in six months?', 'Should I keep taking vitamin D in winter?'],
  pt: ['Caminhar 30 minutos', 'Ler 20 páginas', 'Alongar ao acordar', 'Vitamina D', '1 cápsula', 'Tratamento de demonstração', 'Conforme indicação', 'Força em casa', 'Repito o exame de glicose em seis meses?', 'Convém continuar com a vitamina D no inverno?']
};
function traducirEjemplos(codigo) {
  const db = new DatabaseSync(join(carpeta, 'datos', 'nb-selfcare.sqlite'));
  db.exec('PRAGMA busy_timeout = 5000');
  try {
    for (const [tabla, columna] of [['custom_habits', 'name'], ['supplements_tracker', 'name'], ['supplements_tracker', 'dosage'], ['esc_rutinas', 'nombre'], ['esc_preguntas_consulta', 'texto']])
      for (const otro of Object.keys(EJEMPLOS))
        EJEMPLOS[otro].forEach((texto, n) => db.prepare(`UPDATE ${tabla} SET ${columna} = ? WHERE ${columna} = ?`).run(EJEMPLOS[codigo][n], texto));
  } finally {
    db.close();
  }
}
async function idioma(codigo) {
  traducirEjemplos(codigo);
  await invocar('guardar_preferencia', { clave: 'idioma', valor: codigo });
  await evaluar('setTimeout(() => location.reload(), 50) && true');
  await esperar(1500);
  await hasta(`document.documentElement.lang.startsWith(${JSON.stringify(codigo)}) && document.documentElement.dataset.style === 'material' && !!document.querySelector('nav a[href="/"]')`);
  await esperar(1200);
}

try {
  await hasta(`!!document.querySelector('.bienvenida form, main h1')`);
  // Un perfil nuevo se crea con un nombre de demostración; nunca se captura otro.
  if (await evaluar(`Boolean(document.querySelector('.bienvenida form'))`)) {
    await evaluar(
      `(()=>{const f=document.querySelector('.bienvenida form');const c=(selector,v)=>{const i=f.querySelector(selector);i.value=v;i.dispatchEvent(new Event('input',{bubbles:true}));};c('input[autocomplete="nickname"]','Demostración');c('input[type="date"]','1990-01-01');f.requestSubmit();})()`
    );
    // El asistente tiene varios pasos con valores de partida: se avanza hasta crear el perfil.
    for (let paso = 0; paso < 6 && (await evaluar(`Boolean(document.querySelector('.bienvenida form'))`)); paso++) {
      await esperar(400);
      await evaluar(`(document.querySelector('.bienvenida form')?.requestSubmit(), true)`);
    }
    await hasta(`!document.querySelector('.bienvenida') && !!document.querySelector('nav a[href="/"]')`);
  }
  // Datos sintéticos y libres de derechos para que las vistas no estén vacías.
  await sembrar({ carpeta, invocar, evaluar });
  await invocar('guardar_preferencia', { clave: 'tema', valor: 'selfcare_pulso_nocturno' });
  await invocar('guardar_preferencia', { clave: 'lenguaje', valor: 'material' });

  for (const codigo of IDIOMAS) {
    await idioma(codigo);
    const carpeta = codigo === 'en' ? 'docs/assets/screenshots' : `docs/assets/screenshots/${codigo}`;
    mkdirSync(carpeta, { recursive: true });
    for (const [nombre, ruta, vista, gesto] of RUTAS) {
      await navegar(ruta, vista);
      if (gesto) {
        await evaluar(gesto);
        if (nombre === 'routines') await hasta(`!!document.querySelector('main .constructor')`);
        await esperar(nombre === 'session' ? 2600 : 900);
      }
      const png = await fotograma();
      if (nombre === 'session') {
        await evaluar(`(document.querySelector('dialog[open] button').click(), true)`);
        await hasta(`!!document.querySelector('main h1') && !document.querySelector('dialog[open]')`);
      }
      webp(`${carpeta}/${nombre}.webp`, png);
      if (nombre === 'today') webp(`${carpeta}/demo-poster.webp`, png);
    }
    console.log(`Capturas: ${codigo}, ${RUTAS.length} vistas`);
  }

  mkdirSync('docs/assets/video', { recursive: true });
  for (const codigo of IDIOMAS) {
    const archivo = codigo === 'en' ? 'nb-selfcare-demo.mp4' : `nb-selfcare-demo-${codigo}.mp4`;
    await idioma(codigo);
    await navegar('/', null);
    const ffmpeg = spawn(
      'ffmpeg',
      ['-hide_banner', '-loglevel', 'error', '-f', 'x11grab', '-draw_mouse', '0', '-framerate', '30', '-window_id', VENTANA, '-i', process.env.DISPLAY ?? ':0', '-vf', 'crop=2560:1440:0:0,scale=1920:1080:flags=lanczos', '-c:v', 'libx264', '-preset', 'medium', '-crf', '26', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', '-an', '-y', `docs/assets/video/${archivo}`],
      { stdio: ['pipe', 'inherit', 'inherit'] }
    );
    const terminado = new Promise((resolve, reject) => {
      ffmpeg.once('error', reject);
      ffmpeg.once('exit', (c) => (c === 0 ? resolve() : reject(new Error(`ffmpeg terminó con ${c}`))));
    });
    await esperar(1500);
    for (const [ruta, vista] of VIDEO) {
      await navegar(ruta, vista);
      await esperar(1200);
      await recorrer(420);
      await recorrer(-420);
    }
    ffmpeg.stdin.write('q');
    ffmpeg.stdin.end();
    await terminado;
  }
  await idioma('es');
  console.log('Vídeo generado desde la aplicación real.');
} finally {
  i.cerrar();
}
