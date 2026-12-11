/**
 * La pantalla completa de la ventana (F11 y Escape para salir).
 *
 * Una sola fuente: la ventana. También se entra y se sale desde el gestor de
 * ventanas, así que el estado se vuelve a leer cuando cambia el tamaño en lugar
 * de suponerlo por lo que pulsó la persona.
 */
import { estaEnPantallaCompleta, fijarPantallaCompleta } from '#lib/core/ipc/index.ts';

class Pantalla {
  completa = $state(false);

  async alternar(): Promise<void> {
    await fijarPantallaCompleta(!this.completa).catch(() => undefined);
    await this.sincronizar();
  }

  async salir(): Promise<void> {
    if (!this.completa) return;
    await fijarPantallaCompleta(false).catch(() => undefined);
    await this.sincronizar();
  }

  async sincronizar(): Promise<void> {
    this.completa = await estaEnPantallaCompleta().catch(() => false);
  }
}

export const pantalla = new Pantalla();
