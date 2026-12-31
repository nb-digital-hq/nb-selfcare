import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { dibujoDe } from './platos.ts';

interface Receta {
  id: string;
  ingredientes: [string, number][];
}
const recetas = JSON.parse(
  readFileSync(new URL('../../../src-tauri/semilla/recetas.json', import.meta.url), 'utf8')
) as Receta[];

describe('el dibujo de las recetas', () => {
  it('todas tienen al menos dos ingredientes a la vista y dentro del plato', () => {
    for (const r of recetas) {
      const d = dibujoDe({ id: r.id, ingredientes: r.ingredientes.map(([k]) => k) });
      expect(d.piezas.length, r.id).toBeGreaterThanOrEqual(2);
      for (const p of d.piezas) expect(Math.hypot(p.x - 50, p.y - 50)).toBeLessThanOrEqual(17.2);
    }
  });
  it('la misma receta se dibuja siempre igual', () => {
    const r = { id: 'x', ingredientes: ['Tomato', 'Kale'] };
    expect(dibujoDe(r)).toEqual(dibujoDe(r));
  });
});
