/**
 * Resolución de la subvista de un espacio (`?vista=` en la dirección).
 *
 * La dirección manda: un enlace como `/comida?vista=nutricion` abre esa subvista al
 * instante. Sin parámetro, se recupera la última elegida en ese espacio; un valor
 * desconocido o manipulado nunca llega a la interfaz y cae en la subvista de fábrica.
 * Los alias conservan los enlaces de pestañas que se fundieron en otras.
 */
export function resolverSubvista<T extends string>(
  pedida: string | null | undefined,
  guardada: string | null | undefined,
  validas: readonly T[],
  defecto: T,
  alias: Readonly<Record<string, T>> = {}
): T {
  for (const candidata of [pedida, guardada]) {
    if (!candidata) continue;
    if ((validas as readonly string[]).includes(candidata)) return candidata as T;
    const destino = Object.hasOwn(alias, candidata) ? alias[candidata] : undefined;
    if (destino !== undefined) return destino;
  }
  return defecto;
}

/** Subvistas de cada espacio: la fuente común de las vistas y de la barra superior. */
export const SUBVISTAS = {
  comida: ['hoy', 'nutricion', 'cocina', 'semana', 'catalogo', 'combinaciones', 'recetas'],
  cuerpo: ['cuerpo', 'rutinas', 'ayuno'],
  cuidado: ['cuidados', 'carpeta'],
  causas: ['patrones', 'tendencias', 'guia']
} as const;

/** Pestañas antiguas que ahora viven dentro de otra subvista. */
export const ALIAS_SUBVISTAS: Readonly<Record<keyof typeof SUBVISTAS, Record<string, string>>> = {
  comida: { propio: 'catalogo', diario: 'hoy', compra: 'semana', plan: 'semana' },
  cuerpo: { peso: 'cuerpo', medidas: 'cuerpo' },
  cuidado: {
    pausas: 'cuidados',
    tratamientos: 'cuidados',
    habitos: 'cuidados',
    salud: 'cuidados',
    digestion: 'cuidados',
    libre: 'cuidados',
    bienestar: 'carpeta'
  },
  causas: { semana: 'tendencias', historial: 'tendencias', aprender: 'guia' }
};

/** El alcance de la búsqueda superior según el espacio y su subvista. */
export function alcanceDeBusqueda(
  ruta: string,
  pedida: string | null,
  guardadas: Readonly<Record<string, string>>
): 'alimentos' | 'recetas' | 'ejercicios' {
  if (ruta.startsWith('/comida')) {
    const vista = resolverSubvista(
      pedida,
      guardadas.comida,
      SUBVISTAS.comida,
      'hoy',
      ALIAS_SUBVISTAS.comida as Record<string, (typeof SUBVISTAS.comida)[number]>
    );
    return vista === 'cocina' ? 'recetas' : 'alimentos';
  }
  if (ruta.startsWith('/cuerpo')) {
    const vista = resolverSubvista(
      pedida,
      guardadas.cuerpo,
      SUBVISTAS.cuerpo,
      'cuerpo',
      ALIAS_SUBVISTAS.cuerpo as Record<string, (typeof SUBVISTAS.cuerpo)[number]>
    );
    return vista === 'rutinas' ? 'ejercicios' : 'alimentos';
  }
  return 'alimentos';
}
