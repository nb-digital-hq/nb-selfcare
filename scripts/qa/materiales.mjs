#!/usr/bin/env node
/**
 * Capturas y vídeo de la documentación desde el webview real, exclusivamente con
 * el perfil sintético de QA. Inglés en la raíz y español en `es/`, en WebP, como
 * en el resto de la suite.
 */
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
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
  ['routines', '/cuerpo', 'rutinas', `document.querySelector('main .enlace-rutina')?.click()`],
  ['fasting', '/cuerpo', 'ayuno'],
  ['care', '/cuidado', 'cuidados'],
  ['medical-folder', '/cuidado', 'carpeta'],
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
  ['/cuidado', 'carpeta'],
  ['/causas', 'patrones'],
  ['/perfil', null]
];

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
function webp(destino, png) {
  execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', '-f', 'png_pipe', '-i', '-', '-vf', 'scale=1280:820:flags=lanczos', '-quality', '82', destino], {
    input: png
  });
}
async function fotograma() {
  const r = await i.enviar('Page.snapshotRect', {
    x: 0,
    y: 0,
    width: 1280,
    height: 820,
    coordinateSystem: 'Viewport',
    omitDeviceScaleFactor: true
  });
  return Buffer.from(r.dataURL.split(',')[1], 'base64');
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
  await esperar(1100);
}
async function idioma(codigo) {
  await invocar('guardar_preferencia', { clave: 'idioma', valor: codigo });
  await evaluar('setTimeout(() => location.reload(), 50) && true');
  await esperar(1500);
  await hasta(`document.documentElement.lang.startsWith(${JSON.stringify(codigo)}) && !!document.querySelector('nav a[href="/"]')`);
  await esperar(1200);
}

try {
  await hasta(`document.querySelector('.bienvenida form, main h1')`);
  // Un perfil nuevo se crea con un nombre de demostración; nunca se captura otro.
  if (await evaluar(`Boolean(document.querySelector('.bienvenida form'))`)) {
    await evaluar(
      `(()=>{const f=document.querySelector('.bienvenida form');const c=(selector,v)=>{const i=f.querySelector(selector);i.value=v;i.dispatchEvent(new Event('input',{bubbles:true}));};c('input[autocomplete="nickname"]','Demostración');c('input[type="date"]','1990-01-01');f.requestSubmit();})()`
    );
    await hasta(`!document.querySelector('.bienvenida') && !!document.querySelector('nav a[href="/"]')`);
  }
  // Datos sintéticos y libres de derechos para que las vistas no estén vacías.
  await sembrar({ carpeta, invocar, evaluar });

  for (const codigo of ['en', 'es']) {
    await idioma(codigo);
    const carpeta = codigo === 'en' ? 'docs/assets/screenshots' : 'docs/assets/screenshots/es';
    mkdirSync(carpeta, { recursive: true });
    for (const [nombre, ruta, vista, gesto] of RUTAS) {
      await navegar(ruta, vista);
      if (gesto) {
        await evaluar(gesto);
        await esperar(900);
      }
      const png = await fotograma();
      webp(`${carpeta}/${nombre}.webp`, png);
      if (nombre === 'today') webp(`${carpeta}/demo-poster.webp`, png);
    }
    console.log(`Capturas: ${codigo}, ${RUTAS.length} vistas`);
  }

  mkdirSync('docs/assets/video', { recursive: true });
  for (const [codigo, archivo] of [
    ['en', 'nb-selfcare-demo.mp4'],
    ['es', 'nb-selfcare-demo-es.mp4']
  ]) {
    await idioma(codigo);
    const ffmpeg = spawn(
      'ffmpeg',
      ['-hide_banner', '-loglevel', 'error', '-f', 'image2pipe', '-vcodec', 'png', '-r', '2', '-i', '-', '-vf', 'scale=1280:820:flags=lanczos', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-r', '24', '-movflags', '+faststart', '-y', `docs/assets/video/${archivo}`],
      { stdio: ['pipe', 'inherit', 'inherit'] }
    );
    const terminado = new Promise((resolve, reject) => {
      ffmpeg.once('error', reject);
      ffmpeg.once('exit', (c) => (c === 0 ? resolve() : reject(new Error(`ffmpeg terminó con ${c}`))));
    });
    for (const [ruta, vista] of VIDEO) {
      await navegar(ruta, vista);
      for (let n = 0; n < 6; n++) {
        if (!ffmpeg.stdin.write(await fotograma())) await new Promise((r) => ffmpeg.stdin.once('drain', r));
        await esperar(350);
      }
    }
    ffmpeg.stdin.end();
    await terminado;
  }
  await idioma('es');
  console.log('Vídeo generado desde la aplicación real.');
} finally {
  i.cerrar();
}
