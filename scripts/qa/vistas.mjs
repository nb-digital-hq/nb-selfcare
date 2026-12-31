#!/usr/bin/env node
/**
 * Capturas de todas las vistas en la aplicación real, con datos de demostración
 * aislados: los tres grupos de la barra lateral, Perfil y Ajustes, y después Hoy
 * y Ajustes con tema claro, tema de papel y los tres lenguajes de diseño.
 * Las capturas quedan en `test-results/vistas/` para revisarlas a ojo.
 */
import { verificarAislamiento } from './aislamiento.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { Inspector, esperar } from './inspector.mjs';
import { sembrar } from './datos-demo.mjs';

const salida = resolve('test-results/vistas');
mkdirSync(salida, { recursive: true });
const carpeta = verificarAislamiento();
const inspector = await Inspector.conectar();
const evaluar = (e) => inspector.evaluar(e);
async function hasta(expresion, ms = 15000) {
  const limite = Date.now() + ms;
  while (Date.now() < limite) {
    // Tras recargar, el inspector tarda un momento en volver a inyectar su script.
    if (await evaluar(expresion).catch(() => false)) return;
    await esperar(100);
  }
  throw new Error(`No se cumplió: ${expresion}`);
}
async function captura(nombre) {
  const r = await inspector.enviar('Page.snapshotRect', {
    x: 0,
    y: 0,
    width: 1280,
    height: 820,
    coordinateSystem: 'Viewport',
    omitDeviceScaleFactor: true
  });
  writeFileSync(join(salida, `${nombre}.png`), Buffer.from(r.dataURL.split(',')[1], 'base64'));
}
async function ir(ruta) {
  await evaluar(`document.querySelector('a[href="${ruta}"]').click()`);
  await hasta(`(location.pathname||'/')===${JSON.stringify(ruta)} && !!document.querySelector('main h1')`);
  await esperar(900);
}
const invocar = (comando, args) =>
  evaluar(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)}).then(()=>true,(e)=>{throw new Error(${JSON.stringify(comando)}+': '+JSON.stringify(e))})`);

// La aplicación vuelve a la última ruta visitada: tras la bienvenida puede abrir Perfil.
await hasta(`document.querySelector('.bienvenida form, main h1')`);
await inspector.instalarCapturaDeErrores();
if (await evaluar(`Boolean(document.querySelector('.bienvenida form'))`)) {
  await evaluar(`(()=>{const f=document.querySelector('.bienvenida form');const c=(selector,v)=>{const i=f.querySelector(selector);i.value=v;i.dispatchEvent(new Event('input',{bubbles:true}));};c('input[autocomplete="nickname"]','Demostración');c('input[type="date"]','1990-01-01');f.requestSubmit();})()`);
  // La bienvenida tiene portada y tres pasos: cada envío avanza uno y el último crea el perfil.
  for (let paso = 0; paso < 6 && (await evaluar(`Boolean(document.querySelector('.bienvenida form'))`)); paso++) {
    await esperar(300);
    await evaluar(`(document.querySelector('.bienvenida form')?.requestSubmit(), true)`);
  }
  await hasta(`!document.querySelector('.bienvenida') && !!document.querySelector('nav a[href="/"]')`);
  await evaluar(`(document.querySelector('nav a[href="/"]').click(), true)`);
  await hasta(`document.querySelector('main h1')?.textContent.includes('Demostración')`);
}
await sembrar({ carpeta, invocar, evaluar });
await evaluar(`(document.querySelectorAll('.pila .aviso .cerrar').forEach((b)=>b.click()), true)`);

async function sub(espacio, id) {
  await evaluar(`document.getElementById(${JSON.stringify(`${espacio}-${id}`)}).click()`);
  await hasta(`new URLSearchParams(location.search).get('vista')===${JSON.stringify(id)} && !document.querySelector('main .carga')`);
  await esperar(900);
}
for (const ruta of ['/', '/comida', '/cuerpo', '/cuidado', '/movimiento', '/calma', '/libre', '/anio', '/causas', '/perfil', '/ajustes']) {
  await ir(ruta);
  if (ruta === '/perfil') {
    await evaluar(`document.getElementById('perfil-objetivos')?.click()`);
    await esperar(400);
  }
  await captura(`es${ruta === '/' ? '-hoy' : ruta.replace('/', '-')}`);
}
// Las subvistas de cada espacio, por sus pestañas reales.
for (const [espacio, ids] of [
  ['comida', ['hoy', 'nutricion', 'cocina', 'semana']],
  ['cuerpo', ['cuerpo', 'rutinas', 'ayuno']],
  ['cuidado', ['cuidados', 'carpeta']],
  ['causas', ['patrones', 'tendencias', 'guia']]
]) {
  await ir(`/${espacio}`);
  for (const id of ids) {
    await sub(espacio, id);
    await captura(`es-${espacio}-${id}`);
  }
}
await ir('/comida');
await sub('comida', 'cocina');
await evaluar(`document.querySelector('.rejilla .tarjeta')?.click()`);
await esperar(900);
await captura('es-comida-cocina-receta');
await ir('/cuerpo');
await sub('cuerpo', 'rutinas');
// La rutina sembrada muestra el estudio con bloques, mapa y equilibrio, no vacío.
await evaluar(`document.querySelector('main .enlace-rutina')?.click()`);
await esperar(900);
await captura('es-cuerpo-rutinas-estudio');

for (const [lenguaje, tema] of [
  ['material', 'selfcare_lino_carmesi'],
  ['cupertino', 'selfcare_pulso_nocturno'],
  ['fluent', 'personal_papel_perla']
]) {
  await invocar('guardar_preferencia', { clave: 'lenguaje', valor: lenguaje });
  await invocar('guardar_preferencia', { clave: 'tema', valor: tema });
  await evaluar('setTimeout(() => location.reload(), 50) && true');
  await esperar(1500);
  await hasta(`!!document.querySelector('nav a[href="/"]')`);
  await esperar(1200);
  await ir('/');
  await captura(`${lenguaje}-${tema}-hoy`);
  await ir('/ajustes');
  await captura(`${lenguaje}-${tema}-ajustes`);
}
await invocar('guardar_preferencia', { clave: 'lenguaje', valor: 'material' });
await invocar('guardar_preferencia', { clave: 'tema', valor: 'selfcare_pulso_nocturno' });
for (const idioma of ['en', 'pt']) {
  await invocar('guardar_preferencia', { clave: 'idioma', valor: idioma });
  await evaluar('setTimeout(() => location.reload(), 50) && true');
  await esperar(1500);
  await hasta(`!!document.querySelector('nav a[href="/"]')`);
  await esperar(1200);
  for (const ruta of ['/', '/comida', '/cuerpo', '/cuidado', '/movimiento', '/calma', '/libre', '/anio', '/causas', '/perfil', '/ajustes']) {
    await ir(ruta);
    await captura(`${idioma}${ruta === '/' ? '-hoy' : ruta.replace('/', '-')}`);
  }
}
await invocar('guardar_preferencia', { clave: 'idioma', valor: 'es' });
await invocar('guardar_preferencia', { clave: 'tema', valor: 'selfcare_pulso_nocturno' });
await invocar('guardar_preferencia', { clave: 'lenguaje', valor: 'material' });
await evaluar('setTimeout(() => location.reload(), 50) && true');
await esperar(1500);
await hasta(`document.documentElement.lang === 'es'`);
const errores = await inspector.errores();
writeFileSync(join(salida, 'errores.json'), `${JSON.stringify(errores, null, 2)}\n`);
console.log(`Capturas en ${salida}; errores de JavaScript: ${errores.length}`);
inspector.cerrar();
