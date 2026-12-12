/**
 * Geometría de la barra de rango de un biomarcador: dónde empieza y acaba la franja
 * orientativa y dónde cae el valor, en porcentajes de 0 a 100 de una escala que
 * siempre contiene a los tres con margen. Un rango abierto («< 100») se dibuja
 * desde cero o hasta el borde.
 */
export interface Rango {
  readonly desde: number;
  readonly hasta: number;
  readonly valor: number;
}

export function rangoVisual(
  valor: number,
  minimo: number | null,
  maximo: number | null
): Rango | null {
  if (!Number.isFinite(valor) || (minimo === null && maximo === null)) return null;
  const referencia = [minimo, maximo].filter((v): v is number => v !== null);
  const bajo = Math.min(valor, ...referencia);
  const alto = Math.max(valor, ...referencia);
  const tramo = minimo !== null && maximo !== null ? maximo - minimo : Math.max(...referencia);
  const margen = Math.max(tramo * 0.5, (alto - bajo) * 0.15, Math.abs(alto) * 0.05, 1e-6);
  const inicio = Math.max(0, bajo - margen);
  const fin = alto + margen;
  const pct = (v: number) => Math.min(100, Math.max(0, ((v - inicio) / (fin - inicio)) * 100));
  return {
    desde: minimo === null ? 0 : pct(minimo),
    hasta: maximo === null ? 100 : pct(maximo),
    valor: pct(valor)
  };
}
