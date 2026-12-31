/** La rejilla del año: semanas en columnas, de lunes a domingo. */
import type { Anio } from '#lib/bindings/Anio.ts';

export const CLASES = [
  'comida',
  'agua',
  'movimiento',
  'calma',
  'habitos',
  'diario',
  'sueno',
  'peso'
] as const;
export type ClaseDelAnio = (typeof CLASES)[number];

export interface Casilla {
  readonly dia: string;
  readonly columna: number;
  /** 0 = lunes. */
  readonly fila: number;
  readonly mes: number;
  readonly clases: readonly ClaseDelAnio[];
}

const dos = (n: number) => String(n).padStart(2, '0');

export function rejilla(a: Anio): Casilla[] {
  const por = new Map(a.dias.map((d) => [d.dia, d.clases as ClaseDelAnio[]]));
  const primero = (new Date(Date.UTC(a.anio, 0, 1)).getUTCDay() + 6) % 7;
  const total = (Date.UTC(a.anio + 1, 0, 1) - Date.UTC(a.anio, 0, 1)) / 86_400_000;
  return Array.from({ length: total }, (_, i) => {
    const f = new Date(Date.UTC(a.anio, 0, 1 + i));
    const dia = `${a.anio}-${dos(f.getUTCMonth() + 1)}-${dos(f.getUTCDate())}`;
    return {
      dia,
      columna: Math.floor((i + primero) / 7),
      fila: (i + primero) % 7,
      mes: f.getUTCMonth(),
      clases: por.get(dia) ?? []
    };
  });
}

/** De 0 a 4: cuántas cosas distintas hubo, no cuánto de cada una. */
export const nivelDe = (clases: readonly string[], filtro: string | null): number =>
  filtro ? (clases.includes(filtro) ? 3 : 0) : Math.min(4, clases.length);

/** La columna en la que empieza cada mes, para rotularlo. */
export const columnasDeMes = (casillas: readonly Casilla[]): number[] =>
  Array.from({ length: 12 }, (_, m) => casillas.find((c) => c.mes === m)?.columna ?? 0);
