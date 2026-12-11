/**
 * Convierte la hora de inicio real de un ayuno (`HH:MM`) en los minutos que han
 * pasado desde entonces, que es lo que piden `ayunoEmpezar` y `ayunoAjustar`.
 *
 * Una hora posterior a la actual se entiende como de ayer: nadie empieza un ayuno
 * en el futuro, y quien cena a las 21:00 lo anota pasada la medianoche.
 */
export function minutosDesde(hora: string, ahora: Date = new Date()): number | null {
  const partes = /^([01]\d|2[0-3]):([0-5]\d)$/.exec(hora);
  if (!partes) return null;
  const inicio = new Date(ahora);
  inicio.setHours(Number(partes[1]), Number(partes[2]), 0, 0);
  if (inicio.getTime() > ahora.getTime()) inicio.setDate(inicio.getDate() - 1);
  return Math.round((ahora.getTime() - inicio.getTime()) / 60000);
}

/** `HH:MM` local de un instante ISO local (`YYYY-MM-DDTHH:MM:SS`), para precargar el campo. */
export function horaDeInicio(iso: string): string {
  return /T(\d{2}:\d{2})/.exec(iso)?.[1] ?? '';
}

/** `HH:MM` local de un instante. */
export function horaActual(ahora: Date = new Date()): string {
  return `${String(ahora.getHours()).padStart(2, '0')}:${String(ahora.getMinutes()).padStart(2, '0')}`;
}
