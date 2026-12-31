/** Los ritmos de respiración, iguales a los del teléfono (`breathing.dart`). */
import type { Paso } from './secuencia.ts';

export type Fase = 'inhale' | 'holdIn' | 'exhale' | 'holdOut';
export type ClavePatron = 'box' | 'triangle' | 'relax' | 'coherence';

export interface Patron {
  readonly clave: ClavePatron;
  readonly fases: readonly Paso<Fase>[];
}

const fase = (indicacion: Fase, segundos: number): Paso<Fase> => ({ indicacion, segundos });

export const PATRONES: readonly Patron[] = [
  {
    clave: 'coherence',
    fases: [fase('inhale', 5), fase('exhale', 5)]
  },
  {
    clave: 'triangle',
    fases: [fase('inhale', 4), fase('holdIn', 4), fase('exhale', 4)]
  },
  {
    clave: 'box',
    fases: [fase('inhale', 4), fase('holdIn', 4), fase('exhale', 4), fase('holdOut', 4)]
  },
  {
    clave: 'relax',
    fases: [fase('inhale', 4), fase('holdIn', 7), fase('exhale', 8)]
  }
];

export const MINUTOS = [1, 3, 5] as const;

export const patronDe = (clave: string): Patron =>
  PATRONES.find((p) => p.clave === clave) ?? (PATRONES[0] as Patron);

export const segundosDeCiclo = (p: Patron): number => p.fases.reduce((s, f) => s + f.segundos, 0);

/** «4-7-8». */
export const ritmoDe = (p: Patron): string => p.fases.map((f) => f.segundos).join('-');

/** Respiraciones enteras: una sesión nunca se corta a mitad de una exhalación. */
export const ciclosDe = (p: Patron, minutos: number): number =>
  Math.max(1, Math.round((minutos * 60) / segundosDeCiclo(p)));

export const pasosDeRespiracion = (p: Patron, minutos: number): Paso<Fase>[] =>
  Array.from({ length: ciclosDe(p, minutos) }, () => p.fases).flat();

const suave = (x: number) => (x < 0.5 ? 2 * x * x : 1 - (-2 * x + 2) ** 2 / 2);

/** Los pulmones, de 0 (vacíos) a 1 (llenos). */
export function pulmon(f: Fase, avance: number): number {
  if (f === 'holdIn') return 1;
  if (f === 'holdOut') return 0;
  return f === 'inhale' ? suave(avance) : 1 - suave(avance);
}
