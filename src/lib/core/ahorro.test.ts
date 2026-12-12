import { describe, expect, it } from 'vitest';
import { ahorro } from './ahorro';

describe('ahorro de un contador libre', () => {
  it('multiplica lo diario por los días de la racha y omite lo no anotado', () => {
    const a = ahorro(
      { inicio: '2026-01-01T00:00:00', costeDiario: 5, unidadesDiarias: 10, minutosDiarios: null },
      new Date('2026-01-11T00:00:00')
    );
    expect(a.dias).toBe(10);
    expect(a.dinero).toBe(50);
    expect(a.unidades).toBe(100);
    expect(a.minutos).toBeNull();
  });
  it('un inicio futuro o ilegible no da ahorro negativo', () => {
    expect(
      ahorro({ inicio: 'x', costeDiario: 5, unidadesDiarias: null, minutosDiarios: null }).dias
    ).toBe(0);
  });
});
