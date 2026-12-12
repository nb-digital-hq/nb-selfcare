/**
 * Lo que se ahorra en un contador de «Libre»: dinero, unidades y tiempo, desde el
 * inicio de la racha actual y con los valores diarios que anotó la persona.
 */
export interface Ahorro {
  dias: number;
  dinero: number | null;
  unidades: number | null;
  minutos: number | null;
}

export function ahorro(
  c: {
    inicio: string;
    costeDiario: number | null;
    unidadesDiarias: number | null;
    minutosDiarios: number | null;
  },
  ahora: Date = new Date()
): Ahorro {
  const inicio = new Date(c.inicio);
  const dias = Number.isNaN(inicio.getTime())
    ? 0
    : Math.max(0, (ahora.getTime() - inicio.getTime()) / 86_400_000);
  const por = (v: number | null) => (v === null || v <= 0 ? null : v * dias);
  return {
    dias,
    dinero: por(c.costeDiario),
    unidades: por(c.unidadesDiarias),
    minutos: por(c.minutosDiarios)
  };
}
