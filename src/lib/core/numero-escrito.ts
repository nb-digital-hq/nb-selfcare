/**
 * Lee un número escrito a mano, con el separador de quien lo escribe: «25.000»,
 * «25,000», «1.234,56» o «4,5». `null` si está vacío y `NaN` si no se entiende.
 *
 * Los precios lo necesitan: con `Number('25.000')`, veinticinco mil por kilo se
 * guardaba como veinticinco. Un solo separador seguido de tres cifras es de miles;
 * ningún precio por kilo se escribe con milésimas, salvo «0,250», que empieza por cero.
 */
export function numeroEscrito(texto: string): number | null {
  const limpio = texto.replace(/[\s\u00a0\u202f$€£]/g, '');
  if (limpio === '') return null;
  if (!/^\d+(?:[.,]\d+)*$/.test(limpio)) return Number.NaN;
  const ultimo = Math.max(limpio.lastIndexOf('.'), limpio.lastIndexOf(','));
  if (ultimo === -1) return Number(limpio);
  const separador = limpio[ultimo] ?? '.';
  const veces = limpio.split(separador).length - 1;
  const dosSeparadores = limpio.includes('.') && limpio.includes(',');
  const deMiles =
    !dosSeparadores && (veces > 1 || (limpio.length - ultimo === 4 && !limpio.startsWith('0')));
  if (deMiles || (dosSeparadores && veces > 1)) return Number(limpio.replace(/[.,]/g, ''));
  return Number(`${limpio.slice(0, ultimo).replace(/[.,]/g, '')}.${limpio.slice(ultimo + 1)}`);
}
