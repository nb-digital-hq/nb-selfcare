import { describe, expect, it } from 'vitest';
import { numeroEscrito } from './numero-escrito';

describe('numeroEscrito', () => {
  it('lee los miles con punto y con coma', () => {
    expect(numeroEscrito('25.000')).toBe(25000);
    expect(numeroEscrito('25,000')).toBe(25000);
    expect(numeroEscrito('120.000')).toBe(120000);
    expect(numeroEscrito('1.200.000')).toBe(1200000);
    expect(numeroEscrito('$ 32.500')).toBe(32500);
  });

  it('lee los decimales con punto y con coma', () => {
    expect(numeroEscrito('4,5')).toBe(4.5);
    expect(numeroEscrito('4.5')).toBe(4.5);
    expect(numeroEscrito('12,99')).toBe(12.99);
    expect(numeroEscrito('0,250')).toBe(0.25);
    expect(numeroEscrito('1.234,56')).toBe(1234.56);
    expect(numeroEscrito('1,234.56')).toBe(1234.56);
  });

  it('sin separadores es el número tal cual', () => {
    expect(numeroEscrito('4500')).toBe(4500);
    expect(numeroEscrito(' 0 ')).toBe(0);
  });

  it('vacío borra el precio y lo que no es un número no se entiende', () => {
    expect(numeroEscrito('')).toBeNull();
    expect(numeroEscrito('   ')).toBeNull();
    expect(numeroEscrito('caro')).toBeNaN();
    expect(numeroEscrito('-3')).toBeNaN();
    expect(numeroEscrito('1..2')).toBeNaN();
  });
});
