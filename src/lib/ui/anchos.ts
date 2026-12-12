/**
 * Las tres clases de ancho de la carcasa.
 *
 * Es la **única fuente** de los puntos de corte, como en NB Books: la carcasa
 * pone `data-ancho` y las hojas de estilo deciden por ese atributo, nunca con una
 * consulta de medios por ancho (lo vigila `scripts/check-ui.mjs`).
 */

export type ClaseDeAncho = 'compacto' | 'medio' | 'amplio';

/**
 * Ancho mínimo, en píxeles CSS, de cada clase. Por debajo de 1080 la barra
 * lateral se queda en riel; por debajo de 720 se compactan los espacios del lienzo.
 */
export const ANCHO_MINIMO: Readonly<Record<ClaseDeAncho, number>> = {
  compacto: 0,
  medio: 720,
  amplio: 1080
};

/**
 * Un ancho medido en píxeles CSS, expresado a la escala 100 % de la interfaz.
 * La escala de Ajustes mueve el tamaño base (todo está en rem) pero no los píxeles
 * CSS que mide el navegador: a 150 % sobre 1280 px el contenido ocupa lo de
 * 1920 px, y sin esta conversión la carcasa seguía creyéndose amplia.
 */
export function aEscalaBase(px: number, escala: number): number {
  return Number.isFinite(escala) && escala > 0 ? (px * 100) / escala : px;
}

/** Clasifica un ancho. Un ancho no finito se trata como compacto. */
export function clasificarAncho(px: number): ClaseDeAncho {
  if (!Number.isFinite(px)) return 'compacto';
  if (px >= ANCHO_MINIMO.amplio) return 'amplio';
  if (px >= ANCHO_MINIMO.medio) return 'medio';
  return 'compacto';
}
