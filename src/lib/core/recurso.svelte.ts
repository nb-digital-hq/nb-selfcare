import { untrack } from 'svelte';
import { mensajeError } from '#lib/i18n/errores.ts';
import { textos } from '#lib/i18n/index.ts';
import { aScError } from './ipc/index';
import { notificar } from './notificaciones.svelte';

/** Solo la petición más reciente puede actualizar una vista aún montada. */
export class Recurso<T> {
  datos = $state.raw<T | null>(null);
  cargando = $state(false);
  actualizadoEn = $state(0);
  fallo = $state<string | null>(null);
  #pedido = 0;
  #clave: string | number | undefined;
  #pendiente: Promise<void> | undefined;

  cargar(lectura: () => Promise<T>, clave?: string | number): Promise<void> {
    if (
      clave !== undefined &&
      clave === this.#clave &&
      this.#pendiente &&
      untrack(() => this.cargando)
    ) {
      return this.#pendiente;
    }
    if (clave !== this.#clave) {
      this.datos = null;
      this.actualizadoEn = 0;
    }
    this.#clave = clave;
    this.#pendiente = this.#leer(lectura);
    return this.#pendiente;
  }

  async #leer(lectura: () => Promise<T>): Promise<void> {
    const pedido = ++this.#pedido;
    this.cargando = true;
    this.fallo = null;
    try {
      const datos = await lectura();
      if (pedido === this.#pedido) {
        this.datos = datos;
        this.actualizadoEn = Date.now();
      }
    } catch (causa) {
      if (pedido === this.#pedido) this.fallo = aScError(causa).code;
    } finally {
      if (pedido === this.#pedido) this.cargando = false;
    }
  }
  reiniciar(): void {
    this.cancelar();
    this.#clave = undefined;
    this.datos = null;
    this.actualizadoEn = 0;
    this.fallo = null;
  }

  cancelar(): void {
    this.#pedido += 1;
    this.#pendiente = undefined;
    this.cargando = false;
  }
}

/** Impide dobles envíos y conserva el formulario cuando falla la escritura. */
export class Acciones {
  ocupado = $state(false);
  async hacer(trabajo: () => Promise<unknown>, anunciar = true): Promise<void> {
    if (this.ocupado) return;
    this.ocupado = true;
    try {
      await trabajo();
      if (anunciar) notificar.exito(textos.comun.guardado);
    } catch (causa) {
      notificar.error(mensajeError(aScError(causa).code));
    } finally {
      this.ocupado = false;
    }
  }
}
