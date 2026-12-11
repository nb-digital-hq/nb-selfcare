import { expect, it, vi } from 'vitest';
import { actualizarFotoPerfil, fotoPerfil, precargarFotoPerfil } from './foto-perfil.svelte';
import { perfilFoto } from './ipc/escritorio';

vi.mock('./ipc/escritorio', () => ({ perfilFoto: vi.fn() }));

it('precarga una sola vez y conserva la foto anterior hasta leer la nueva', async () => {
  const leer = vi.mocked(perfilFoto);
  leer.mockResolvedValueOnce('foto anterior');

  const primera = precargarFotoPerfil();
  expect(precargarFotoPerfil()).toBe(primera);
  expect(fotoPerfil.actualizadoEn).toBe(0);
  await primera;
  await precargarFotoPerfil();
  expect(leer).toHaveBeenCalledTimes(1);
  expect(fotoPerfil.datos).toBe('foto anterior');

  leer.mockResolvedValueOnce('foto nueva');
  const actualizacion = actualizarFotoPerfil();
  expect(fotoPerfil.datos).toBe('foto anterior');
  await actualizacion;
  expect(fotoPerfil.datos).toBe('foto nueva');
  expect(leer).toHaveBeenCalledTimes(2);
});

it('permite reintentar una precarga que falla', async () => {
  vi.resetModules();
  const { precargarFotoPerfil: precargar, fotoPerfil: foto } = await import('./foto-perfil.svelte');
  const leer = vi.mocked(perfilFoto);
  leer.mockRejectedValueOnce(new Error('lectura fallida')).mockResolvedValueOnce('recuperada');

  const fallida = precargar();
  expect(precargar()).toBe(fallida);
  await fallida;
  expect(foto.fallo).not.toBeNull();

  const reintento = precargar();
  expect(reintento).not.toBe(fallida);
  await reintento;
  expect(foto.datos).toBe('recuperada');
});

it('publica el avatar reducido tras decodificarlo y revoca la URL sustituida', async () => {
  const { promise: decodificada, resolve: terminar } = Promise.withResolvers<void>();
  const drawImage = vi.fn();
  const lienzo = {
    width: 0,
    height: 0,
    getContext: () => ({ drawImage }),
    toBlob: vi.fn((resolver: BlobCallback) => resolver(new Blob()))
  };
  const crear = vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:avatar');
  const revocar = vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {
    expect(fotoPerfil.datos).toBeNull();
  });
  vi.stubGlobal('document', { createElement: () => lienzo });
  vi.stubGlobal(
    'Image',
    class {
      src = '';
      naturalWidth = 1024;
      naturalHeight = 512;
      decode() {
        return this.src === 'blob:avatar' ? decodificada : Promise.resolve();
      }
    }
  );
  try {
    const anterior = fotoPerfil.datos;
    const leer = vi.mocked(perfilFoto);
    leer.mockResolvedValueOnce('foto grande').mockResolvedValueOnce(null);
    const cambio = actualizarFotoPerfil();
    await vi.waitFor(() => expect(crear).toHaveBeenCalledOnce());
    expect(fotoPerfil.datos).toBe(anterior);
    expect(lienzo.width).toBe(256);
    expect(lienzo.height).toBe(128);
    expect(drawImage).toHaveBeenCalledOnce();

    terminar();
    await cambio;
    expect(fotoPerfil.datos).toBe('blob:avatar');
    expect(revocar).not.toHaveBeenCalled();
    await actualizarFotoPerfil();
    expect(revocar).toHaveBeenCalledExactlyOnceWith('blob:avatar');
  } finally {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  }
});
