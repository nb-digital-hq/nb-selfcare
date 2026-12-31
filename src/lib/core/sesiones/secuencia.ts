/**
 * Una sesión guiada: indicaciones que duran unos segundos, una detrás de otra. Pura:
 * dado el tiempo transcurrido devuelve en cuál va. Las mismas reglas que en el teléfono
 * (`guided_sequence.dart`), para que una pausa dure y diga lo mismo en los dos.
 */
export interface Paso<T> {
  readonly indicacion: T;
  readonly segundos: number;
}

export interface Momento<T> {
  readonly indice: number;
  readonly paso: Paso<T>;
  /** Avance dentro del paso, de 0 a 1. */
  readonly avancePaso: number;
  readonly quedanPaso: number;
  readonly quedan: number;
  /** Avance de toda la sesión, de 0 a 1. */
  readonly avance: number;
  readonly hecha: boolean;
}

export const totalDe = <T>(pasos: readonly Paso<T>[]): number =>
  pasos.reduce((s, p) => s + p.segundos, 0);

const acotar = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

export function momentoDe<T>(pasos: readonly Paso<T>[], transcurrido: number): Momento<T> {
  const total = totalDe(pasos);
  const t = Number.isFinite(transcurrido) ? acotar(transcurrido, 0, total) : 0;
  const hecha = t >= total;
  let resto = t;
  let indice = 0;
  for (; indice < pasos.length - 1; indice++) {
    const dura = pasos[indice]?.segundos ?? 0;
    if (resto < dura) break;
    resto -= dura;
  }
  const paso = pasos[indice];
  if (!paso) throw new RangeError('Una sesión necesita al menos un paso');
  return {
    indice,
    paso,
    avancePaso: hecha ? 1 : acotar(resto / paso.segundos, 0, 1),
    quedanPaso: hecha ? 0 : Math.max(1, Math.ceil(paso.segundos - resto)),
    quedan: Math.ceil(total - t),
    avance: total === 0 ? 1 : t / total,
    hecha
  };
}

/** El segundo en que empieza un paso: para saltar adelante o atrás. */
export const inicioDe = <T>(pasos: readonly Paso<T>[], indice: number): number =>
  totalDe(pasos.slice(0, acotar(indice, 0, pasos.length)));

/** «2:05». */
export const reloj = (segundos: number): string => {
  const s = Math.max(0, Math.floor(segundos));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
};
