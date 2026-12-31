import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { notificaciones } from './notificaciones.svelte';
import { temporizadores } from './temporizadores.svelte';

const minuto = 60_000;

describe('temporizadores de cocina', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(2026, 11, 4, 19, 0));
  });
  afterEach(() => {
    temporizadores.vaciar();
    notificaciones.vaciar();
    vi.useRealTimers();
  });

  it('dos recetas a la vez no se pisan y cada una avisa por su nombre', () => {
    temporizadores.alternar('arroz:1', 120, () => 'Arroz');
    temporizadores.alternar('sopa:1', 60, () => 'Sopa');
    vi.advanceTimersByTime(minuto);
    expect(temporizadores.de('sopa:1')).toMatchObject({ restante: 0, corriendo: false });
    expect(temporizadores.de('arroz:1')).toMatchObject({ restante: 60, corriendo: true });
    expect(notificaciones.lista.map((n) => n.mensaje)).toEqual(['Sopa']);
  });

  it('con la ventana tapada termina a su hora aunque los avisos se retrasen', () => {
    temporizadores.alternar('arroz:1', 120, () => 'Arroz');
    // El reloj avanzó dos minutos, pero solo llega un aviso.
    vi.setSystemTime(new Date(2026, 11, 4, 19, 2));
    vi.advanceTimersByTime(1000);
    expect(temporizadores.de('arroz:1')).toMatchObject({ restante: 0, corriendo: false });
  });

  it('pausar conserva lo que faltaba y reanudar sigue desde ahí', () => {
    temporizadores.alternar('arroz:1', 120, () => 'Arroz');
    vi.advanceTimersByTime(30_000);
    temporizadores.alternar('arroz:1', 120, () => 'Arroz');
    vi.advanceTimersByTime(10 * minuto);
    expect(temporizadores.de('arroz:1')).toMatchObject({ restante: 90, corriendo: false });
    temporizadores.alternar('arroz:1', 120, () => 'Arroz');
    vi.advanceTimersByTime(90_000);
    expect(temporizadores.de('arroz:1')?.corriendo).toBe(false);
    expect(notificaciones.lista).toHaveLength(1);
  });
});
