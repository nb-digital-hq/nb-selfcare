/** Lo elegido en la Sala de calma. Vive en este equipo; dañado o ausente, valores de fábrica. */
import { type ClavePaisaje, PAISAJES } from './paisajes.ts';
import { type ClavePatron, MINUTOS, PATRONES } from './respiracion.ts';
import { type ClaveSonido, SONIDOS } from './sonido.ts';

const CLAVE = 'sc:calma';

export interface GustosDeCalma {
  patron: ClavePatron;
  minutos: number;
  paisaje: ClavePaisaje;
  sonido: ClaveSonido;
  volumen: number;
}

export function leerGustos(crudo: string | null): GustosDeCalma {
  let v: Record<string, unknown> = {};
  try {
    const o: unknown = JSON.parse(crudo ?? '{}');
    if (o && typeof o === 'object') v = o as Record<string, unknown>;
  } catch {
    /* Lo de fábrica. */
  }
  const de = <T>(lista: readonly T[], x: unknown, defecto: T): T =>
    lista.includes(x as T) ? (x as T) : defecto;
  const vol = v.volumen;
  return {
    patron: de(
      PATRONES.map((p) => p.clave),
      v.patron,
      'coherence'
    ),
    minutos: de<number>(MINUTOS, v.minutos, 3),
    paisaje: de(PAISAJES, v.paisaje, 'mar'),
    sonido: de(SONIDOS, v.sonido, 'olas'),
    volumen: typeof vol === 'number' && vol >= 0 && vol <= 1 ? vol : 0.6
  };
}

class Calma {
  gustos = $state<GustosDeCalma>(leerGustos(null));
  constructor() {
    try {
      this.gustos = leerGustos(localStorage.getItem(CLAVE));
    } catch {
      /* Sin almacenamiento, lo de fábrica. */
    }
  }
  poner(cambio: Partial<GustosDeCalma>): void {
    this.gustos = { ...this.gustos, ...cambio };
    try {
      localStorage.setItem(CLAVE, JSON.stringify(this.gustos));
    } catch {
      /* La sesión no depende de recordarlo. */
    }
  }
}
export const calma = new Calma();
