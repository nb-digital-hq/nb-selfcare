/**
 * Estado de navegación que sobrevive entre sesiones (`sc:estado-vistas`), igual que
 * `ns:estado-vistas` de NB Sound: la última vista, la sección de Ajustes y la pestaña
 * elegida en cada vista (la barra lateral compacta ya la guarda `apariencia`). Las búsquedas escritas no se
 * guardan: se abren limpias.
 *
 * Vive en el almacenamiento del webview, que es de este equipo. Si falta o está
 * dañado, se sigue con lo de fábrica.
 */

export const CLAVE_ESTADO_VISTAS = 'sc:estado-vistas';

export interface Guardado {
  seccionAjustes?: string;
  pestanas?: Record<string, string>;
}

const corto = (v: unknown, max = 60): v is string => typeof v === 'string' && v.length <= max;

export function analizar(crudo: string | null): Guardado {
  let v: Record<string, unknown>;
  try {
    const leido = JSON.parse(crudo ?? 'null');
    if (!leido || typeof leido !== 'object' || Array.isArray(leido)) return {};
    v = leido as Record<string, unknown>;
  } catch {
    return {};
  }
  const r: Guardado = {};
  if (corto(v.seccionAjustes, 40)) r.seccionAjustes = v.seccionAjustes;
  if (v.pestanas && typeof v.pestanas === 'object' && !Array.isArray(v.pestanas)) {
    const p: Record<string, string> = {};
    for (const [k, val] of Object.entries(v.pestanas as Record<string, unknown>).slice(0, 40))
      if (corto(k, 40) && corto(val)) p[k] = val;
    r.pestanas = p;
  }
  return r;
}

function almacen(): Storage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

class EstadoVistas {
  seccionAjustes = $state<string | undefined>(undefined);
  pestanas = $state<Record<string, string>>({});

  constructor() {
    const g = analizar(almacen()?.getItem(CLAVE_ESTADO_VISTAS) ?? null);
    this.seccionAjustes = g.seccionAjustes;
    this.pestanas = g.pestanas ?? {};
  }

  recordarPestana(vista: string, valor: string) {
    if (this.pestanas[vista] === valor) return;
    this.pestanas = { ...this.pestanas, [vista]: valor };
  }

  instantanea(): Guardado {
    return {
      seccionAjustes: this.seccionAjustes,
      pestanas: this.pestanas
    };
  }
}

export const estadoVistas = new EstadoVistas();

// Se escribe en cuanto cambia algo; sin almacenamiento se sigue sin recordar.
if (typeof window !== 'undefined') {
  $effect.root(() => {
    $effect(() => {
      const json = JSON.stringify(estadoVistas.instantanea());
      try {
        almacen()?.setItem(CLAVE_ESTADO_VISTAS, json);
      } catch {
        /* cuota o modo privado */
      }
    });
  });
}
