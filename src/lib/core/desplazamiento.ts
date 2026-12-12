/**
 * Recuerda dónde se quedó el desplazamiento de un contenedor y lo devuelve al
 * volver, también entre sesiones (`sc:estado-vistas`). El contenido suele llegar
 * después de pintar la vista: se reintenta hasta que la altura alcanza o pasa un
 * segundo, y se deja de insistir en cuanto la persona desplaza por su cuenta.
 */
import { untrack } from 'svelte';

import { estadoVistas } from './estadoVistas.svelte.ts';

const ESPERA_MAXIMA_MS = 1000;

export function restaurarDesplazamiento(nodo: HTMLElement, clave: string): () => void {
  // Sin `untrack`, el efecto que llama a esto quedaría suscrito a lo guardado:
  // cada fotograma de desplazamiento lo volvería a lanzar y devolvería la vista
  // al fotograma anterior, que se nota como un desplazamiento a tirones.
  const objetivo = untrack(() => estadoVistas.desplazamientos[clave] ?? 0);
  let activo = true;
  const inicio = performance.now();
  const parar = () => {
    activo = false;
  };
  nodo.addEventListener('wheel', parar, { once: true, passive: true });
  nodo.addEventListener('keydown', parar, { once: true });
  nodo.addEventListener('pointerdown', parar, { once: true });
  const intentar = () => {
    if (!activo) return;
    nodo.scrollTop = objetivo;
    const alcanzado = Math.abs(nodo.scrollTop - objetivo) < 2;
    if (!alcanzado && performance.now() - inicio < ESPERA_MAXIMA_MS)
      requestAnimationFrame(intentar);
  };
  requestAnimationFrame(intentar);
  return () => {
    activo = false;
    nodo.removeEventListener('wheel', parar);
    nodo.removeEventListener('keydown', parar);
    nodo.removeEventListener('pointerdown', parar);
  };
}

/** Apunta el desplazamiento al ritmo de los fotogramas, no de cada evento. */
export function seguirDesplazamiento(nodo: HTMLElement, clave: () => string): () => void {
  let pendiente = 0;
  const alDesplazar = () => {
    if (pendiente) return;
    pendiente = requestAnimationFrame(() => {
      pendiente = 0;
      estadoVistas.recordarDesplazamiento(clave(), nodo.scrollTop);
    });
  };
  nodo.addEventListener('scroll', alDesplazar, { passive: true });
  return () => {
    if (pendiente) cancelAnimationFrame(pendiente);
    nodo.removeEventListener('scroll', alDesplazar);
  };
}
