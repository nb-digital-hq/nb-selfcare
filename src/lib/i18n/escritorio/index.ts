/**
 * Los textos de los módulos de pantalla grande y de la paridad con el teléfono.
 * Se cargan con las vistas que los usan, nunca en el arranque.
 */
import { registrar } from '../idioma.svelte';
import { esEscritorio } from './es';

export type { TextosEscritorio } from './es';

export const textosEscritorio = registrar(esEscritorio, {
  en: () => import('./en').then((m) => m.enEscritorio),
  pt: () => import('./pt').then((m) => m.ptEscritorio)
});
