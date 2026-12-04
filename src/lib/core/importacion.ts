import type { VistaPrevia } from './ipc/escritorio';
import { importarDescartar, importarElegir } from './ipc/escritorio';

let operacion = Promise.resolve<unknown>(undefined);

/** El runtime mantiene un solo lote, incluso si la ruta se vuelve a abrir. */
export function enOrdenDeImportacion<T>(trabajo: () => Promise<T>): Promise<T> {
  const siguiente = operacion.then(trabajo);
  operacion = siguiente.catch(() => {});
  return siguiente;
}

export function elegirParaVista(
  titulo: string,
  cerrada: () => boolean
): Promise<VistaPrevia | null> {
  return enOrdenDeImportacion(async () => {
    if (cerrada()) return null;
    const previa = await importarElegir(titulo);
    if (!cerrada()) return previa;
    if (previa) await importarDescartar();
    return null;
  });
}
