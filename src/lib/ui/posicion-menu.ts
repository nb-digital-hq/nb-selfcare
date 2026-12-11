export function colocarMenu(
  ancla: Pick<DOMRect, 'top' | 'bottom' | 'left'>,
  menu: Pick<
    HTMLElement,
    'scrollHeight' | 'offsetHeight' | 'clientHeight' | 'offsetWidth' | 'style'
  >,
  capa: Pick<HTMLElement, 'style'>,
  ventana: Pick<Window, 'innerHeight' | 'innerWidth'>,
  altoMaximo: number
): void {
  const margen = 8;
  const separacion = 4;
  const abajo = ventana.innerHeight - ancla.bottom - margen - separacion;
  const arriba = ancla.top - margen - separacion;
  const alto = Math.min(menu.scrollHeight + menu.offsetHeight - menu.clientHeight, altoMaximo);
  const voltear = alto > abajo && arriba > abajo;
  menu.style.maxHeight = `${Math.max(0, Math.min(altoMaximo, voltear ? arriba : abajo))}px`;
  const limite = ventana.innerWidth - margen - menu.offsetWidth;
  capa.style.left = `${Math.max(margen, Math.min(ancla.left, limite))}px`;
  capa.style.top = `${Math.max(
    margen,
    voltear ? ancla.top - separacion - menu.offsetHeight : ancla.bottom + separacion
  )}px`;
}
