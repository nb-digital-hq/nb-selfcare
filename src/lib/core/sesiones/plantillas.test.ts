import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { baseDeEjercicio } from './ejercicios.ts';
import { CLAVES_PLANTILLA, PLANTILLAS } from './plantillas.ts';

const catalogo = new Map(
  (
    JSON.parse(
      readFileSync(
        new URL('../../../../src-tauri/semilla/ejercicios.json', import.meta.url),
        'utf8'
      )
    ) as { id: string; equipo: string | null }[]
  ).map((e) => [e.id, e])
);

it('las rutinas listas existen en el catálogo, se hacen en casa y se ven', () => {
  for (const clave of CLAVES_PLANTILLA) {
    for (const b of PLANTILLAS[clave]) {
      const e = catalogo.get(b.ejercicio);
      expect(e, b.ejercicio).toBeDefined();
      expect([null, 'body only', 'dumbbell']).toContain(e?.equipo);
      expect(baseDeEjercicio(b.ejercicio), b.ejercicio).not.toBeNull();
      expect(b.dia).toBeGreaterThanOrEqual(1);
      expect(b.dia).toBeLessThanOrEqual(7);
    }
  }
});
