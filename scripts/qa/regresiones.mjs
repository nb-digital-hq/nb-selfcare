#!/usr/bin/env node
/** Pruebas de errores reales de almacenamiento y concurrencia, solo en datos temporales. */
import assert from 'node:assert/strict';
import {DatabaseSync} from 'node:sqlite';
import {join} from 'node:path';
import {verificarAislamiento} from './aislamiento.mjs';
import {Inspector,esperar} from './inspector.mjs';
import { NOMBRE_DEMO } from './datos-demo.mjs';
const carpeta=verificarAislamiento();const i=await Inspector.conectar();
const db=new DatabaseSync(join(carpeta,'datos','nb-selfcare.sqlite'));
let bloqueada=false;
async function hasta(expresion){for(let n=0;n<120;n++){if(await i.evaluar(expresion))return;await esperar(100);}throw new Error('No se cumplió: '+expresion);}
const contenidoPorRuta = {
  '/': 'main .cabecera-vista h1',
  '/perfil': '#perfil-objetivos',
  '/ajustes': '#ajuste-red',
  '/comida': '#comida-hoy',
  '/cuidado': '#cuidado-cuidados',
  '/cuerpo': '#cuerpo-cuerpo',
  '/causas': '#causas-patrones'
};
async function navegar(ruta) {
  await i.evaluar(`document.querySelector('nav a[href="${ruta}"]').click()`);
  await hasta(`location.pathname === ${JSON.stringify(ruta)} &&
    Boolean(document.querySelector(${JSON.stringify(contenidoPorRuta[ruta])})) &&
    !document.querySelector('main .carga')`);
}
async function limpiarAvisos(){await i.evaluar(`document.querySelectorAll('.aviso .cerrar').forEach(b=>b.click())`);}
const campo=(etiqueta,valor)=>`(()=>{const f=document.querySelector('main form');const e=[...f.querySelectorAll('label')].find(l=>l.textContent.includes(${JSON.stringify(etiqueta)})).querySelector('input');e.value=${JSON.stringify(String(valor))};e.dispatchEvent(new Event('input',{bubbles:true}));})()`;
try{
 await i.instalarCapturaDeErrores();
 await navegar('/perfil');await i.evaluar(`document.getElementById('perfil-objetivos')?.click()`);await esperar(250);await hasta(`document.querySelector('main input')?.value===${JSON.stringify(NOMBRE_DEMO)}`);
 await i.evaluar(campo('Nombre','Borrador sin guardar'));
 await i.evaluar(`window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:'datos:cambio',payload:null})`);
 await esperar(900);
 assert.equal(await i.evaluar(`document.querySelector('main input').value`),'Borrador sin guardar');
 await navegar('/comida');await navegar('/perfil');await i.evaluar(`document.getElementById('perfil-objetivos').click()`);
 await hasta(`document.querySelector('main input')?.value===${JSON.stringify(NOMBRE_DEMO)}`);
 console.log('Correcto: un cambio de datos respeta lo que se está escribiendo y, al volver, el formulario trae lo confirmado');
 await navegar('/ajustes');await i.evaluar(`document.getElementById('ajuste-red').click()`);await hasta(`![...document.querySelectorAll('label.check')].find(l=>l.textContent.includes('Permitir conexiones autorizadas')).querySelector('input').disabled`);await limpiarAvisos();
 db.exec('BEGIN IMMEDIATE');bloqueada=true;
 await i.evaluar(`(()=>{const e=[...document.querySelectorAll('label.check')].find(l=>l.textContent.includes('Permitir conexiones autorizadas')).querySelector('input');if(e.checked)throw new Error('La prueba exige red apagada');e.click();})()`);
 await hasta(`document.querySelector('.aviso[data-clase="error"]')`);
 assert.equal(await i.evaluar(`[...document.querySelectorAll('label.check')].find(l=>l.textContent.includes('Permitir conexiones autorizadas')).querySelector('input').checked`),false);
 db.exec('ROLLBACK');bloqueada=false;
 const politica=await i.evaluar(`window.__TAURI_INTERNALS__.invoke('politica_red')`);assert.equal(politica.general,false);
 console.log('Correcto: una escritura bloqueada no activa la red ni deja el interruptor encendido');
 await limpiarAvisos();
 await navegar('/comida');await i.evaluar(`document.getElementById('comida-hoy').click()`);await hasta(`document.querySelector('.anadir-momento:not([disabled])')`);await i.evaluar(`document.querySelector('.anadir-momento').click()`);await hasta(`new URLSearchParams(location.search).get('vista')==='catalogo' && [...document.querySelectorAll('#comida-contenido button')].some(b=>b.textContent.trim()==='Describe tu comida')`);await i.evaluar(`[...document.querySelectorAll('#comida-contenido button')].find(b=>b.textContent.trim()==='Describe tu comida').click()`);await hasta(`!!document.querySelector('dialog.cajon textarea')`);
 db.exec('BEGIN IMMEDIATE');bloqueada=true;
 await i.evaluar(`(()=>{window.__scQaEscritores=Promise.all(Array.from({length:4},()=>window.__TAURI_INTERNALS__.invoke('guardar_preferencia',{clave:'escala',valor:100}))).catch(e=>{window.__scQaErrorEscritores=e.code;});return true;})()`);await esperar(200);
 await i.evaluar(`(()=>{const e=document.querySelector('textarea');e.value='150 g de arroz';e.dispatchEvent(new Event('input',{bubbles:true}));e.closest('form').requestSubmit();})()`);await esperar(150);
 await i.evaluar(`(()=>{const e=document.querySelector('textarea');e.value='100 g de pollo';e.dispatchEvent(new Event('input',{bubbles:true}));})()`);
 db.exec('ROLLBACK');bloqueada=false;await i.evaluar('window.__scQaEscritores');await esperar(500);
 assert.equal(await i.evaluar(`window.__scQaErrorEscritores??null`),null);
 assert.equal(await i.evaluar(`[...document.querySelectorAll('dialog.cajon button')].some(b=>b.textContent.trim()==='Confirmar y registrar')`),false);
 assert.equal(await i.evaluar(`document.querySelectorAll('.aviso[data-clase="error"]').length`),0);
 console.log('Correcto: una propuesta de comida tardía no confirma un texto que ya cambió');
 await navegar('/perfil');await i.evaluar(`document.getElementById('perfil-objetivos')?.click()`);await esperar(250);await i.evaluar(`document.getElementById('perfil-salud').click()`);
 await i.evaluar(`(()=>{const f=document.querySelector('main form');const grupo=[...f.querySelectorAll('fieldset')].find(e=>e.querySelector('legend')?.textContent==='Aparatos de medición');for(const l of grupo.querySelectorAll('label')){if(l.textContent.includes('Presión arterial')||l.textContent.includes('Oxígeno')){const c=l.querySelector('input');if(!c.checked)c.click();}}f.requestSubmit();})()`);await esperar(300);
 await navegar('/cuidado');await i.evaluar(`document.getElementById('cuidado-cuidados').click()`);await hasta(`[...document.querySelectorAll('section.panel h2')].some(s=>s.textContent==='Signos vitales')`);
 await i.evaluar(`(()=>{const d=[...document.querySelectorAll('section.panel')].find(e=>e.querySelector('h2')?.textContent==='Signos vitales');d.querySelector('button.primario').click();})()`);
 await hasta(`(()=>{const d=[...document.querySelectorAll('section.panel')].find(e=>e.querySelector('h2')?.textContent==='Signos vitales');return Boolean(d?.querySelector('.cajon .menu-selector .gatillo'));})()`);
 await i.evaluar(`(()=>{const d=[...document.querySelectorAll('section.panel')].find(e=>e.querySelector('h2')?.textContent==='Signos vitales');d.querySelector('.cajon .menu-selector .gatillo').click();})()`);await esperar(200);await i.evaluar(`[...document.querySelectorAll('[role=option]')].find(o=>/ox/i.test(o.textContent)).click()`);
 await hasta(`(()=>{const d=[...document.querySelectorAll('section.panel')].find(e=>e.querySelector('h2')?.textContent==='Signos vitales');return d.querySelector('.cajon input[type="number"]')?.value==='98';})()`);
 assert.deepEqual(await i.evaluar(`(()=>{const d=[...document.querySelectorAll('section.panel')].find(e=>e.querySelector('h2')?.textContent==='Signos vitales');const e=d.querySelector('.cajon input[type="number"]');return [e.min,e.max];})()`),['50','100']);
 await i.evaluar(`document.querySelector('.cajon .cerrar')?.click()`);await hasta(`!document.querySelector('.cajon')`);
 console.log('Correcto: aparatos configurables y límites de oxígeno coherentes');
 await i.evaluar(`window.__TAURI_INTERNALS__.invoke('cuidado_resumen').then(r=>r.tratamientos.some(t=>t.nombre==='Tratamiento de demostración')?true:window.__TAURI_INTERNALS__.invoke('tratamiento_guardar',{id:null,tratamiento:{nombre:'Tratamiento de demostración',dosis:'Según indicación',tipo:'medication',horas:[(new Date().getHours()*60+new Date().getMinutes()+5)%1440],dias:127,reserva:null,unidadesPorToma:1,avisos:false,bajaGlucosa:false,retieneAgua:false,notas:null}}).then(()=>true))`);await navegar('/');await navegar('/cuidado');await i.evaluar(`document.getElementById('cuidado-cuidados').click()`);await hasta(`[...document.querySelectorAll('.fila')].some(e=>e.textContent.includes('Tratamiento de demostración'))`);
 await i.evaluar(`(()=>{const fila=[...document.querySelectorAll('.fila')].find(e=>e.textContent.includes('Tratamiento de demostración')&&e.querySelector('.estado-toma'));[...fila.querySelectorAll('button')].find(b=>b.textContent.trim()==='Deshacer')?.click();})()`);
 await hasta(`[...document.querySelectorAll('.fila')].some(e=>e.textContent.includes('Tratamiento de demostración')&&e.querySelector('.estado-toma')?.textContent.includes('Pendiente'))`);
 const monedas=(db.prepare('SELECT coalesce(sum(coins_balance),0) AS m FROM pet_status').get().m);
 await i.evaluar(`(()=>{const fila=[...document.querySelectorAll('.fila')].find(e=>e.textContent.includes('Tratamiento de demostración')&&e.querySelector('.estado-toma'));if(!fila)throw new Error('No hay toma de demostración');[...fila.querySelectorAll('button')].find(b=>b.textContent.trim()==='Tomada').click();})()`);await esperar(400);
 assert.equal((db.prepare('SELECT coalesce(sum(coins_balance),0) AS m FROM pet_status').get().m),monedas);
 console.log('Correcto: marcar una toma no concede monedas');
 // Registro rápido con Ctrl + K desde cualquier vista: agua por texto y cierre del diálogo.
 await navegar('/');const aguaAntes=await i.evaluar(`[...document.querySelectorAll('.metrica')].find(m=>m.textContent.includes('Agua'))?.querySelector('strong')?.textContent`);
 await i.evaluar(`window.dispatchEvent(new KeyboardEvent('keydown',{key:'k',ctrlKey:true,bubbles:true}))`);await hasta(`document.querySelector('dialog.cajon .campo-frase input')`);
 await i.evaluar(`(()=>{const e=document.querySelector('dialog.cajon .campo-frase input');e.value='agua 300';e.dispatchEvent(new Event('input',{bubbles:true}));})()`);await esperar(150);
 await i.evaluar(`document.querySelector('dialog.cajon form').requestSubmit()`);await hasta(`!document.querySelector('dialog.cajon')`);
 await hasta(`[...document.querySelectorAll('.metrica')].find(m=>m.textContent.includes('Agua'))?.querySelector('strong')?.textContent!==${JSON.stringify('__')}+''&&[...document.querySelectorAll('.metrica')].find(m=>m.textContent.includes('Agua'))?.querySelector('strong')?.textContent!==${JSON.stringify(String(aguaAntes))}`);
 console.log('Correcto: el registro rápido guarda agua desde el teclado y se cierra');
 // Recetas: crear desde la comida del día, registrar una ración y conservar la sección tras el cambio de datos.
 await i.evaluar(`window.__TAURI_INTERNALS__.invoke('comida_registrar_frase',{frase:'150 g de arroz',comida:'lunch'}).then(()=>true)`); await navegar('/comida');await i.evaluar(`document.getElementById('comida-hoy').click()`);await hasta(`document.querySelector('.anadir-momento:not([disabled])')`);await i.evaluar(`document.querySelector('.anadir-momento').click()`);await hasta(`document.getElementById('comida-recetas')`);await i.evaluar(`document.getElementById('comida-recetas').click()`);await hasta(`document.querySelector('main form.campos input')`);
 await i.evaluar(`(()=>{const f=document.querySelector('main form.campos');const [n,r]=f.querySelectorAll('input');n.value='Receta QA';n.dispatchEvent(new Event('input',{bubbles:true}));r.value='2';r.dispatchEvent(new Event('input',{bubbles:true}));f.requestSubmit();})()`);
 await hasta(`[...document.querySelectorAll('.receta strong')].some(e=>e.textContent==='Receta QA')`);
 await i.evaluar(`[...document.querySelectorAll('.receta')].find(e=>e.querySelector('strong').textContent==='Receta QA').querySelector('button.primario').click()`);await esperar(600);
 assert.equal(await i.evaluar(`document.getElementById('comida-recetas').getAttribute('aria-checked')`),'true');
 console.log('Correcto: una receta se crea desde la comida, se registra por raciones y la vista se conserva');
 // Editar un tratamiento abre su cajón con el formulario cargado (antes no abría nada).
 await navegar('/cuidado');await hasta(`[...document.querySelectorAll('.fila')].some(e=>e.textContent.includes('Tratamiento de demostración')&&[...e.querySelectorAll('button')].some(b=>b.textContent.trim()==='Editar'))`);
 await i.evaluar(`(()=>{const fila=[...document.querySelectorAll('.fila')].find(e=>e.textContent.includes('Tratamiento de demostración')&&[...e.querySelectorAll('button')].some(b=>b.textContent.trim()==='Editar'));[...fila.querySelectorAll('button')].find(b=>b.textContent.trim()==='Editar').click();})()`);
 await hasta(`[...document.querySelectorAll('dialog.cajon input')].some(e=>e.value==='Tratamiento de demostración')`);
 await i.evaluar(`document.querySelector('dialog.cajon .cerrar')?.click()`);await hasta(`!document.querySelector('dialog.cajon')`);
 console.log('Correcto: «Editar» abre el tratamiento con sus datos');
 // Enlaces con subvista: abren la pestaña pedida al instante.
 await navegar('/');await i.evaluar(`document.querySelector('a[href="/comida?vista=nutricion"]').click()`);
 await hasta(`location.pathname==='/comida' && document.getElementById('comida-nutricion')?.getAttribute('aria-selected')==='true'`);
 console.log('Correcto: /comida?vista=nutricion abre Nutrición');
 // Las rutas heredadas redirigen a su subvista sin dejar la redirección en el historial.
 for (const [antigua, ruta, vista] of [['/cocina','/comida','cocina'],['/semana','/comida','semana'],['/rutinas','/cuerpo','rutinas'],['/ayuno','/cuerpo','ayuno'],['/carpeta','/cuidado','carpeta'],['/aprender','/causas','guia'],['/importar','/perfil',null]]) {
  await i.evaluar(`(()=>{const a=document.createElement('a');a.href=${JSON.stringify(antigua)};document.body.append(a);a.click();a.remove();})()`);
  await hasta(`location.pathname===${JSON.stringify(ruta)} && ${vista===null?'true':`new URLSearchParams(location.search).get('vista')===${JSON.stringify(vista)}`} && !document.querySelector('main .carga')`);
 }
 console.log('Correcto: las rutas heredadas abren su espacio y subvista');
 // Un solo buscador por pantalla: el de la barra superior.
 for (const [ruta, vistas] of [['/comida',['hoy','nutricion','cocina','semana']],['/cuerpo',['cuerpo','rutinas','ayuno']],['/cuidado',['cuidados','carpeta']],['/causas',['patrones','tendencias','guia']]]) {
  await navegar(ruta);
  for (const v of vistas) {
   await i.evaluar(`document.getElementById(${JSON.stringify(`${ruta.slice(1)}-${v}`)}).click()`);
   await hasta(`new URLSearchParams(location.search).get('vista')===${JSON.stringify(v)} && !document.querySelector('main .carga')`);await esperar(300);
   assert.equal(await i.evaluar(`document.querySelectorAll('input[type="search"]').length`),1,`${ruta}?vista=${v}`);
   assert.equal(await i.evaluar(`document.querySelectorAll('main details').length`),0,`${ruta}?vista=${v} sin details`);
  }
 }
 console.log('Correcto: un único buscador y ningún acordeón en los cinco espacios');
 // La barra superior busca recetas en Cocina y ejercicios en Rutinas.
 await navegar('/comida');await i.evaluar(`document.getElementById('comida-cocina').click()`);await hasta(`document.querySelector('.superior input')?.placeholder.includes('receta')`);
 await navegar('/cuerpo');await i.evaluar(`document.getElementById('cuerpo-rutinas').click()`);await hasta(`document.querySelector('.superior input')?.placeholder.includes('ejercicio')`);
 console.log('Correcto: la búsqueda superior sigue a la subvista');
 // Una pregunta pendiente idéntica no se duplica en la carpeta.
 await i.evaluar(`(async()=>{for(let n=0;n<2;n++)await window.__TAURI_INTERNALS__.invoke('pregunta_anotar',{texto:'¿Pregunta única de QA?'});return true;})()`);
 assert.equal(await i.evaluar(`window.__TAURI_INTERNALS__.invoke('carpeta').then(c=>c.preguntas.filter(p=>p.texto==='¿Pregunta única de QA?').length)`),1);
 console.log('Correcto: la carpeta no duplica preguntas pendientes');
 await limpiarAvisos();assert.deepEqual(await i.errores(),[]);
}finally{if(bloqueada)db.exec('ROLLBACK');db.close();i.cerrar();}
