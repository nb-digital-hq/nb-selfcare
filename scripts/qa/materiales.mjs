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

verificarAislamiento();
const i = await Inspector.conectar();
const evaluar = (e) => i.evaluar(e);
const RUTAS = [
  ['today', '/'],
  ['food', '/comida'],
  ['body', '/cuerpo'],
  ['care', '/cuidado'],
  ['fasting', '/ayuno'],
  ['kitchen', '/cocina'],
  ['week', '/semana'],
  ['routines', '/rutinas'],
  ['why', '/causas'],
  ['medical-folder', '/carpeta'],
  ['learn', '/aprender'],
  ['profile', '/perfil'],
  ['settings', '/ajustes']
];
// El vídeo recorre los destinos principales; las capturas, todos.
const VIDEO = ['/', '/comida', '/cuidado', '/cocina', '/rutinas', '/causas', '/perfil'];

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
async function navegar(ruta) {
  await evaluar(`document.querySelector('nav a[href="${ruta}"]').click()`);
  await hasta(`(location.pathname||'/')===${JSON.stringify(ruta)} && !!document.querySelector('main h1')`);
  await evaluar(`(document.querySelector('main').scrollTop=0, true)`);
  await esperar(900);
}
async function idioma(codigo) {
  await invocar('guardar_preferencia', { clave: 'idioma', valor: codigo });
  await evaluar('setTimeout(() => location.reload(), 50) && true');
  await esperar(1500);
  await hasta(`document.documentElement.lang.startsWith(${JSON.stringify(codigo)}) && !!document.querySelector('nav a[href="/"]')`);
  await esperar(1200);
}

try {
  await hasta(`document.querySelector('h1')`);
  // Un perfil nuevo se crea con un nombre de demostración; nunca se captura otro.
  if (await evaluar(`document.querySelector('h1').textContent.includes('Un espacio')`)) {
    await evaluar(
      `(()=>{const f=document.querySelector('main form');const c=(t,v)=>{const l=[...f.querySelectorAll('label')].find(e=>e.textContent.includes(t));const i=l.querySelector('input');i.value=v;i.dispatchEvent(new Event('input',{bubbles:true}));};c('Nombre','Demostración');c('Fecha de nacimiento','1990-01-01');f.requestSubmit();})()`
    );
    await hasta(`!document.querySelector('h1').textContent.includes('Un espacio')`);
  }
  // Datos sintéticos y libres de derechos para que las vistas no estén vacías.
  for (const clave of ['Rolled oats', 'Whole milk', 'Ripe banana']) {
    await invocar('cocina_despensa', { clave, tiene: true });
  }
  await invocar('plan_rellenar', { dia: null });
  await invocar('pregunta_anotar', { texto: '¿Repito el análisis de glucosa?' });
  const hoy = new Date(Date.now() - new Date().getTimezoneOffset() * 60000).toISOString().slice(0, 10);
  await invocar('analitica_anotar', {
    resultado: { dia: hoy, marcador: 'glucosaAyunas', valor: 94, nota: null, referenciaVault: null }
  });
  await invocar('cafeina_tomar', { fuente: 'Café', mg: 95 });
  await invocar('digestion_anotar', { tipo: 4, molestia: 1, nota: null });

  for (const codigo of ['en', 'es']) {
    await idioma(codigo);
    const carpeta = codigo === 'en' ? 'docs/assets/screenshots' : 'docs/assets/screenshots/es';
    mkdirSync(carpeta, { recursive: true });
    for (const [nombre, ruta] of RUTAS) {
      await navegar(ruta);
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
    for (const ruta of VIDEO) {
      await navegar(ruta);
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
