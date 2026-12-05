import { describe, expect, it } from 'vitest';
import { horaActual, horaDeInicio, minutosDesde } from './ayuno-hora';

describe('hora de inicio del ayuno', () => {
  const ahora = new Date(2026, 11, 4, 10, 30);
  it('una hora de hoy da los minutos transcurridos', () => {
    expect(minutosDesde('08:00', ahora)).toBe(150);
    expect(minutosDesde('10:30', ahora)).toBe(0);
  });
  it('una hora posterior a la actual es de ayer', () => {
    expect(minutosDesde('21:00', ahora)).toBe(13 * 60 + 30);
  });
  it('rechaza horas mal formadas en lugar de inventar un inicio', () => {
    expect(minutosDesde('25:00', ahora)).toBeNull();
    expect(minutosDesde('8:00', ahora)).toBeNull();
    expect(minutosDesde('', ahora)).toBeNull();
  });
  it('precarga el campo con la hora local del inicio y de ahora', () => {
    expect(horaDeInicio('2026-12-04T20:15:00')).toBe('20:15');
    expect(horaDeInicio('sin hora')).toBe('');
    expect(horaActual(ahora)).toBe('10:30');
  });
});
