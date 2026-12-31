/**
 * El catálogo de iconos de NB SelfCare.
 *
 * El mismo lenguaje visual que NB Books, para que las dos aplicaciones se lean
 * como una familia (ADR-008): rejilla de 24 con área segura de 2 a 22, trazo de
 * 1,5 con extremos y uniones redondeados, sin relleno y sin color propio. Los que
 * ya existen en NB Books se copian tal cual; los propios de SelfCare siguen sus
 * mismas medidas (círculos de r = 8,5 centrados, contenedores de 3,5 a 20,5).
 *
 * **Nunca hay emojis ni letras haciendo de icono.** La lista es cerrada: un icono
 * que falta obliga a decidir qué significa antes de dibujarlo.
 */

/** Nombre de un icono del catálogo. */
export type NombreDeIcono = keyof typeof ICONOS;

/** El contenido de cada `<svg>`, sin la etiqueta: la pone `Icon.svelte`. */
export const ICONOS = {
  abajo: '<path d="m5.5 8.75 6.5 6.5 6.5-6.5"/>',
  advertencia: '<path d="M12 3.5 20.75 20.5H3.25z"/><path d="M12 10v4.25M12 17.5h.01"/>',
  ajustes:
    '<circle cx="12" cy="12" r="3.25"/><path d="M12 2.5v2.25M12 19.25v2.25M21.5 12h-2.25M4.75 12H2.5M18.72 5.28l-1.6 1.6M6.88 17.12l-1.6 1.6M18.72 18.72l-1.6-1.6M6.88 6.88l-1.6-1.6"/>',
  apariencia: '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5v17"/>',
  borrar:
    '<path d="M3.5 6.5h17M9.5 6.5V4.5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v2"/><path d="m6 6.5 1.1 13.1a1.5 1.5 0 0 0 1.5 1.4h6.8a1.5 1.5 0 0 0 1.5-1.4L18 6.5"/><path d="M10.25 10.5v6.25M13.75 10.5v6.25"/>',
  buscar: '<circle cx="10.75" cy="10.75" r="6.75"/><path d="m15.55 15.55 4.95 4.95"/>',
  carpeta:
    '<path d="M3.5 6.5A1.5 1.5 0 0 1 5 5h4.25l2 2.5H19A1.5 1.5 0 0 1 20.5 9v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 18z"/>',
  cerrar: '<path d="m6.5 6.5 11 11M17.5 6.5l-11 11"/>',
  comprobado: '<path d="m3.5 12.5 5.5 5.5L20.5 6.5"/>',
  contraerBarra:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M9 3.5v17m7-12-3.5 3.5 3.5 3.5"/>',
  cuenta:
    '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="9.75" r="3"/><path d="M6.4 19.25a6.5 6.5 0 0 1 11.2 0"/>',
  derecha: '<path d="m8.75 5.5 6.5 6.5-6.5 6.5"/>',
  descargar:
    '<path d="M12 3.5v12"/><path d="m6.75 10.25 5.25 5.25 5.25-5.25"/><path d="M4.5 20.5h15"/>',
  editar:
    '<path d="M4.5 19.5h3.25l9.75-9.75-3.25-3.25L4.5 16.25z"/><path d="m14.25 6.5 3.25 3.25"/><path d="m16.75 4 3.25 3.25-2.5 2.5"/>',
  error: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v5.25M12 16h.01"/>',
  expandirBarra:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M9 3.5v17m4-12 3.5 3.5-3.5 3.5"/>',
  exportar:
    '<path d="M12 14V3.5M8 7.25l4-3.75 4 3.75"/><path d="M3.5 16.5v2.5a1.5 1.5 0 0 0 1.5 1.5h14a1.5 1.5 0 0 0 1.5-1.5v-2.5"/>',
  favorito:
    '<path d="M12 19.5S3.5 14.6 3.5 8.9A4.4 4.4 0 0 1 12 7.1a4.4 4.4 0 0 1 8.5 1.8c0 5.7-8.5 10.6-8.5 10.6Z"/>',
  idioma:
    '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17"/><path d="M12 3.5c2.4 2.6 3.7 5.4 3.7 8.5s-1.3 5.9-3.7 8.5c-2.4-2.6-3.7-5.4-3.7-8.5s1.3-5.9 3.7-8.5Z"/>',
  importar:
    '<path d="M12 3.5v10.5M8 10.25l4 4 4-4"/><path d="M3.5 16.5v2.5a1.5 1.5 0 0 0 1.5 1.5h14a1.5 1.5 0 0 0 1.5-1.5v-2.5"/>',
  informacion: '<circle cx="12" cy="12" r="8.5"/><path d="M12 11.25v5.25M12 8h.01"/>',
  inicio:
    '<path d="M3.5 11.2 12 4l8.5 7.2"/><path d="M5.75 9.9V19a1.5 1.5 0 0 0 1.5 1.5h9.5a1.5 1.5 0 0 0 1.5-1.5V9.9"/><path d="M9.75 20.5v-5.75h4.5v5.75"/>',
  izquierda: '<path d="m15.25 5.5-6.5 6.5 6.5 6.5"/>',
  lista:
    '<path d="M8.5 6.5h12M8.5 12h12M8.5 17.5h12"/><path d="M3.5 6.5h1.25M3.5 12h1.25M3.5 17.5h1.25"/>',
  marcador: '<path d="M6.5 3.5h11v17l-5.5-4.5-5.5 4.5z"/>',
  mas: '<path d="M12 3.5v17M3.5 12h17"/>',
  masHorizontal:
    '<circle cx="12" cy="12" r="1.5"/><circle cx="5" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/>',
  menu: '<path d="M3.5 7h17M3.5 12h17M3.5 17h17"/>',
  metas:
    '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="4.5"/><path d="M12 11.75h.01"/>',
  nota: '<path d="M4.5 4.5h15v9.75l-5.25 5.25H4.5z"/><path d="M19.5 14.25h-5.25v5.25"/><path d="M8.5 9.5h7"/>',
  pantallaCompleta: '<path d="M3.5 8.5v-5h5M20.5 8.5v-5h-5M3.5 15.5v5h5M20.5 15.5v5h-5"/>',
  pausa: '<path d="M9 4.5v15M15 4.5v15"/>',
  plan: '<rect x="3.5" y="5" width="17" height="15.5" rx="2"/><path d="M8 3.5v3M16 3.5v3M3.5 10.25h17"/>',
  privacidad:
    '<path d="M12 3.5 5 6.25v6.15c0 4.2 2.9 7.35 7 8.6 4.1-1.25 7-4.4 7-8.6V6.25z"/><path d="m9.25 12.25 2 2 3.5-3.75"/>',
  qr: '<path d="M3.5 3.5h6v6h-6zm11 0h6v6h-6zm-11 11h6v6h-6zm10-1h3v3h-3zm6 0h1v3m-7 3v1h3m3-1h1v1h-1z"/><path d="M6.5 6.5h.01m11 0h.01m-11 11h.01"/>',
  red: '<path d="M12 18.75h.01"/><path d="M8.5 15.5a5 5 0 0 1 7 0"/><path d="M5.25 11.75a10 10 0 0 1 13.5 0"/>',
  reintentar: '<path d="M20.5 12a8.5 8.5 0 1 1-2.9-6.4"/><path d="M20.5 3.5v5.25h-5.25"/>',
  reloj: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>',
  salirPantallaCompleta: '<path d="M8.5 3.5v5h-5M15.5 3.5v5h5M8.5 20.5v-5h-5M15.5 20.5v-5h5"/>',
  serie:
    '<rect x="3.5" y="5.5" width="9" height="13" rx="1.5"/><path d="M15.25 7.5v9M18.75 9.25v5.5"/>',
  tablero:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M7.75 7.5v8M12 7.5v4.5M16.25 7.5v10"/>',
  teclado:
    '<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="M7 9h.01M12 9h.01M17 9h.01M7 12h.01M12 12h.01M17 12h.01M8 15h8"/>',
  telefono: '<rect x="6.5" y="2.5" width="11" height="19" rx="2"/><path d="M11 18.5h2"/>',
  tipografia:
    '<path d="M3.5 19 8.75 5.5 14 19M5.6 14.75h6.3"/><path d="M16.5 10.5h4M18.5 10.5V19"/>',
  comida: '<path d="M5 3v7a3 3 0 0 0 6 0V3M8 3v18M19 21V3c-4 2-4 9 0 10"/>',
  cuerpo: '<path d="M7 4h10l3 16H4z"/><path d="M9 8a3 3 0 0 1 6 0M12 8l1-2"/>',
  cuidado:
    '<path d="M12 20S3 15 3 8a5 5 0 0 1 9-3 5 5 0 0 1 9 3c0 7-9 12-9 12Z"/><path d="M7 11h3l1-3 2 6 1-3h3"/>',
  cocina:
    '<path d="M4.5 10.5h15v6a4 4 0 0 1-4 4h-7a4 4 0 0 1-4-4z"/><path d="M2.5 10.5h2m15 0h2M9 7.5c0-1.5 1-1.5 1-3m4 3c0-1.5 1-1.5 1-3"/>',
  nevera:
    '<rect x="5.5" y="3" width="13" height="18" rx="2"/><path d="M5.5 10h13M8.5 6v1.5M8.5 13v3"/>',
  compra:
    '<path d="M3.5 4.5h2.25l2.25 11h10.5l2-8H6.9"/><circle cx="9.5" cy="19" r="1.25"/><circle cx="17" cy="19" r="1.25"/>',
  movimiento:
    '<circle cx="14.25" cy="4.5" r="1.75"/><path d="M8 9.25 11.75 7.5l2.5 3.25 3.25 1M11.75 7.5 10.5 13.5l3.25 2.75.5 4.5M10.5 13.5 8.75 17l-3.75 1"/>',
  calma:
    '<path d="M3 9.5c1.5-1.5 3-1.5 4.5 0s3 1.5 4.5 0 3-1.5 4.5 0 3 1.5 4.5 0M3 14.5c1.5-1.5 3-1.5 4.5 0s3 1.5 4.5 0 3-1.5 4.5 0 3 1.5 4.5 0"/>',
  libre:
    '<path d="M12 20.5V9.75M12 13.5c-4.25 0-6.5-2.25-6.5-6.5 4.25 0 6.5 2.25 6.5 6.5zM12 10.5c0-4 2.25-6.5 6.5-6.5 0 4.25-2.25 6.5-6.5 6.5z"/>',
  pesa: '<path d="M3.5 9.5v5M6.5 7.5v9M17.5 7.5v9M20.5 9.5v5M6.5 12h11"/>',
  bombilla:
    '<path d="M9 17.5h6M10 20.5h4"/><path d="M12 3.5a5.5 5.5 0 0 0-3.25 9.9c.5.38.75.97.75 1.6v.5h5v-.5c0-.63.25-1.22.75-1.6A5.5 5.5 0 0 0 12 3.5Z"/>',
  carpetaMedica:
    '<path d="M3.5 7a1.5 1.5 0 0 1 1.5-1.5h4l2 2.25h8a1.5 1.5 0 0 1 1.5 1.5V18a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 18z"/><path d="M12 10.75v5.5M9.25 13.5h5.5"/>',
  aprender:
    '<path d="M12 6.5c-1.75-1.5-4.5-2-8.5-2v13c4 0 6.75.5 8.5 2 1.75-1.5 4.5-2 8.5-2v-13c-4 0-6.75.5-8.5 2Z"/><path d="M12 6.5v13"/>',
  foto: '<rect x="3.5" y="5" width="17" height="14" rx="2"/><circle cx="9" cy="10" r="1.75"/><path d="m3.5 17 5-4.5 3.5 3 3-2.5 5.5 4.5"/>',
  temporizador: '<circle cx="12" cy="13.5" r="7"/><path d="M12 13.5V10M9.5 3.5h5M18.5 7l1.5-1.5"/>',
  pdf: '<path d="M6.5 3.5h7.5l4.5 4.5v12.5h-12z"/><path d="M14 3.5V8h4.5M9 13h6M9 16.5h6"/>'
} as const;
