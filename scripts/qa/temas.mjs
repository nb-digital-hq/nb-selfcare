#!/usr/bin/env node
/** Comprueba los 100 temas de la suite mediante el selector real del escritorio. */
import { verificarAislamiento } from './aislamiento.mjs';
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { Inspector, esperar } from './inspector.mjs';

const { temas } = JSON.parse(
  readFileSync(resolve(import.meta.dirname, '../../src/lib/ui/temas_suite.json'), 'utf8')
);
verificarAislamiento();
const i = await Inspector.conectar();
async function hasta(expresion) {
  for (let n = 0; n < 100; n++) {
    if (await i.evaluar(expresion).catch(() => false)) return;
    await esperar(100);
  }
  throw new Error('La apariencia no se actualizó');
}
async function elegir(tema) {
  await hasta(
    `document.querySelectorAll('.temas button.tema').length===100&&!document.querySelector('.temas button.tema:disabled')`
  );
  await i.evaluar(
    `(()=>{const b=[...document.querySelectorAll('.temas button.tema')].find(e=>e.querySelector('.nombre-tema').textContent.trim()===${JSON.stringify(tema.nombre)});if(!b)throw new Error('Tema ausente');b.click();})()`
  );
  await hasta(
    `getComputedStyle(document.documentElement).getPropertyValue('--m3c-surface').trim()===${JSON.stringify(tema.colores.fondo)}`
  );
  assert.equal(await i.evaluar('document.documentElement.dataset.paper'), String(tema.papel));
}
try {
  await i.evaluar(`document.querySelector('nav a[href="/ajustes"]').click()`);
  await esperar(600);
  await i.evaluar(`document.getElementById('ajuste-apariencia').click()`);
  await esperar(600);
  for (const tema of temas) {
    await elegir(tema);
    console.log(`Correcto: ${tema.id}`);
    if (tema.id === 'personal_eink_alto_claro') {
      const r = await i.enviar('Page.snapshotRect', { x: 0, y: 0, width: 1280, height: 820, coordinateSystem: 'Viewport' });
      mkdirSync('test-results/temas', { recursive: true });
      writeFileSync('test-results/temas/papel-es.png', Buffer.from(r.dataURL.split(',')[1], 'base64'));
    }
  }
  await elegir(temas.find((t) => t.id === 'selfcare_pulso_nocturno'));
  console.log('Los 100 temas se aplican y el Modo Papel queda identificado correctamente.');
} finally {
  i.cerrar();
}
