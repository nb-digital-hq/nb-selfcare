import { textos } from '#lib/i18n/index.ts';
import type { NombreDeIcono } from '#lib/ui/iconos.ts';

export interface Destino {
  readonly id: string;
  readonly ruta: string;
  readonly etiqueta: string;
  readonly icono: NombreDeIcono;
  readonly rutasHijas?: readonly string[];
}

export interface Seccion {
  readonly id: string;
  readonly etiqueta: string;
  readonly destinos: readonly Destino[];
}

function destino(
  id: string,
  ruta: string,
  clave: keyof typeof textos.nav,
  icono: NombreDeIcono,
  rutasHijas?: readonly string[]
): Destino {
  return {
    id,
    ruta,
    get etiqueta() {
      return String(textos.nav[clave]);
    },
    icono,
    rutasHijas
  };
}

/**
 * Los cinco espacios de trabajo principales agrupados en dos bloques, con
 * Perfil y Ajustes anclados al pie (nivel escritorio NB Sound / NB Books).
 */
export const SECCIONES: readonly Seccion[] = [
  {
    id: 'dia',
    get etiqueta() {
      return textos.nav.tuDia;
    },
    destinos: [
      destino('hoy', '/', 'hoy', 'inicio'),
      destino('comida', '/comida', 'nutricion', 'comida', ['/cocina', '/semana']),
      destino('cuerpo', '/cuerpo', 'cuerpo', 'cuerpo', ['/rutinas', '/ayuno']),
      destino('cuidado', '/cuidado', 'cuidado', 'cuidado', ['/carpeta'])
    ]
  },
  {
    id: 'experiencias',
    get etiqueta() {
      return textos.nav.experiencias;
    },
    destinos: [
      destino('movimiento', '/movimiento', 'movimiento', 'movimiento'),
      destino('calma', '/calma', 'calma', 'calma'),
      destino('libre', '/libre', 'libre', 'libre')
    ]
  },
  {
    id: 'entiende',
    get etiqueta() {
      return textos.nav.entiende;
    },
    destinos: [
      destino('causas', '/causas', 'analisis', 'tablero', ['/aprender']),
      destino('anio', '/anio', 'anio', 'plan')
    ]
  }
];

export const PERFIL: Destino = destino('perfil', '/perfil', 'perfil', 'cuenta', ['/importar']);
export const AJUSTES: Destino = destino('ajustes', '/ajustes', 'ajustes', 'ajustes');

/** Rutas internas o heredadas válidas fuera de la barra lateral principal. */
export const SECUNDARIOS: readonly Destino[] = [
  destino('cocina', '/cocina', 'cocina', 'cocina'),
  destino('semana', '/semana', 'semana', 'plan'),
  destino('rutinas', '/rutinas', 'rutinas', 'pesa'),
  destino('ayuno', '/ayuno', 'ayuno', 'reloj'),
  destino('carpeta', '/carpeta', 'carpeta', 'carpetaMedica'),
  destino('aprender', '/aprender', 'aprender', 'aprender'),
  destino('importar', '/importar', 'importar', 'importar')
];

/** Todos los destinos, en el orden de la barra. */
export const DESTINOS: readonly Destino[] = [
  ...SECCIONES.flatMap((s) => s.destinos),
  ...SECUNDARIOS,
  PERFIL,
  AJUSTES
];

export function estaActivo(destino: Destino, ruta: string): boolean {
  if (destino.ruta === '/') return ruta === '/' || ruta === '';
  if (ruta === destino.ruta || ruta.startsWith(`${destino.ruta}/`)) return true;
  return (destino.rutasHijas ?? []).some((hija) => ruta === hija || ruta.startsWith(`${hija}/`));
}

/** Solo se restaura una ruta propia conocida; nunca URLs ni rutas arbitrarias. */
export function rutaGuardadaValida(ruta: string | null): ruta is string {
  return DESTINOS.some((d) => d.ruta === ruta);
}

/** Tauri puede abrir con pathname vacío; solo se restaura desde esa raíz inicial. */
export function rutaDeArranque(actual: string, guardada: string | null): string | null {
  return (actual === '' || actual === '/') && rutaGuardadaValida(guardada) && guardada !== '/'
    ? guardada
    : null;
}
