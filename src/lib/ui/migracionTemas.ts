/**
 * Los identificadores del catálogo anterior de veinticuatro temas y su
 * equivalente en el de la suite. Es la misma tabla que `preferencias.rs`: el
 * runtime ya devuelve el id migrado, y esta copia cubre la caché del webview
 * escrita antes de la migración.
 */
export const TEMA_DE_FABRICA = 'selfcare_pulso_nocturno';
export const TEMA_CLARO_DE_FABRICA = 'selfcare_lino_carmesi';

const ANTERIORES: Readonly<Record<string, string>> = {
  samsung_dark: 'selfcare_pulso_nocturno',
  samsung_light: 'selfcare_lino_carmesi',
  material_you: 'selfcare_pulso_nocturno',
  salvia_lino: 'selfcare_salvia_lino',
  arcilla_nocturna: 'hub_arcilla_nocturna',
  negro_oled: 'personal_oled_hielo',
  nxtpaper_color_paper: 'vault_papel_color',
  nxtpaper_eink_light: 'personal_eink_alto_claro',
  nxtpaper_eink_dark: 'personal_eink_alto_oscuro',
  nxtpaper_sepia: 'books_papel_sepia',
  zafiro_profundo: 'vault_zafiro_profundo',
  amatista_zen: 'selfcare_amatista_zen',
  atardecer_dorado: 'personal_synthwave_atardecer',
  cyberpunk_neon: 'personal_cyberpunk_neon',
  bosque_boreal: 'selfcare_bosque_boreal',
  rubi_carmesi: 'personal_oled_rubi',
  cerezo_sakura: 'memory_sakura_nocturno',
  bronce_antiguo: 'capital_bronce_antiguo',
  hielo_artico: 'sound_glacial_azul',
  lavanda_calma: 'selfcare_lavanda_calma',
  menta_cristalina: 'selfcare_menta_cristalina',
  duna_sahara: 'hub_piedra_arena',
  nebulosa_cosmica: 'sound_crepusculo_violeta',
  titanio_minimal: 'hub_titanio_industrial',
  coral_abisal: 'selfcare_coral_abisal'
};

export function migrarTema(id: string): string {
  if (/^(?:selfcare|hub|books|sound|capital|vault|memory|personal)_/.test(id)) return id;
  return ANTERIORES[id] ?? TEMA_DE_FABRICA;
}
