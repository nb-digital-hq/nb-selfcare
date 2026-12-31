import { describe, expect, it } from 'vitest';
import type { Movimiento } from '#lib/core/ipc/index.ts';
import { tituloMovimiento, valorMovimiento } from './movimiento';

const base: Movimiento = {
  tipo: 'entreno',
  id: 1,
  dia: '2026-01-05',
  instante: '2026-01-05T10:00:00',
  titulo: '',
  valor: 45,
  detalle: null
};

describe('texto de un movimiento del historial', () => {
  it('los identificadores del esquema nunca llegan a la interfaz', () => {
    expect(tituloMovimiento({ ...base, titulo: 'weights' })).toBe('Pesas');
    expect(tituloMovimiento({ ...base, tipo: 'signo', titulo: 'oxygen' })).toBe('Oxígeno');
    expect(tituloMovimiento({ ...base, tipo: 'signo', titulo: 'blood_pressure' })).toBe(
      'Presión arterial'
    );
    expect(tituloMovimiento({ ...base, tipo: 'sesion', titulo: 'breathing' })).toBe(
      'Respiración guiada'
    );
    expect(tituloMovimiento({ ...base, tipo: 'sintoma', titulo: 'insomnia' })).toBe('Insomnio');
  });
  it('un identificador desconocido se muestra tal cual', () => {
    expect(tituloMovimiento({ ...base, titulo: 'yoga' })).toBe('yoga');
    expect(tituloMovimiento({ ...base, titulo: 'toString' })).toBe('toString');
    expect(tituloMovimiento({ ...base, tipo: 'signo', titulo: 'toString' })).toBe('toString');
    expect(tituloMovimiento({ ...base, tipo: 'comida', titulo: 'Avena' })).toBe('Avena');
  });
  it('la tensión, la cintura y la intensidad del entrenamiento se leen con sus rótulos', () => {
    expect(valorMovimiento({ ...base, tipo: 'signo', valor: 118, detalle: '76.0' })).toBe('118/76');
    expect(valorMovimiento({ ...base, tipo: 'peso', valor: 79.4, detalle: 'waist:84.5' })).toBe(
      '79,4 kg · Cintura 84,5'
    );
    expect(valorMovimiento({ ...base, valor: null })).toBe('—');
    expect(valorMovimiento({ ...base, valor: 45, detalle: 'moderate' })).toBe('45 min · Moderada');
  });
});
