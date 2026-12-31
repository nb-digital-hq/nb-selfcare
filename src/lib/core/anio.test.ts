import { describe, expect, it } from 'vitest';
import { columnasDeMes, nivelDe, rejilla } from './anio';

const vacio = { anio: 2024, primero: 2024, ultimo: 2026, dias: [], totales: [] };

describe('el mosaico del año', () => {
  it('tiene todos los días, también en bisiesto, y empieza en su día de la semana', () => {
    const r = rejilla(vacio);
    expect(r).toHaveLength(366);
    // El 1 de enero de 2024 fue lunes; el 29 de febrero, jueves.
    expect(r[0]).toMatchObject({ dia: '2024-01-01', columna: 0, fila: 0 });
    expect(r.find((c) => c.dia === '2024-02-29')).toMatchObject({ fila: 3, mes: 1 });
    expect(rejilla({ ...vacio, anio: 2026 })).toHaveLength(365);
    expect(rejilla({ ...vacio, anio: 2026 })[0]?.fila).toBe(3);
  });
  it('nunca necesita más de 54 semanas y los meses van en orden', () => {
    for (let anio = 2000; anio < 2060; anio++) {
      const r = rejilla({ ...vacio, anio });
      expect(r.at(-1)?.columna).toBeLessThanOrEqual(53);
      const m = columnasDeMes(r);
      expect(m).toEqual([...m].sort((a, b) => a - b));
    }
  });
  it('cuenta cuántas cosas distintas hubo', () => {
    expect(nivelDe([], null)).toBe(0);
    expect(nivelDe(['agua', 'calma'], null)).toBe(2);
    expect(nivelDe(['a', 'b', 'c', 'd', 'e', 'f'], null)).toBe(4);
    expect(nivelDe(['agua'], 'calma')).toBe(0);
    expect(nivelDe(['agua'], 'agua')).toBe(3);
  });
});
