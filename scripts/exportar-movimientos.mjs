#!/usr/bin/env node
/**
 * Lleva al teléfono los movimientos que enseña la figura y las rutinas listas.
 *
 * Las posturas se describen una sola vez, aquí (`core/sesiones/ejercicios.ts`). El teléfono
 * no repite la geometría: recibe las articulaciones ya calculadas en varios instantes de
 * cada movimiento e interpola entre ellas. Así las dos apps enseñan lo mismo.
 *
 * Uso: node scripts/exportar-movimientos.mjs [carpeta de NB_SelfCare_Mobile]
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const RAIZ = resolve(import.meta.dirname, '..');
const DESTINO = join(
  process.argv[2] ?? join(RAIZ, '../NB_SelfCare_Mobile'),
  'assets/data/movimientos.json'
);
const { BASES, EJERCICIOS_CON_FIGURA, baseDeEjercicio } = await import(
  '../src/lib/core/sesiones/ejercicios.ts'
);
const { deApoyos, entreApoyos } = await import('../src/lib/core/sesiones/figura.ts');
const { PLANTILLAS } = await import('../src/lib/core/sesiones/plantillas.ts');

/** Instantes por movimiento: con nueve, el recorrido de codos y rodillas ya no se nota recto. */
const INSTANTES = 8;
const n = (v) => Math.round(v * 100) / 100;
const PARTES = ['hombros', 'codos', 'manos', 'ingles', 'rodillas', 'pies'];

const movimientos = Object.fromEntries(
  Object.entries(BASES).map(([clave, b]) => [
    clave,
    {
      ...(b.quieto ? { quieto: true } : {}),
      ...(b.objeto ? { objeto: b.objeto } : {}),
      // Cada instante: cabeza, cuello, cadera, los pares de PARTES y los ojos, seguidos.
      instantes: Array.from({ length: INSTANTES + 1 }, (_, i) => {
        const a = deApoyos(entreApoyos(b.vuelta, b.ida, i / INSTANTES), b);
        return [a.cabeza, a.cuello, a.cadera, ...PARTES.flatMap((p) => a[p]), ...a.ojos]
          .flat()
          .map(n);
      })
    }
  ])
);

const catalogo = JSON.parse(readFileSync(join(RAIZ, 'src-tauri/semilla/ejercicios.json'), 'utf8'));
const porId = new Map(catalogo.map((e) => [e.id, e]));
const usados = [
  ...new Set(
    Object.values(PLANTILLAS)
      .flat()
      .map((b) => b.ejercicio)
  )
];
const ejercicios = Object.fromEntries(
  usados.map((id) => {
    const e = porId.get(id);
    if (!e?.es || !e.pt) throw new Error(`«${id}» no está traducido en el catálogo`);
    return [
      id,
      {
        nombre: { es: e.es, en: e.en, pt: e.pt },
        porTiempo: e.fuerza === 'static' || e.categoria === 'stretching'
      }
    ];
  })
);

mkdirSync(dirname(DESTINO), { recursive: true });
writeFileSync(
  DESTINO,
  `${JSON.stringify({
    movimientos,
    figuras: Object.fromEntries(EJERCICIOS_CON_FIGURA.map((id) => [id, baseDeEjercicio(id)])),
    ejercicios,
    plantillas: PLANTILLAS
  })}\n`
);
console.log(`${Object.keys(movimientos).length} movimientos y ${usados.length} ejercicios.`);
