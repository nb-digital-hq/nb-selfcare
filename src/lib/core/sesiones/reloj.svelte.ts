/**
 * El reloj de una sesión: cuenta contra la hora del sistema, se pausa y salta. Una
 * ventana tapada recibe los fotogramas con retraso; sumar uno a uno la haría ir lenta.
 */
export class RelojDeSesion {
  /** Segundos transcurridos, con decimales. */
  transcurrido = $state(0);
  corriendo = $state(false);
  #hechos = 0;
  #base = 0;
  #desde = 0;
  #cuadro = 0;
  readonly #fin: () => number;
  readonly #alTerminar: () => void;

  /** Segundos de verdad en marcha: saltar un paso no los suma. */
  get hechos(): number {
    return this.#hechos + (this.corriendo ? (performance.now() - this.#desde) / 1000 : 0);
  }

  constructor(fin: () => number, alTerminar: () => void) {
    this.#fin = fin;
    this.#alTerminar = alTerminar;
  }

  #ahora = (): number => this.#base + (performance.now() - this.#desde) / 1000;

  #latir = (): void => {
    if (!this.corriendo) return;
    const fin = this.#fin();
    this.transcurrido = Math.min(fin, this.#ahora());
    if (this.transcurrido >= fin) {
      this.pausar();
      this.#alTerminar();
      return;
    }
    this.#cuadro = requestAnimationFrame(this.#latir);
  };

  seguir(): void {
    if (this.corriendo) return;
    this.#base = this.transcurrido;
    this.#desde = performance.now();
    this.corriendo = true;
    this.#cuadro = requestAnimationFrame(this.#latir);
  }

  pausar(): void {
    this.#hechos = this.hechos;
    this.corriendo = false;
    cancelAnimationFrame(this.#cuadro);
  }

  alternar(): void {
    if (this.corriendo) this.pausar();
    else this.seguir();
  }

  ir(segundos: number): void {
    this.#hechos = this.hechos;
    this.transcurrido = Math.max(0, Math.min(this.#fin(), segundos));
    this.#base = this.transcurrido;
    this.#desde = performance.now();
  }

  empezar(): void {
    this.pausar();
    this.transcurrido = 0;
    this.#hechos = 0;
    this.seguir();
  }
}

/** Menos movimiento, pedido en Ajustes o en el sistema. */
export const menosMovimiento = (): boolean =>
  typeof document !== 'undefined' &&
  (document.documentElement.dataset.movimiento === 'reducido' ||
    matchMedia('(prefers-reduced-motion: reduce)').matches);
