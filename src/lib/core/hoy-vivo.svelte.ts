import { untrack } from 'svelte';
import { diaLocal } from './dia';
import { resumen } from './resumen.svelte';

/**
 * El día de hoy, vivo: la carcasa relee el resumen al volver a la ventana en otra hora
 * u otro día, y con él cambia esto. `diaLocal()` a secas no avisa cuando pasa la
 * medianoche, y la aplicación suele quedarse abierta de un día para otro.
 */
export function hoyVivo(): string {
  const leido = resumen.datos?.dia;
  const local = diaLocal();
  return leido && leido > local ? leido : local;
}

/**
 * Mantiene «hoy» en una vista con selector de fecha: quien estaba viendo el día de hoy
 * pasa al nuevo; quien miraba otro día se queda en él.
 */
export function seguirHoy(leer: () => string, escribir: (dia: string) => void): void {
  let visto = untrack(hoyVivo);
  $effect(() => {
    void resumen.datos;
    const hoy = hoyVivo();
    untrack(() => {
      if (hoy === visto) return;
      if (leer() === visto) escribir(hoy);
      visto = hoy;
    });
  });
}
