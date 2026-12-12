import { perfilFoto } from './ipc/escritorio';
import { Recurso } from './recurso.svelte';

export const fotoPerfil = new Recurso<string | null>();

let precarga: Promise<void> | undefined;
let avatarPublicado: string | null = null;

export function precargarFotoPerfil(): Promise<void> {
  precarga ??= actualizarFotoPerfil()
    .then(() => {
      if (fotoPerfil.fallo) precarga = undefined;
    })
    .catch((causa: unknown) => {
      precarga = undefined;
      throw causa;
    });
  return precarga;
}

export async function actualizarFotoPerfil(): Promise<void> {
  let candidato: string | null = null;
  await fotoPerfil.cargar(async () => {
    const cruda = await perfilFoto();
    const datos = await optimizarParaAvatar(cruda);
    if (datos !== cruda) candidato = datos;
    return datos;
  });
  if (candidato && fotoPerfil.datos !== candidato) URL.revokeObjectURL(candidato);
  if (avatarPublicado && fotoPerfil.datos !== avatarPublicado) {
    URL.revokeObjectURL(avatarPublicado);
    avatarPublicado = null;
  }
  if (candidato && fotoPerfil.datos === candidato) avatarPublicado = candidato;
}

async function optimizarParaAvatar(cruda: string | null): Promise<string | null> {
  if (!cruda || typeof document === 'undefined' || typeof URL?.createObjectURL !== 'function') {
    return cruda;
  }

  let url: string | undefined;
  try {
    const imagen = new Image();
    imagen.src = cruda;
    await imagen.decode();

    const lado = Math.max(imagen.naturalWidth, imagen.naturalHeight);
    if (lado <= 256 && cruda.length <= 120_000) return cruda;

    const escala = Math.min(1, 256 / lado);
    const lienzo = document.createElement('canvas');
    lienzo.width = Math.max(1, Math.round(imagen.naturalWidth * escala));
    lienzo.height = Math.max(1, Math.round(imagen.naturalHeight * escala));
    const contexto = lienzo.getContext('2d');
    if (!contexto) return cruda;
    contexto.drawImage(imagen, 0, 0, lienzo.width, lienzo.height);

    const blob =
      (await new Promise<Blob | null>((resolver) => lienzo.toBlob(resolver, 'image/webp', 0.9))) ??
      (await new Promise<Blob | null>((resolver) => lienzo.toBlob(resolver, 'image/png')));
    if (!blob) return cruda;
    url = URL.createObjectURL(blob);
    const pre = new Image();
    pre.src = url;
    await pre.decode();
    return url;
  } catch {
    if (url) URL.revokeObjectURL(url);
    return cruda;
  }
}
