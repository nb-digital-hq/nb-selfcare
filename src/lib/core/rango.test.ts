import { describe, expect, it } from 'vitest';
import { rangoVisual } from './rango';

function dibujar(valor: number, minimo: number | null, maximo: number | null) {
  const r = rangoVisual(valor, minimo, maximo);
  if (!r) throw new Error('se esperaba una barra');
  return r;
}

describe('barra de rango de un biomarcador', () => {
  it('un valor dentro del rango cae dentro de la franja', () => {
    const r = dibujar(90, 70, 100);
    expect(r.valor).toBeGreaterThan(r.desde);
    expect(r.valor).toBeLessThan(r.hasta);
  });
  it('un valor por encima cae a la derecha de la franja sin salirse de la barra', () => {
    const r = dibujar(160, 70, 100);
    expect(r.valor).toBeGreaterThan(r.hasta);
    expect(r.valor).toBeLessThanOrEqual(100);
  });
  it('un valor por debajo cae a la izquierda de la franja', () => {
    const r = dibujar(40, 70, 100);
    expect(r.valor).toBeLessThan(r.desde);
    expect(r.valor).toBeGreaterThanOrEqual(0);
  });
  it('un rango abierto se dibuja desde cero o hasta el borde', () => {
    expect(dibujar(150, null, 200).desde).toBe(0);
    expect(dibujar(50, 40, null).hasta).toBe(100);
  });
  it('sin rango ni valor válido no se dibuja barra', () => {
    expect(rangoVisual(5, null, null)).toBeNull();
    expect(rangoVisual(Number.NaN, 1, 2)).toBeNull();
  });
});
