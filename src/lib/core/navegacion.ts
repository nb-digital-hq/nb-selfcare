import { textos } from '#lib/i18n/index.ts';
import type { NombreDeIcono } from '#lib/ui/iconos.ts';

export interface Destino {
  readonly id: string;
  readonly ruta: string;
  readonly etiqueta: string;
  readonly icono: NombreDeIcono;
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
  icono: NombreDeIcono
): Destino {
  return {
    id,
    ruta,
    get etiqueta() {
      return String(textos.nav[clave]);
    },
    icono
  };
}

/**
 * La barra lateral en tres grupos (ADR-007): lo de cada día, lo que se planifica
 * con calma en pantalla grande y lo que ayuda a entender. Perfil y Ajustes van
 * al pie, fuera de los grupos.
 */
export const SECCIONES: readonly Seccion[] = [
  {
    id: 'dia',
    get etiqueta() {
      return textos.nav.tuDia;
    },
    destinos: [
      destino('hoy', '/', 'hoy', 'inicio'),
      destino('comida', '/comida', 'comida', 'comida'),
      destino('cuerpo', '/cuerpo', 'cuerpo', 'cuerpo'),
      destino('cuidado', '/cuidado', 'cuidado', 'cuidado'),
      destino('ayuno', '/ayuno', 'ayuno', 'reloj')
    ]
  },
  {
    id: 'planifica',
    get etiqueta() {
      return textos.nav.planifica;
    },
    destinos: [
      destino('cocina', '/cocina', 'cocina', 'cocina'),
      destino('semana', '/semana', 'semana', 'plan'),
      destino('rutinas', '/rutinas', 'rutinas', 'pesa')
    ]
  },
  {
    id: 'entiende',
    get etiqueta() {
      return textos.nav.entiende;
    },
    destinos: [
      destino('causas', '/causas', 'causas', 'bombilla'),
      destino('carpeta', '/carpeta', 'carpeta', 'carpetaMedica'),
      destino('aprender', '/aprender', 'aprender', 'aprender')
    ]
  }
];

export const PERFIL: Destino = destino('perfil', '/perfil', 'perfil', 'cuenta');
export const AJUSTES: Destino = destino('ajustes', '/ajustes', 'ajustes', 'ajustes');

/**
 * Destinos sin entrada en la barra lateral, para que quepa sin desplazarse: el
 * importador se abre desde Causa y efecto y desde Ajustes → Copias.
 */
export const SECUNDARIOS: readonly Destino[] = [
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
  return ruta === destino.ruta || ruta.startsWith(`${destino.ruta}/`);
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
