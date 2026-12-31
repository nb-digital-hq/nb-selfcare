/**
 * Los temporizadores del modo cocina. Viven aquí y no en la vista: quien cocina abre otra
 * receta o pasa a otra sección mientras algo está en el fuego, y antes eso los borraba
 * sin decir nada. Cuentan contra la hora del reloj, porque una ventana tapada recibe los
 * avisos con retraso y restar un segundo por aviso los hacía llegar tarde.
 */
import { notificar } from './notificaciones.svelte';

export interface Temporizador {
  /** Segundos que faltan. */
  restante: number;
  corriendo: boolean;
}

interface Interno extends Temporizador {
  /** Instante en que termina, en milisegundos; solo cuenta mientras corre. */
  fin: number;
  aviso: () => string;
}

let activos = $state<Record<string, Interno>>({});
let reloj: ReturnType<typeof setInterval> | null = null;

function detenerReloj(): void {
  if (reloj !== null) clearInterval(reloj);
  reloj = null;
}

function revisar(): void {
  const ahora = Date.now();
  let alguno = false;
  for (const t of Object.values(activos)) {
    if (!t.corriendo) continue;
    t.restante = Math.max(0, Math.ceil((t.fin - ahora) / 1000));
    if (t.restante > 0) {
      alguno = true;
      continue;
    }
    t.corriendo = false;
    notificar.informacion(t.aviso());
  }
  if (!alguno) detenerReloj();
}

export const temporizadores = {
  /** El de un paso, o `undefined` si nunca se puso en marcha. */
  de(clave: string): Temporizador | undefined {
    return activos[clave];
  },
  /** Pone en marcha, pausa o reanuda. Uno terminado vuelve a empezar. */
  alternar(clave: string, segundos: number, aviso: () => string): void {
    const actual = activos[clave];
    if (actual?.corriendo) {
      actual.restante = Math.max(0, Math.ceil((actual.fin - Date.now()) / 1000));
      actual.corriendo = false;
      return;
    }
    const restante = actual && actual.restante > 0 ? actual.restante : segundos;
    activos[clave] = {
      restante,
      corriendo: true,
      fin: Date.now() + restante * 1000,
      aviso
    };
    reloj ??= setInterval(revisar, 1000);
  },
  /** Los borra todos. Solo para las pruebas. */
  vaciar(): void {
    activos = {};
    detenerReloj();
  }
};
