import { describe, expect, it } from 'vitest';
import { mezclarBorrador } from './borrador';

describe('mezclarBorrador', () => {
  const base = { nombre: 'Nate', altura: 170, modulos: ['habits'] };

  it('la primera lectura rellena el formulario', () => {
    expect(mezclarBorrador({} as typeof base, null, base)).toEqual(base);
  });

  it('volver a leer lo mismo no borra lo que se está escribiendo', () => {
    const escrito = { ...base, altura: 175 };
    expect(mezclarBorrador(escrito, base, { ...base })).toEqual(escrito);
  });

  it('lo que cambia el teléfono llega a los campos sin tocar y respeta los editados', () => {
    const escrito = { ...base, altura: 175 };
    const delTelefono = { nombre: 'Nathan', altura: 171, modulos: ['habits', 'quit'] };
    expect(mezclarBorrador(escrito, base, delTelefono)).toEqual({
      nombre: 'Nathan',
      altura: 175,
      modulos: ['habits', 'quit']
    });
  });

  it('una lista editada cuenta como editada aunque sea otro objeto', () => {
    const igualPeroOtro = { ...base, modulos: ['habits'] };
    const nuevo = { ...base, modulos: ['quit'] };
    expect(mezclarBorrador(igualPeroOtro, base, nuevo).modulos).toEqual(['quit']);
    expect(mezclarBorrador({ ...base, modulos: [] }, base, nuevo).modulos).toEqual([]);
  });
});
