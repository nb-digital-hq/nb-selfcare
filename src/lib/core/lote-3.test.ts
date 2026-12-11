import { beforeEach, describe, expect, it, vi } from 'vitest';
import { calcularPagina } from '../ui/paginacion';
import * as ipc from './ipc/escritorio';
import { Recurso } from './recurso.svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: puente }));
const { puente } = vi.hoisted(() => ({ puente: vi.fn() }));
const bloque: ipc.Bloque = { ejercicio: 'a', dia: 1, series: 3, repeticiones: 10, descansoS: 60 };

beforeEach(() => puente.mockReset());

describe('Lote 3', () => {
  it('Cocina pagina por identidad y ajusta la página al reducir los resultados', () => {
    const recetas = Array.from({ length: 200 }, (_, id) => ({ id }));
    const pagina = calcularPagina(recetas.length, 12, 16);
    expect(recetas.slice(pagina.inicio, pagina.fin).map(({ id }) => id)).toEqual([
      192, 193, 194, 195, 196, 197, 198, 199
    ]);
    expect(calcularPagina(24, 12, 16)).toMatchObject({ pagina: 1, inicio: 12, fin: 24 });
    expect(calcularPagina(0, 12, 16).pagina).toBe(0);
    expect(calcularPagina(50, 12, 0).inicio).toBe(0);
  });

  it.each([
    ['otra receta', 'nueva', 1],
    ['otras raciones', 'original', 4]
  ])('Cocina descarta respuestas invertidas al elegir %s', async (_, id, escala) => {
    const anterior = Promise.withResolvers<string>();
    const reciente = Promise.withResolvers<string>();
    puente.mockReturnValueOnce(anterior.promise).mockReturnValueOnce(reciente.promise);
    const detalle = new Recurso<ipc.DetalleReceta>();
    const primera = detalle.cargar(() => ipc.cocinaReceta('original', 1), 'original:1');
    const segunda = detalle.cargar(() => ipc.cocinaReceta(id, escala), `${id}:${escala}`);
    reciente.resolve('vigente');
    await segunda;
    anterior.resolve('tardía');
    await primera;
    expect(detalle.datos).toBe('vigente');
  });

  it('Rutinas descarta el análisis anterior aunque llegue después del borrador vigente', async () => {
    const anterior = Promise.withResolvers<string>();
    const reciente = Promise.withResolvers<string>();
    puente.mockReturnValueOnce(anterior.promise).mockReturnValueOnce(reciente.promise);
    const recurso = new Recurso<ipc.Analisis>();
    const primera = recurso.cargar(() => ipc.rutinaAnalizar([bloque]), 1);
    recurso.cancelar();
    const segunda = recurso.cargar(() => ipc.rutinaAnalizar([{ ...bloque, series: 5 }]), 1);
    reciente.resolve('vigente');
    await segunda;
    anterior.resolve('tardía');
    await primera;
    expect(recurso.datos).toBe('vigente');
    expect(recurso.cargando).toBe(false);
  });

  it.each(['vaciar el borrador', 'salir de la ruta'])(
    'Rutinas invalida la petición al %s',
    async (accion) => {
      const anterior = Promise.withResolvers<string>();
      puente.mockReturnValueOnce(anterior.promise);
      const recurso = new Recurso<ipc.Analisis>();
      const pendiente = recurso.cargar(() => ipc.rutinaAnalizar([bloque]), 1);
      if (accion === 'salir de la ruta') recurso.cancelar();
      else recurso.reiniciar();
      anterior.resolve('tardía');
      await pendiente;
      expect(recurso.datos).toBeNull();
      expect(recurso.cargando).toBe(false);
      expect(recurso.fallo).toBeNull();
    }
  );

  it('Rutinas descarta errores de una sesión cerrada tras abrir otro borrador', async () => {
    const anterior = Promise.withResolvers<string>();
    puente.mockReturnValueOnce(anterior.promise).mockResolvedValueOnce('segunda sesión');
    const recurso = new Recurso<ipc.Analisis>();
    const pendiente = recurso.cargar(() => ipc.rutinaAnalizar([bloque]), 1);
    recurso.reiniciar();
    await recurso.cargar(() => ipc.rutinaAnalizar([bloque]), 2);
    anterior.reject({ code: 'STORAGE_FAILURE' });
    await pendiente;
    expect(recurso.datos).toBe('segunda sesión');
    expect(recurso.fallo).toBeNull();
    expect(recurso.cargando).toBe(false);
  });

  it('Semana descarta la semana anterior y mantiene independientes Plan y Compra', async () => {
    const anterior = Promise.withResolvers<string>();
    puente
      .mockReturnValueOnce(anterior.promise)
      .mockResolvedValueOnce('plan vigente')
      .mockResolvedValueOnce('compra vigente');
    const plan = new Recurso<ipc.DiaPlan[]>();
    const compra = new Recurso<ipc.ListaCompra>();
    const pendiente = plan.cargar(() => ipc.planSemana('2026-11-30'), '2026-11-30');
    await plan.cargar(() => ipc.planSemana('2026-12-07'), '2026-12-07');
    expect(compra.datos).toBeNull();
    await compra.cargar(() => ipc.compraLista('2026-12-07'), '2026-12-07');
    anterior.resolve('plan anterior');
    await pendiente;
    expect(plan.datos).toBe('plan vigente');
    expect(compra.datos).toBe('compra vigente');
    expect(puente.mock.calls.map(([comando]) => comando)).toEqual([
      'plan_semana',
      'plan_semana',
      'compra_lista'
    ]);
  });

  it('reiniciar elimina la caché, la marca de actualización y el error', async () => {
    const recurso = new Recurso<string>();
    await recurso.cargar(async () => 'obsoleto', 1);
    await recurso.cargar(async () => {
      throw { code: 'STORAGE_FAILURE' };
    }, 1);
    recurso.reiniciar();
    expect(recurso.datos).toBeNull();
    expect(recurso.actualizadoEn).toBe(0);
    expect(recurso.fallo).toBeNull();
  });
});
