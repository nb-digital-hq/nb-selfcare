/**
 * Cajones de la barra superior que se pueden abrir desde cualquier vista (por
 * ejemplo «Conectar el teléfono» desde Hoy abre el mismo cajón «Dispositivos»).
 */
class Cajones {
  dispositivos = $state(false);
}

export const cajones = new Cajones();
