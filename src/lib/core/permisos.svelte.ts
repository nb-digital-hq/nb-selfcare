/**
 * El permiso de red del sistema, para Ajustes → Permisos y el aviso de
 * Dispositivos (`cortafuegos.rs`).
 *
 * El enlace con el teléfono escucha en la red local. Si el cortafuegos lo
 * bloquea no falla: el teléfono simplemente no llega, y la vinculación parece
 * rota. Por eso se comprueba al encender el enlace y, si está bloqueado, se pide
 * al sistema en ese momento. Si se dice que no, el aviso se queda con su botón y
 * se vuelve a pedir la próxima vez que se encienda.
 */

import { type EstadoRed, type PermisosRed, redPermisos, redPermitir } from '#lib/core/ipc/index.ts';

class Permisos {
  red = $state<PermisosRed | null>(null);
  pidiendo = $state(false);

  /** Lo que se sabe del teléfono: `null` mientras no se ha comprobado. */
  get telefono(): EstadoRed | null {
    return this.red ? this.red.telefono : null;
  }

  /** Si hay que avisar: está bloqueado. */
  get bloqueado(): boolean {
    return this.telefono === 'bloqueado';
  }

  async comprobar(): Promise<PermisosRed | null> {
    this.red = await redPermisos().catch(() => this.red);
    return this.red;
  }

  /** Pide al sistema que lo deje pasar. Devuelve si quedó abierto. */
  async pedir(): Promise<boolean> {
    if (this.pidiendo) return false;
    this.pidiendo = true;
    try {
      this.red = await redPermitir().catch(() => this.red);
    } finally {
      this.pidiendo = false;
    }
    return !this.bloqueado;
  }

  /** Al encender el enlace: se comprueba y, si está bloqueado, se pide una vez. */
  async alEncender(): Promise<void> {
    const red = await this.comprobar();
    if (red?.telefono === 'bloqueado' && red.sePuedePedir) await this.pedir();
  }
}

export const permisos = new Permisos();
