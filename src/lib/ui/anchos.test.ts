import { describe, expect, it } from 'vitest';

import { ANCHO_MINIMO, aEscalaBase, clasificarAncho } from './anchos';

describe('clases de ancho', () => {
  it('cada umbral pertenece a la clase que empieza en él', () => {
    expect(clasificarAncho(ANCHO_MINIMO.medio - 1)).toBe('compacto');
    expect(clasificarAncho(ANCHO_MINIMO.medio)).toBe('medio');
    expect(clasificarAncho(ANCHO_MINIMO.amplio - 1)).toBe('medio');
    expect(clasificarAncho(ANCHO_MINIMO.amplio)).toBe('amplio');
  });

  it('un ancho imposible no rompe la carcasa', () => {
    expect(clasificarAncho(Number.NaN)).toBe('compacto');
    expect(clasificarAncho(-20)).toBe('compacto');
  });
});

describe('aEscalaBase', () => {
  it('a 150 % una ventana de 1280 px ya no cabe como amplia', () => {
    expect(clasificarAncho(aEscalaBase(1280, 150))).not.toBe('amplio');
    expect(aEscalaBase(1280, 100)).toBe(1280);
    expect(aEscalaBase(1280, 0)).toBe(1280);
  });
});
