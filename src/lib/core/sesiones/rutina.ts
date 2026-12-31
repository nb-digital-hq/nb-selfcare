/** Un día de una rutina, convertido en lo que hay que ir haciendo. */
import type { BloqueConNombre } from '#lib/bindings/index.ts';
import type { Zona } from '#lib/bindings/Zona.ts';

export type PasoRutina =
  | {
      readonly tipo: 'serie';
      readonly ejercicio: string;
      readonly nombre: string;
      readonly zonas: readonly Zona[];
      readonly serie: number;
      readonly series: number;
      /** Repeticiones, o segundos si `porTiempo`. */
      readonly cantidad: number;
      readonly porTiempo: boolean;
    }
  | { readonly tipo: 'descanso'; readonly segundos: number };

/** Los días con ejercicios, de lunes (1) a domingo (7). */
export const diasDe = (bloques: readonly BloqueConNombre[]): number[] =>
  [...new Set(bloques.map((b) => b.bloque.dia))].sort((a, b) => a - b);

/** El día que toca: hoy si tiene ejercicios; si no, el siguiente de la semana. */
export function diaQueToca(dias: readonly number[], hoy: number): number | null {
  return dias.find((d) => d >= hoy) ?? dias[0] ?? null;
}

export function pasosDeRutina(bloques: readonly BloqueConNombre[], dia: number): PasoRutina[] {
  const pasos: PasoRutina[] = [];
  for (const b of bloques.filter((x) => x.bloque.dia === dia)) {
    for (let serie = 1; serie <= b.bloque.series; serie++) {
      pasos.push({
        tipo: 'serie',
        ejercicio: b.bloque.ejercicio,
        nombre: b.nombre,
        zonas: b.zonas,
        serie,
        series: b.bloque.series,
        cantidad: b.bloque.repeticiones,
        porTiempo: b.porTiempo
      });
      if (b.bloque.descansoS > 0) pasos.push({ tipo: 'descanso', segundos: b.bloque.descansoS });
    }
  }
  // Tras la última serie no hay nada para lo que descansar.
  if (pasos.at(-1)?.tipo === 'descanso') pasos.pop();
  return pasos;
}
