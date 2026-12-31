import { describe, expect, it } from 'vitest';
import {
  DESTINOS,
  estaActivo,
  PERFIL,
  rutaDeArranque,
  rutaGuardadaValida,
  SECCIONES
} from './navegacion';

describe('navegación de SelfCare', () => {
  it('agrupa los destinos en tres bloques, sin repetir, con Perfil y Ajustes al pie', () => {
    expect(SECCIONES.map((s) => s.id)).toEqual(['dia', 'experiencias', 'entiende']);
    expect(SECCIONES.flatMap((s) => s.destinos).map((d) => d.id)).toEqual([
      'hoy',
      'comida',
      'cuerpo',
      'cuidado',
      'movimiento',
      'calma',
      'libre',
      'causas',
      'anio'
    ]);
    expect(DESTINOS.at(-1)?.id).toBe('ajustes');
    expect(DESTINOS.at(-2)?.id).toBe('perfil');
    expect(new Set(DESTINOS.map((d) => d.ruta)).size).toBe(DESTINOS.length);
    expect(DESTINOS.some((d) => d.ruta === '/nibi')).toBe(false);
  });
  it('la raíz instalada vacía pertenece a Hoy y las subrutas marcan su espacio padre', () => {
    const hoy = DESTINOS[0];
    const comida = DESTINOS[1];
    if (!hoy || !comida) throw new Error('faltan destinos');
    expect(estaActivo(hoy, '')).toBe(true);
    expect(estaActivo(hoy, '/comida')).toBe(false);
    expect(estaActivo(comida, '/comida/detalle')).toBe(true);
    expect(estaActivo(comida, '/cocina')).toBe(true);
    expect(estaActivo(comida, '/comidas')).toBe(false);
  });
  it('cada ruta heredada marca el espacio que ahora la contiene', () => {
    const espacio = (ruta: string) =>
      [...SECCIONES.flatMap((s) => s.destinos), PERFIL]
        .filter((d) => estaActivo(d, ruta))
        .map((d) => d.id);
    expect(espacio('/semana')).toEqual(['comida']);
    expect(espacio('/rutinas')).toEqual(['cuerpo']);
    expect(espacio('/ayuno')).toEqual(['cuerpo']);
    expect(espacio('/carpeta')).toEqual(['cuidado']);
    expect(espacio('/aprender')).toEqual(['causas']);
    expect(espacio('/importar')).toEqual(['perfil']);
  });
  it('solo restaura rutas propias conocidas', () => {
    expect(rutaGuardadaValida('/cuidado')).toBe(true);
    for (const ruta of [
      null,
      '',
      '//ejemplo.com',
      'https://ejemplo.com',
      '/biblioteca',
      '/comida?buscar=privado'
    ])
      expect(rutaGuardadaValida(ruta)).toBe(false);
  });
});

describe('restauración desde la URL inicial del escritorio', () => {
  it('reconoce el pathname vacío de tauri sin perder la última vista', () => {
    expect(rutaDeArranque('', '/cocina')).toBe('/cocina');
    expect(rutaDeArranque('', '/nibi')).toBeNull();
    expect(rutaDeArranque('/', '/cuerpo')).toBe('/cuerpo');
  });
  it('no reemplaza una navegación explícita ni abre una dirección desconocida', () => {
    expect(rutaDeArranque('/comida', '/cocina')).toBeNull();
    expect(rutaDeArranque('', 'https://ejemplo.com')).toBeNull();
    expect(rutaDeArranque('', null)).toBeNull();
  });
});
