/** Duraciones escritas en el idioma de la interfaz. */
import { lapso, partes } from '#lib/core/libre.ts';
import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';

/** Una duración redonda: «3 semanas». */
export function escribirLapso(segundos: number): string {
  const { unidad, n } = lapso(segundos);
  return t.libre.lapso[unidad](n);
}

/** Lo que falta o lo que va, en corto: «12 d 4 h». */
export function escribirCorto(segundos: number): string {
  const p = partes(segundos);
  if (p.dias > 0) return t.libre.corto.diasHoras(p.dias, p.horas);
  if (p.horas > 0) return t.libre.corto.horasMinutos(p.horas, p.minutos);
  return t.libre.corto.minutos(p.minutos);
}

/** Lo que falta para algo lejano, sin horas que no dicen nada: «5 años», «11 meses». */
export function escribirFalta(segundos: number): string {
  const dias = segundos / 86_400;
  if (dias >= 548) return t.libre.lapso.anios(Math.round(dias / 365));
  if (dias >= 60) return t.libre.lapso.meses(Math.round(dias / 30.4));
  return escribirCorto(segundos);
}
