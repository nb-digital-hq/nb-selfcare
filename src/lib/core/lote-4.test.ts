import { beforeEach, describe, expect, it, vi } from 'vitest';
import { elegirParaVista } from './importacion';
import * as ipc from './ipc/escritorio';
import { ciclo, copiaElegir, guardarPreferencia } from './ipc/index';
import { Recurso } from './recurso.svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: puente }));
const { puente } = vi.hoisted(() => ({ puente: vi.fn() }));

beforeEach(() => puente.mockReset());

describe('Lote 4', () => {
  it('Causas descarta una simulación que termina al cerrar el panel', async () => {
    const respuesta = Promise.withResolvers<ipc.Simulacion>();
    puente.mockReturnValueOnce(respuesta.promise);
    const recurso = new Recurso<ipc.Simulacion>();
    const lectura = recurso.cargar(() =>
      ipc.causasSimular({ tazas: 1, ultimaTaza: 900, mgPorTaza: 95, cambioKcal: 0, semanas: 8 })
    );
    recurso.reiniciar();
    respuesta.resolve({} as ipc.Simulacion);
    await lectura;
    expect(recurso.datos).toBeNull();
  });

  it('Carpeta conserva la lectura mientras falla el cambio de estado de una pregunta', async () => {
    puente
      .mockResolvedValueOnce({ preguntas: [{ id: 7, resuelta: false }] })
      .mockRejectedValueOnce({ code: 'BUSY' });
    const recurso = new Recurso<ipc.Carpeta>();
    await recurso.cargar(ipc.carpeta);
    await expect(ipc.preguntaEstado(7, true)).rejects.toBeTruthy();
    expect(recurso.datos?.preguntas[0]?.resuelta).toBe(false);
  });

  it('Aprender ignora la respuesta tardía de la zona anterior', async () => {
    const anterior = Promise.withResolvers<string[]>();
    puente.mockReturnValueOnce(anterior.promise).mockResolvedValueOnce([]);
    const recurso = new Recurso<ipc.Ejercicio[]>();
    const consultar = (zona: ipc.Zona) =>
      recurso.cargar(
        () => ipc.ejercicios({ zona, consulta: null, nivel: 'beginner', soloCasa: true }),
        zona
      );
    const primera = consultar('espalda');
    await consultar('piernas');
    anterior.resolve(['respuesta previa']);
    await primera;
    expect(recurso.datos).toEqual([]);
  });

  it('Perfil ignora el ciclo pendiente al cerrar su subvista', async () => {
    const respuesta = Promise.withResolvers<unknown>();
    puente.mockReturnValueOnce(respuesta.promise);
    const recurso = new Recurso<Awaited<ReturnType<typeof ciclo>>>();
    const lectura = recurso.cargar(ciclo);
    recurso.cancelar();
    respuesta.resolve({ inicio: '2026-12-01' });
    await lectura;
    expect(recurso.datos).toBeNull();
    expect(recurso.cargando).toBe(false);
  });

  it('Importar descarta el staging tardío antes de abrir el siguiente selector', async () => {
    const respuesta = Promise.withResolvers<unknown>();
    puente
      .mockReturnValueOnce(respuesta.promise)
      .mockResolvedValueOnce(undefined)
      .mockResolvedValueOnce(null);
    let cerrada = false;
    const anterior = elegirParaVista('Anterior', () => cerrada);
    await Promise.resolve();
    cerrada = true;
    const siguiente = elegirParaVista('Siguiente', () => false);
    respuesta.resolve({ formato: 'csv' });
    await expect(anterior).resolves.toBeNull();
    await expect(siguiente).resolves.toBeNull();
    expect(puente.mock.calls.map(([comando]) => comando)).toEqual([
      'importar_elegir',
      'importar_descartar',
      'importar_elegir'
    ]);
  });

  it('Importar permite elegir otro archivo tras un archivo inválido', async () => {
    const previa = { formato: 'csv', nuevas: 3 };
    puente.mockRejectedValueOnce({ code: 'INVALID_INPUT' }).mockResolvedValueOnce(previa);
    await expect(elegirParaVista('Archivo', () => false)).rejects.toBeTruthy();
    await expect(elegirParaVista('Archivo', () => false)).resolves.toEqual(previa);
  });

  it('Ajustes propaga fallos de persistencia y permite consultar Copias y Hub después', async () => {
    const hub = { disponible: false };
    puente
      .mockRejectedValueOnce({ code: 'BUSY' })
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce(hub);
    await expect(guardarPreferencia('escala', 150)).rejects.toBeTruthy();
    await expect(copiaElegir()).resolves.toBeNull();
    await expect(ipc.hubEstado()).resolves.toEqual(hub);
  });
});
