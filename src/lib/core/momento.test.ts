import { describe, expect, it } from 'vitest';
import { momentoPorHora } from './momento';

describe('momentoPorHora', () => {
  it('propone lo mismo que el motor a cada hora', () => {
    // Los mismos casos que `la_comida_sigue_la_hora` en `comida.rs`.
    expect(momentoPorHora(7)).toBe('breakfast');
    expect(momentoPorHora(13)).toBe('lunch');
    expect(momentoPorHora(17)).toBe('snack');
    expect(momentoPorHora(21)).toBe('dinner');
    expect(momentoPorHora(2)).toBe('snack');
  });
});
