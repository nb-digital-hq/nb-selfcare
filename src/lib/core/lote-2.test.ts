import type { Component } from 'svelte';
import { render } from 'svelte/server';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import Hoy from '../../routes/+page.svelte';
import Comida from '../../routes/comida/+page.svelte';
import Cuerpo from '../../routes/cuerpo/+page.svelte';
import Cuidado from '../../routes/cuidado/+page.svelte';
import Ayuno from '../ui/vistas/Ayuno.svelte';
import { cambios } from './cambios.svelte';
import * as ipc from './ipc';
import { Recurso } from './recurso.svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: puente }));
const { puente } = vi.hoisted(() => ({ puente: vi.fn() }));

beforeEach(() => puente.mockReset());

describe('lecturas de las cinco vistas antes de tener datos', () => {
  it.each([
    ['Hoy', Hoy],
    ['Comida', Comida],
    ['Cuerpo', Cuerpo],
    ['Cuidado', Cuidado],
    ['Ayuno', Ayuno]
  ] as [string, Component][])(
    '%s monta el estado inicial sin comandos prematuros',
    (_nombre, Vista) => {
      expect(render(Vista).body).toBeDefined();
      expect(puente).not.toHaveBeenCalled();
    }
  );
});

describe('invalidación del resumen tras confirmar una escritura', () => {
  it.each([
    ['comida_favorito', () => ipc.comidaFavorito(1, true)],
    ['comida_repetir_ayer', ipc.comidaRepetirAyer],
    ['comida_beber', () => ipc.comidaBeber(250)],
    ['cuerpo_pesar', () => ipc.cuerpoPesar(75)],
    ['toma_marcar', () => ipc.tomaMarcar(1, 480, true)],
    ['habito_marcar', () => ipc.habitoMarcar(1, true)],
    ['ayuno_terminar', ipc.ayunoTerminar]
  ] as const)(
    '%s invalida al confirmar y conserva el resumen si falla',
    async (comando, escribir) => {
      const anterior = cambios.version;
      puente.mockRejectedValueOnce({ code: 'INTERNAL' }).mockResolvedValueOnce(null);
      await expect(escribir()).rejects.toMatchObject({ code: 'INTERNAL' });
      expect(cambios.version).toBe(anterior);
      const pendiente = escribir();
      expect(cambios.version).toBe(anterior);
      await pendiente;
      expect(puente.mock.calls.map(([nombre]) => nombre)).toEqual([comando, comando]);
      expect(cambios.version).toBe(anterior + 1);
    }
  );
});

it('Comida ignora el día anterior aunque su lectura termine después del día vigente', async () => {
  const anterior = Promise.withResolvers<string>();
  puente.mockReturnValueOnce(anterior.promise).mockResolvedValueOnce('día vigente');
  const recurso = new Recurso<ipc.DiaComida>();
  const pendiente = recurso.cargar(() => ipc.comidaDia('2026-12-03'), '2026-12-03');
  await recurso.cargar(() => ipc.comidaDia('2026-12-04'), '2026-12-04');
  anterior.resolve('día anterior');
  await pendiente;

  expect(recurso.datos).toBe('día vigente');
  expect(recurso.fallo).toBeNull();
  expect(puente.mock.calls).toEqual([
    ['comida_dia', { dia: '2026-12-03' }],
    ['comida_dia', { dia: '2026-12-04' }]
  ]);
});
