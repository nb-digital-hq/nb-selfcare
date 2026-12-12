import { goto } from '$app/navigation';
import { page } from '$app/state';
import { estadoVistas } from './estadoVistas.svelte.ts';
import { ALIAS_SUBVISTAS, resolverSubvista, SUBVISTAS } from './subvista.ts';

type Espacio = keyof typeof SUBVISTAS;
export type SubvistaDe<E extends Espacio> = (typeof SUBVISTAS)[E][number];

/**
 * La subvista activa de un espacio, leída de la dirección y recordada en
 * `sc:estado-vistas`. Cambiarla reemplaza la entrada del historial en lugar de
 * apilar una por pestaña: volver atrás sale del espacio, no recorre sus pestañas.
 */
export function subvista<E extends Espacio>(espacio: E, defecto: SubvistaDe<E>) {
  const validas = SUBVISTAS[espacio] as readonly SubvistaDe<E>[];
  const alias = ALIAS_SUBVISTAS[espacio] as Record<string, SubvistaDe<E>>;
  return {
    get actual(): SubvistaDe<E> {
      return resolverSubvista(
        page.url.searchParams.get('vista'),
        estadoVistas.pestanas[espacio],
        validas,
        defecto,
        alias
      );
    },
    set actual(valor: SubvistaDe<E>) {
      estadoVistas.recordarPestana(espacio, valor);
      if (page.url.searchParams.get('vista') === valor) return;
      const url = new URL(page.url.href);
      url.searchParams.set('vista', valor);
      // `reset: false` conserva el foco en la pestaña y el desplazamiento.
      void goto(`${url.pathname}${url.search}`, { replace: true, reset: false });
    },
    /** Guarda la subvista llegada por enlace para el próximo regreso al espacio. */
    recordar() {
      estadoVistas.recordarPestana(espacio, this.actual);
    }
  };
}
