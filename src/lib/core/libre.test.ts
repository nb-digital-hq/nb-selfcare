import { describe, expect, it } from 'vitest';
import {
  beneficiosDe,
  CLAVES_LIBRE,
  claveLibre,
  type DatosLibre,
  HITOS,
  lapso,
  medidaDe,
  partes,
  progreso
} from './libre';

const c = (d: Partial<DatosLibre> = {}): DatosLibre => ({
  inicio: '2026-01-01T00:00:00',
  rachaMaxima: 0,
  acumulado: 0,
  costeDiario: null,
  unidadesDiarias: null,
  minutosDiarios: null,
  ...d
});

describe('lo que lleva ganado un contador de «Libre»', () => {
  it('cuenta dinero y unidades por el tiempo libre total, no solo por la racha', () => {
    const p = progreso(
      c({ costeDiario: 5, unidadesDiarias: 10, acumulado: 10 * 86_400 }),
      new Date('2026-01-11T00:00:00')
    );
    expect(p.dinero).toBe(100);
    expect(p.unidades).toBe(200);
    expect(p.minutos).toBeNull();
    expect(partes(p.racha)).toEqual({ dias: 10, horas: 0, minutos: 0 });
  });
  it('avanza de hito en hito', () => {
    const p = progreso(c(), new Date('2026-01-11T00:00:00'));
    expect(p.hitos).toBe(3);
    expect(p.proximo).toBe(14 * 86_400);
    expect(p.avance).toBeCloseTo(3 / 7);
    const fin = progreso(c(), new Date('2030-01-01T00:00:00'));
    expect([fin.proximo, fin.avance, fin.hitos]).toEqual([null, 1, HITOS.length]);
  });
  it('un inicio futuro o ilegible cuenta como recién empezado', () => {
    expect(progreso(c({ inicio: 'x', costeDiario: 5 })).dinero).toBe(0);
    expect(progreso(c({ inicio: '2999-01-01T00:00:00' })).racha).toBe(0);
  });
  it('la mejor racha incluye la de ahora', () => {
    const ahora = new Date('2026-01-03T00:00:00');
    expect(progreso(c({ rachaMaxima: 5 }), ahora).mejor).toBe(2 * 86_400);
    expect(progreso(c({ rachaMaxima: 9e6 }), ahora).mejor).toBe(9e6);
  });
});

describe('el catálogo', () => {
  it('ordena los beneficios por cuándo llegan', () => {
    for (const clave of CLAVES_LIBRE) {
      const b = beneficiosDe(clave).map(([s]) => s);
      expect(b).toEqual([...b].sort((x, y) => x - y));
    }
  });
  it('una clave desconocida se trata como un hábito propio', () => {
    expect(claveLibre('toString')).toBe('custom');
    expect(beneficiosDe('otra')).toEqual([]);
    expect([medidaDe('gaming'), medidaDe('gambling'), medidaDe('tobacco')]).toEqual([
      'tiempo',
      'nada',
      'unidades'
    ]);
  });
  it('escribe duraciones redondas', () => {
    const D = 86_400;
    expect(lapso(1200)).toEqual({ unidad: 'minutos', n: 20 });
    expect(lapso(14 * D)).toEqual({ unidad: 'semanas', n: 2 });
    expect(lapso(66 * D)).toEqual({ unidad: 'dias', n: 66 });
    expect(lapso(90 * D)).toEqual({ unidad: 'meses', n: 3 });
    expect(lapso(730 * D)).toEqual({ unidad: 'anios', n: 2 });
  });
});
