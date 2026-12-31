/** Las pausas activas, iguales a las del teléfono (`active_break_catalog.dart`). */
import type { PosturaDeFrente } from './figura.ts';
import type { Paso } from './secuencia.ts';

const REPOSO: PosturaDeFrente = {};
const SENTADA: PosturaDeFrente = { sentada: true };

/**
 * Cada movimiento va de una postura a otra. `ida` es la del teléfono; `vuelta`, el otro
 * extremo del vaivén, que es lo que aquí lo convierte en movimiento.
 */
const MOVIMIENTOS = {
  neckTiltRight: { ida: { cabeza: 28 }, vuelta: REPOSO, quieto: true },
  neckTiltLeft: { ida: { cabeza: -28 }, vuelta: REPOSO, quieto: true },
  lookRight: { ida: { giro: 1 }, vuelta: REPOSO, quieto: true },
  lookLeft: { ida: { giro: -1 }, vuelta: REPOSO, quieto: true },
  shoulderShrug: { ida: { hombros: 1, brazos: [6, 6] }, vuelta: REPOSO },
  shoulderRolls: {
    ida: { brazos: [30, 30], antebrazos: [120, 120], hombros: 0.8 },
    vuelta: { brazos: [18, 18], antebrazos: [120, 120] }
  },
  armsOverhead: {
    ida: { brazos: [170, 170], antebrazos: [10, 10] },
    vuelta: { brazos: [150, 150], antebrazos: [14, 14] }
  },
  sideBendRight: {
    ida: { tronco: 18, brazos: [165, 20] },
    vuelta: { brazos: [165, 14] },
    quieto: true
  },
  sideBendLeft: {
    ida: { tronco: -18, brazos: [20, 165] },
    vuelta: { brazos: [14, 165] },
    quieto: true
  },
  chestOpener: { ida: { brazos: [60, 60] }, vuelta: { brazos: [38, 38] } },
  twistRight: {
    ida: { sentada: true, giro: 1, brazos: [40, 25], antebrazos: [90, 0] },
    vuelta: SENTADA,
    quieto: true
  },
  twistLeft: {
    ida: { sentada: true, giro: -1, brazos: [25, 40], antebrazos: [0, 90] },
    vuelta: SENTADA,
    quieto: true
  },
  wristExtensionRight: {
    ida: { brazos: [50, 90], antebrazos: [40, 0] },
    vuelta: REPOSO,
    quieto: true
  },
  wristExtensionLeft: {
    ida: { brazos: [90, 50], antebrazos: [0, 40] },
    vuelta: REPOSO,
    quieto: true
  },
  wristFlexionRight: {
    ida: { brazos: [50, 90], antebrazos: [40, -10] },
    vuelta: REPOSO,
    quieto: true
  },
  wristFlexionLeft: {
    ida: { brazos: [90, 50], antebrazos: [-10, 40] },
    vuelta: REPOSO,
    quieto: true
  },
  fistOpen: {
    ida: { brazos: [40, 40], antebrazos: [50, 50] },
    vuelta: { brazos: [36, 36], antebrazos: [70, 70] }
  },
  shakeHands: {
    ida: { brazos: [25, 25], antebrazos: [14, 14] },
    vuelta: { brazos: [25, 25], antebrazos: [-14, -14] },
    rapido: true
  },
  marchInPlace: {
    ida: { piernas: [45, 6], espinillas: [80, 0], brazos: [10, 30] },
    vuelta: { piernas: [6, 45], espinillas: [0, 80], brazos: [30, 10] }
  },
  quadStretchRight: {
    ida: { piernas: [6, -10], espinillas: [0, -150], brazos: [60, 20] },
    vuelta: REPOSO,
    quieto: true
  },
  quadStretchLeft: {
    ida: { piernas: [-10, 6], espinillas: [-150, 0], brazos: [20, 60] },
    vuelta: REPOSO,
    quieto: true
  },
  calfRaises: {
    ida: { piernas: [2, 2], brazos: [20, 20] },
    vuelta: { piernas: [2, 2], brazos: [12, 12] },
    sube: 4
  },
  hipCircles: {
    ida: { tronco: 8, brazos: [35, 35], antebrazos: [110, 110] },
    vuelta: { tronco: -8, brazos: [35, 35], antebrazos: [110, 110] }
  },
  lookFar: { ida: SENTADA, vuelta: SENTADA, quieto: true },
  slowBlinks: { ida: { sentada: true, ojosCerrados: true }, vuelta: SENTADA },
  palming: {
    ida: { sentada: true, ojosCerrados: true, brazos: [30, 30], antebrazos: [150, 150] },
    vuelta: SENTADA,
    quieto: true
  },
  eyeFigureEight: {
    ida: { sentada: true, giro: 0.5 },
    vuelta: { sentada: true, giro: -0.5 }
  }
} as const satisfies Record<string, Movimiento>;

export interface Movimiento {
  readonly ida: PosturaDeFrente;
  readonly vuelta: PosturaDeFrente;
  /** Se llega y se mantiene, sin rebotes: los estiramientos. */
  readonly quieto?: boolean;
  readonly rapido?: boolean;
  /** Cuánto se levanta el cuerpo del suelo. */
  readonly sube?: number;
}

export type ClaveMovimiento = keyof typeof MOVIMIENTOS;
export const movimientoDe = (clave: ClaveMovimiento): Movimiento => MOVIMIENTOS[clave];

const paso = (indicacion: ClaveMovimiento, segundos: number): Paso<ClaveMovimiento> => ({
  indicacion,
  segundos
});

export const PAUSAS = {
  neck_shoulders: [
    paso('neckTiltRight', 20),
    paso('neckTiltLeft', 20),
    paso('lookRight', 15),
    paso('lookLeft', 15),
    paso('shoulderShrug', 20),
    paso('shoulderRolls', 20),
    paso('armsOverhead', 20)
  ],
  back: [
    paso('armsOverhead', 20),
    paso('sideBendRight', 20),
    paso('sideBendLeft', 20),
    paso('chestOpener', 25),
    paso('twistRight', 20),
    paso('twistLeft', 20)
  ],
  wrists: [
    paso('wristExtensionRight', 20),
    paso('wristExtensionLeft', 20),
    paso('wristFlexionRight', 20),
    paso('wristFlexionLeft', 20),
    paso('fistOpen', 20),
    paso('shakeHands', 15)
  ],
  hips_legs: [
    paso('marchInPlace', 30),
    paso('quadStretchRight', 20),
    paso('quadStretchLeft', 20),
    paso('calfRaises', 30),
    paso('hipCircles', 20)
  ],
  eyes: [
    paso('lookFar', 20),
    paso('slowBlinks', 10),
    paso('palming', 30),
    paso('eyeFigureEight', 20)
  ]
} as const satisfies Record<string, readonly Paso<ClaveMovimiento>[]>;

export type ClavePausa = keyof typeof PAUSAS;
export const CLAVES_PAUSA = Object.keys(PAUSAS) as ClavePausa[];

const suave = (x: number) => x * x * (3 - 2 * x);

/**
 * Cuánto lleva del vaivén, de 0 (vuelta) a 1 (ida). Un estiramiento llega en un segundo y
 * medio y se queda; lo demás va y viene.
 */
export function vaiven(m: Pick<Movimiento, 'quieto' | 'rapido'>, segundos: number): number {
  if (m.quieto) return suave(Math.min(1, segundos / 1.5));
  const ciclo = m.rapido ? 0.5 : 3;
  return (1 - Math.cos((segundos / ciclo) * 2 * Math.PI)) / 2;
}
