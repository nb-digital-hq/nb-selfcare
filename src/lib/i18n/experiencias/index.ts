/**
 * Los textos de las experiencias a pantalla completa. Se cargan con sus vistas,
 * nunca en el arranque.
 */
import { registrar } from '../idioma.svelte';
import { esExperiencias } from './es';

export type { TextosExperiencias } from './es';

export const textosExperiencias = registrar(esExperiencias, {
  en: () => import('./en').then((m) => m.enExperiencias),
  pt: () => import('./pt').then((m) => m.ptExperiencias)
});
