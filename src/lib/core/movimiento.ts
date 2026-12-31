/**
 * Texto visible de un movimiento del historial.
 *
 * El historial devuelve los identificadores tal como los guarda el esquema compartido con
 * el teléfono (`weights`, `oxygen`, `active_break`...). Se traducen aquí, en un solo sitio,
 * para que Hoy y la tabla de Análisis digan lo mismo; un identificador desconocido se
 * muestra tal cual antes que ocultar el registro.
 */

import { numero } from '#lib/core/dia.ts';
import type { Movimiento } from '#lib/core/ipc/index.ts';
import { textos } from '#lib/i18n/index.ts';

const CATEGORIAS: Record<string, keyof typeof textos.categorias> = {
  weights: 'pesas',
  calisthenics: 'calistenia',
  cardio: 'cardio',
  sports: 'deporte'
};
const INTENSIDADES: Record<string, keyof typeof textos.intensidades> = {
  light: 'suave',
  moderate: 'moderada',
  intense: 'intensa'
};
const SESIONES: Record<string, 'pausaActiva' | 'sueloPelvico' | 'respiracion'> = {
  active_break: 'pausaActiva',
  pelvic_floor: 'sueloPelvico',
  breathing: 'respiracion'
};

// Los diccionarios llegan envueltos para seguir el idioma activo: se exige texto, porque una
// clave heredada como `toString` también existe en el objeto.
function de(mapa: object, clave: string): string | undefined {
  const valor: unknown = Object.hasOwn(mapa, clave) ? Reflect.get(mapa, clave) : undefined;
  return typeof valor === 'string' ? valor : undefined;
}

export function tituloMovimiento(m: Movimiento): string {
  switch (m.tipo) {
    case 'entreno': {
      const c = Object.hasOwn(CATEGORIAS, m.titulo) ? CATEGORIAS[m.titulo] : undefined;
      return c ? textos.categorias[c] : m.titulo;
    }
    case 'signo':
      // La etiqueta del formulario lleva la unidad entre paréntesis; en una lista sobra.
      return de(textos.vitales, m.titulo)?.replace(/\s*\([^)]*\)$/, '') ?? m.titulo;
    case 'sesion': {
      const s = Object.hasOwn(SESIONES, m.titulo) ? SESIONES[m.titulo] : undefined;
      return s ? textos.ui[s] : m.titulo;
    }
    case 'sintoma':
      return de(textos.catalogo, m.titulo) ?? m.titulo;
    default:
      return m.titulo;
  }
}

/** Las unidades de cada tipo; el ánimo, los síntomas y la digestión van sobre cinco. */
function conUnidad(m: Movimiento): string {
  const valor = numero(m.valor, 1);
  const u = textos.unidades;
  if (m.valor === null) return valor;
  switch (m.tipo) {
    case 'comida':
      return `${numero(m.valor)} ${u.kcal}`;
    case 'agua':
      return `${valor} ${u.ml}`;
    case 'peso':
      return `${valor} ${u.kg}`;
    case 'cafeina':
      return `${valor} ${u.mg}`;
    case 'entreno':
    case 'sesion':
      return `${valor} ${u.min}`;
    case 'diario':
    case 'sintoma':
    case 'digestion':
      return `${valor}/5`;
    default:
      return valor;
  }
}

/**
 * Valor con su detalle: la tensión como sistólica/diastólica, la cintura con su rótulo y
 * el entrenamiento con sus minutos e intensidad.
 */
export function valorMovimiento(m: Movimiento): string {
  const valor = conUnidad(m);
  if (!m.detalle) return valor;
  if (m.tipo === 'entreno') {
    const i = Object.hasOwn(INTENSIDADES, m.detalle) ? INTENSIDADES[m.detalle] : undefined;
    return `${valor} · ${i ? textos.intensidades[i] : m.detalle}`;
  }
  if (m.tipo === 'signo') return `${valor}/${numero(Number(m.detalle), 0)}`;
  if (m.tipo === 'peso' && m.detalle.startsWith('waist:')) {
    const cintura = Number(m.detalle.slice('waist:'.length));
    return `${valor} · ${textos.ui.cintura.replace(/\s*\([^)]*\)$/, '')} ${numero(cintura, 1)}`;
  }
  return `${valor} · ${m.detalle}`;
}
