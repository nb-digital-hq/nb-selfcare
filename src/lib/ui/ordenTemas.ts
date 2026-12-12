/**
 * Orden único de presentación: primero los diez de NB SelfCare, luego el resto
 * de la suite en el orden canónico y al final los estilos personales.
 */
export const GRUPOS_TEMAS = [
  'nb_selfcare',
  'nb_hub',
  'nb_books',
  'nb_sound',
  'nb_capital',
  'nb_vault',
  'nb_memory',
  'personal'
] as const;

export type GrupoTema = (typeof GRUPOS_TEMAS)[number];
