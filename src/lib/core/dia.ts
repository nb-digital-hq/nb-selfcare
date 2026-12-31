import { localeActual } from '#lib/i18n/index.ts';
/** La fecha del registro pertenece al día local, no al UTC. */
export function diaLocal(fecha = new Date()): string {
  return `${fecha.getFullYear()}-${String(fecha.getMonth() + 1).padStart(2, '0')}-${String(fecha.getDate()).padStart(2, '0')}`;
}
export function numero(n: number | null | undefined, decimales = 0): string {
  return n === null || n === undefined || !Number.isFinite(n)
    ? '—'
    : new Intl.NumberFormat(localeActual(), { maximumFractionDigits: decimales }).format(
        n === 0 ? 0 : n
      );
}
/** Un porcentaje entero (0–100) con la convención del idioma: «90 %» en español, «90%» en inglés y portugués. */
export function porcentaje(valor: number): string {
  return new Intl.NumberFormat(localeActual(), {
    style: 'percent',
    maximumFractionDigits: 0
  }).format(valor / 100);
}
export function hora(minutos: number): string {
  return `${String(Math.floor(minutos / 60)).padStart(2, '0')}:${String(minutos % 60).padStart(2, '0')}`;
}
export function minutos(hhmm: string): number {
  const [h = Number.NaN, m = Number.NaN] = hhmm.split(':').map(Number);
  return h * 60 + m;
}
/**
 * Horas con dos decimales a partir de minutos: lo que cabe en un campo de horas sin
 * perder ningún minuto (`Math.round(horas * 60)` devuelve los mismos).
 */
export function horasDeMinutos(total: number): number {
  return Math.round((total / 60) * 100) / 100;
}
/** Un día `AAAA-MM-DD` como lo lee una persona en su idioma («10 dic 2026»). */
export function diaLegible(dia: string): string {
  const [a, m, d] = dia.split('-').map(Number);
  if (!a || !m || !d) return dia;
  return new Intl.DateTimeFormat(localeActual(), {
    day: 'numeric',
    month: 'short',
    year: 'numeric'
  }).format(new Date(a, m - 1, d));
}
