import { describe, expect, it } from 'vitest';
import { alcanceDeBusqueda, resolverSubvista, SUBVISTAS } from './subvista';

describe('subvistas por dirección', () => {
  it('la dirección manda sobre la subvista recordada', () => {
    expect(resolverSubvista('nutricion', 'cocina', SUBVISTAS.comida, 'hoy')).toBe('nutricion');
    expect(resolverSubvista('catalogo', null, SUBVISTAS.comida, 'hoy')).toBe('catalogo');
  });
  it('sin parámetro se recupera la última subvista del espacio', () => {
    expect(resolverSubvista(null, 'ayuno', SUBVISTAS.cuerpo, 'cuerpo')).toBe('ayuno');
  });
  it('un valor manipulado nunca llega a la interfaz', () => {
    expect(resolverSubvista('<script>', '../../etc', SUBVISTAS.cuidado, 'cuidados')).toBe(
      'cuidados'
    );
    expect(resolverSubvista('__proto__', null, SUBVISTAS.causas, 'patrones', {})).toBe('patrones');
  });
  it('las pestañas fundidas siguen abriendo su nuevo hogar', () => {
    expect(
      resolverSubvista('bienestar', null, SUBVISTAS.cuidado, 'cuidados', { bienestar: 'carpeta' })
    ).toBe('carpeta');
  });
  it('la búsqueda superior sigue al espacio y a su subvista', () => {
    expect(alcanceDeBusqueda('/comida', 'cocina', {})).toBe('recetas');
    expect(alcanceDeBusqueda('/comida', null, { comida: 'cocina' })).toBe('recetas');
    expect(alcanceDeBusqueda('/comida', 'catalogo', { comida: 'cocina' })).toBe('alimentos');
    expect(alcanceDeBusqueda('/cuerpo', 'rutinas', {})).toBe('ejercicios');
    expect(alcanceDeBusqueda('/cuerpo', 'ayuno', {})).toBe('alimentos');
    expect(alcanceDeBusqueda('/', null, { comida: 'cocina' })).toBe('alimentos');
  });
});
