export type AlcanceBusqueda = 'alimentos' | 'recetas' | 'ejercicios';

/** Búsqueda contextual en memoria: no introduce contenido personal en URL ni almacenamiento web. */
export const busquedaGlobal = $state({
  consulta: '',
  revision: 0,
  alcance: 'alimentos' as AlcanceBusqueda,
  recetas: '',
  ejercicios: ''
});

export function buscarAlimentos(consulta: string): boolean {
  const limpia = consulta.trim().slice(0, 120);
  if (!limpia) return false;
  busquedaGlobal.alcance = 'alimentos';
  busquedaGlobal.consulta = limpia;
  busquedaGlobal.revision += 1;
  return true;
}

/** Escritura en vivo desde la barra superior: el catálogo abierto la sigue sin enviar. */
export function escribirAlimentos(valor: string) {
  busquedaGlobal.alcance = 'alimentos';
  busquedaGlobal.consulta = valor.slice(0, 120);
}

export function fijarBusquedaContextual(
  alcance: Exclude<AlcanceBusqueda, 'alimentos'>,
  valor: string
) {
  const limpia = valor.slice(0, 120);
  busquedaGlobal.alcance = alcance;
  if (alcance === 'recetas') busquedaGlobal.recetas = limpia;
  else busquedaGlobal.ejercicios = limpia;
}
