/** El programa de suelo pélvico, igual al del teléfono (`pelvic_floor_program.dart`). */
import type { Paso } from './secuencia.ts';

export type Indicacion =
  | 'squeeze'
  | 'release'
  | 'quickSqueeze'
  | 'quickRelease'
  | 'lengthenInhale'
  | 'lengthenExhale'
  | 'rest';

const NIVELES = [
  { sostener: 3, lentas: 5, rapidas: 5 },
  { sostener: 5, lentas: 8, rapidas: 8 },
  { sostener: 7, lentas: 10, rapidas: 10 },
  { sostener: 10, lentas: 10, rapidas: 10 },
  { sostener: 10, lentas: 12, rapidas: 15 }
] as const;

export const NIVEL_MAXIMO = NIVELES.length;
/** Sesiones completas en un nivel antes de sugerir el siguiente. */
export const SESIONES_PARA_SUBIR = 6;

const paso = (indicacion: Indicacion, segundos: number): Paso<Indicacion> => ({
  indicacion,
  segundos
});
const repetir = (n: number, ...pasos: Paso<Indicacion>[]) =>
  Array.from({ length: n }, () => pasos).flat();

export function pasosDePelvico(nivel: number): Paso<Indicacion>[] {
  const l = NIVELES[Math.min(NIVEL_MAXIMO, Math.max(1, nivel)) - 1] ?? NIVELES[0];
  return [
    ...repetir(l.lentas, paso('squeeze', l.sostener), paso('release', l.sostener)),
    paso('rest', 5),
    ...repetir(l.rapidas, paso('quickSqueeze', 1), paso('quickRelease', 1)),
    paso('rest', 3),
    // Siempre se termina soltando: tan importante como apretar.
    ...repetir(3, paso('lengthenInhale', 4), paso('lengthenExhale', 6))
  ];
}

export const pasosDeRelajar = (): Paso<Indicacion>[] =>
  repetir(6, paso('lengthenInhale', 5), paso('lengthenExhale', 6));

/** El nivel que conviene proponer; solo se sugiere, decide la persona. */
export const nivelSugerido = (nivel: number, sesiones: number): number | null =>
  nivel < NIVEL_MAXIMO && sesiones >= SESIONES_PARA_SUBIR ? nivel + 1 : null;

/** El tamaño del círculo, de 0 a 1: crece al apretar y se encoge al soltar. */
export function pulso(i: Indicacion, avance: number): number {
  const p = avance * avance * (3 - 2 * avance);
  if (i === 'squeeze' || i === 'quickSqueeze') return 0.55 + 0.45 * p;
  if (i === 'release' || i === 'quickRelease') return 1 - 0.45 * p;
  if (i === 'lengthenInhale') return 0.55 + 0.3 * p;
  return i === 'lengthenExhale' ? 0.85 - 0.3 * p : 0.55;
}
