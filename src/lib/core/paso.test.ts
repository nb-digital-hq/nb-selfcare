import { describe, expect, it } from 'vitest';
import { pasoDe } from './paso';

describe('pasoDe', () => {
  it('conserva el paso cómodo mientras el valor cae en él', () => {
    expect(pasoDe(170.5, 0.1, 100)).toBe(0.1);
    expect(pasoDe(-0.5, 0.1, -1.5)).toBe(0.1);
    expect(pasoDe(2500, 100, 500, 1)).toBe(100);
    expect(pasoDe(7.5, 0.5, 3)).toBe(0.5);
  });

  it('no bloquea un valor que llegó del teléfono o de una báscula', () => {
    expect(pasoDe(-0.25, 0.1, -1.5)).toBe('any');
    expect(pasoDe(82.35, 0.1, 25)).toBe('any');
    expect(pasoDe(7.28, 0.1)).toBe('any');
    expect(pasoDe(2450, 100, 500, 1)).toBe(1);
  });

  it('un campo vacío usa el paso de siempre', () => {
    expect(pasoDe(undefined, 0.1, 25)).toBe(0.1);
    expect(pasoDe(null, 0.5)).toBe(0.5);
  });
});
