import { describe, expect, it } from 'vitest';
import {
  buscarAlimentos,
  busquedaGlobal,
  escribirAlimentos,
  fijarBusquedaContextual
} from './busqueda.svelte';

describe('búsqueda compartida en memoria', () => {
  it('ignora consultas vacías y vuelve a emitir la misma consulta explícita', () => {
    const revision = busquedaGlobal.revision;
    expect(buscarAlimentos('   ')).toBe(false);
    expect(busquedaGlobal.revision).toBe(revision);
    expect(buscarAlimentos(' arroz ')).toBe(true);
    expect(busquedaGlobal.consulta).toBe('arroz');
    buscarAlimentos('arroz');
    expect(busquedaGlobal.revision).toBe(revision + 2);
  });
  it('acota el texto antes de enviarlo al catálogo', () => {
    buscarAlimentos('a'.repeat(1000));
    expect(busquedaGlobal.consulta).toHaveLength(120);
  });
  it('la escritura en vivo alimenta el catálogo sin contar como búsqueda enviada', () => {
    const revision = busquedaGlobal.revision;
    escribirAlimentos('avena');
    expect(busquedaGlobal.consulta).toBe('avena');
    expect(busquedaGlobal.revision).toBe(revision);
  });
  it('recetas y ejercicios guardan su propia consulta sin pisar la de alimentos', () => {
    escribirAlimentos('pan');
    fijarBusquedaContextual('recetas', 'lentejas');
    fijarBusquedaContextual('ejercicios', 'remo');
    expect(busquedaGlobal.consulta).toBe('pan');
    expect(busquedaGlobal.recetas).toBe('lentejas');
    expect(busquedaGlobal.ejercicios).toBe('remo');
  });
});
