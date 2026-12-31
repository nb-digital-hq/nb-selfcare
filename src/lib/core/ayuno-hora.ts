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

/**
 * Minutos desde un inicio con su día (`AAAA-MM-DD` y `HH:MM`), para corregir un ayuno
 * en curso. Con la hora sola, un ayuno de más de un día perdía 24 horas al guardar.
 * `null` si algo no se entiende o si queda en el futuro.
 */
export function minutosDesdeDia(
  dia: string,
  hora: string,
  ahora: Date = new Date()
): number | null {
  const d = /^(\d{4})-(\d{2})-(\d{2})$/.exec(dia);
  const h = /^([01]\d|2[0-3]):([0-5]\d)$/.exec(hora);
  if (!d || !h) return null;
  const inicio = new Date(Number(d[1]), Number(d[2]) - 1, Number(d[3]), Number(h[1]), Number(h[2]));
  const minutos = Math.floor((ahora.getTime() - inicio.getTime()) / 60000);
  return minutos < 0 ? null : minutos;
}

/** `HH:MM` local de un instante ISO local (`YYYY-MM-DDTHH:MM:SS`), para precargar el campo. */
export function horaDeInicio(iso: string): string {
  return /T(\d{2}:\d{2})/.exec(iso)?.[1] ?? '';
}

/** `HH:MM` local de un instante. */
export function horaActual(ahora: Date = new Date()): string {
  return `${String(ahora.getHours()).padStart(2, '0')}:${String(ahora.getMinutes()).padStart(2, '0')}`;
}
