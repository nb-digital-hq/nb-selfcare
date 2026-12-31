/**
 * Los movimientos base que la figura sabe enseñar y qué ejercicios del catálogo son cada
 * uno. El catálogo tiene 876: dibujarlos todos no es realista, así que lo que no encaja
 * con seguridad en un movimiento base **no enseña figura** (se ven sus músculos). Una
 * postura equivocada es peor que ninguna.
 */
import type { Apoyos, Punto, Vista } from './figura.ts';

export type Objeto = 'mancuernas' | 'barraFija' | 'banco' | 'silla';

export interface MovimientoBase extends Vista {
  readonly ida: Apoyos;
  readonly vuelta: Apoyos;
  /** Se mantiene en lugar de repetirse. */
  readonly quieto?: boolean;
  readonly objeto?: Objeto;
}

const dos = (p: Punto): readonly [Punto, Punto] => [p, p];
const DE_PIE: Apoyos = { cadera: [50, 52.2], tronco: 0, manos: dos([51, 53]), pies: dos([50, 92]) };
const DE_PIE_FRENTE: Apoyos = {
  cadera: [50, 52.2],
  tronco: 0,
  manos: [
    [38, 53],
    [62, 53]
  ],
  pies: [
    [45, 92],
    [55, 92]
  ]
};
const TABLA: Apoyos = {
  cadera: [51.3, 75.5],
  tronco: 68.6,
  manos: dos([75.5, 92]),
  pies: dos([14, 90])
};
const ARRIBA: Punto = [0, -1];
const BARRA: readonly [Punto, Punto] = [
  [34, 6],
  [66, 6]
];

export const BASES = {
  sentadilla: {
    vuelta: { ...DE_PIE, manos: dos([75, 32]) },
    ida: { cadera: [38, 74], tronco: 30, manos: dos([76, 52]), pies: dos([52, 92]) }
  },
  zancada: {
    vuelta: DE_PIE,
    ida: {
      cadera: [48, 67],
      tronco: 0,
      manos: dos([49, 66]),
      pies: [
        [70, 92],
        [24, 91]
      ]
    }
  },
  flexion: {
    vuelta: TABLA,
    ida: { cadera: [53.7, 85.2], tronco: 83, manos: dos([75.5, 92]), pies: dos([14, 90]) },
    codo: [-1, -1]
  },
  plancha: {
    vuelta: { cadera: [53.4, 83.3], tronco: 80.4, manos: dos([92, 92]), pies: dos([14, 90]) },
    ida: { cadera: [53.4, 82.6], tronco: 81.6, manos: dos([92, 92]), pies: dos([14, 90]) },
    codo: [-1, 1]
  },
  planchaLateral: {
    vuelta: {
      ...TABLA,
      manos: [
        [75.5, 92],
        [75.5, 40.4]
      ]
    },
    ida: {
      ...TABLA,
      cadera: [51.3, 74.6],
      tronco: 70,
      manos: [
        [75.5, 92],
        [75.5, 40]
      ]
    }
  },
  escalador: {
    vuelta: {
      ...TABLA,
      pies: [
        [14, 90],
        [50, 88]
      ]
    },
    ida: {
      ...TABLA,
      pies: [
        [50, 88],
        [14, 90]
      ]
    },
    rodilla: [1, 0.4]
  },
  puente: {
    vuelta: { cadera: [48, 88], tronco: -90, manos: dos([47.5, 91]), pies: dos([67, 91]) },
    ida: {
      cadera: [45, 75.8],
      tronco: -118,
      cabeza: 28,
      manos: dos([47.5, 91]),
      pies: dos([67, 91])
    },
    rodilla: ARRIBA,
    codo: [0, 1]
  },
  abdominal: {
    vuelta: { cadera: [54, 88], tronco: -90, manos: dos([20, 82]), pies: dos([74, 91]) },
    ida: { cadera: [54, 88], tronco: -56, cabeza: 12, manos: dos([27, 63]), pies: dos([74, 91]) },
    rodilla: ARRIBA,
    codo: [0.4, -1]
  },
  elevacionPiernas: {
    vuelta: { cadera: [50, 88], tronco: -90, manos: dos([49.6, 91]), pies: dos([89.8, 88]) },
    ida: { cadera: [50, 88], tronco: -90, manos: dos([49.6, 91]), pies: dos([53, 48.2]) },
    rodilla: ARRIBA,
    codo: [0, 1]
  },
  dominada: {
    vuelta: {
      cadera: [50, 56],
      tronco: 0,
      manos: BARRA,
      pies: [
        [46, 95.5],
        [54, 95.5]
      ]
    },
    ida: {
      cadera: [50, 38],
      tronco: 0,
      manos: BARRA,
      pies: [
        [46, 77.5],
        [54, 77.5]
      ]
    },
    frente: true,
    codo: [1, 0.6],
    objeto: 'barraFija'
  },
  fondos: {
    vuelta: { cadera: [44, 63], tronco: 0, manos: dos([36, 62]), pies: dos([78, 91]) },
    ida: { cadera: [46, 78], tronco: 4, manos: dos([36, 62]), pies: dos([78, 91]) },
    codo: [-1, -0.6],
    rodilla: ARRIBA,
    objeto: 'silla'
  },
  remo: {
    vuelta: { cadera: [38, 56], tronco: 65, manos: dos([61.6, 70]), pies: dos([46, 92]) },
    ida: { cadera: [38, 56], tronco: 65, manos: dos([54, 53]), pies: dos([46, 92]) },
    codo: [-0.4, -1],
    objeto: 'mancuernas'
  },
  pressHombros: {
    vuelta: {
      ...DE_PIE_FRENTE,
      manos: [
        [33, 21],
        [67, 21]
      ]
    },
    ida: {
      ...DE_PIE_FRENTE,
      manos: [
        [41, 2],
        [59, 2]
      ]
    },
    frente: true,
    codo: [0.5, 1],
    objeto: 'mancuernas'
  },
  curl: {
    vuelta: { ...DE_PIE, manos: dos([54, 52]) },
    ida: { ...DE_PIE, manos: dos([61, 32]) },
    codo: [-0.2, 1],
    objeto: 'mancuernas'
  },
  elevacionLateral: {
    vuelta: DE_PIE_FRENTE,
    ida: {
      ...DE_PIE_FRENTE,
      manos: [
        [15.2, 28],
        [84.8, 28]
      ]
    },
    frente: true,
    codo: [0.2, 1],
    objeto: 'mancuernas'
  },
  pesoMuerto: {
    vuelta: { ...DE_PIE, manos: dos([54, 52]) },
    ida: { cadera: [36, 56], tronco: 80, cabeza: -18, manos: dos([60, 77]), pies: dos([47, 92]) },
    objeto: 'mancuernas'
  },
  gemelos: {
    vuelta: DE_PIE,
    ida: { ...DE_PIE, cadera: [50, 48.5], manos: dos([51, 48]), pies: dos([50, 88]) }
  },
  saltoTijera: {
    vuelta: {
      ...DE_PIE_FRENTE,
      pies: [
        [47, 92],
        [53, 92]
      ]
    },
    ida: {
      cadera: [50, 55],
      tronco: 0,
      manos: [
        [31, 6],
        [69, 6]
      ],
      pies: [
        [34, 92],
        [66, 92]
      ]
    },
    frente: true,
    codo: [1, 0]
  },
  marcha: {
    vuelta: {
      cadera: [48, 53],
      tronco: 3,
      manos: [
        [62, 42],
        [40, 50]
      ],
      pies: [
        [49, 92],
        [58, 70]
      ]
    },
    ida: {
      cadera: [48, 53],
      tronco: 3,
      manos: [
        [40, 50],
        [62, 42]
      ],
      pies: [
        [58, 70],
        [49, 92]
      ]
    },
    codo: [-1, 0.6]
  },
  tocarPuntas: {
    vuelta: DE_PIE,
    ida: { cadera: [41, 54], tronco: 118, manos: dos([57, 88]), pies: dos([48, 92]) },
    quieto: true
  },
  cuadrupedia: {
    vuelta: {
      cadera: [42, 72],
      tronco: 76,
      cabeza: -22,
      manos: dos([68, 91]),
      pies: dos([22, 91])
    },
    ida: { cadera: [42, 71], tronco: 82, cabeza: 48, manos: dos([68, 91]), pies: dos([22, 91]) },
    rodilla: [1, 1]
  },
  posturaNino: {
    vuelta: { cadera: [42, 72], tronco: 76, manos: dos([68, 91]), pies: dos([22, 91]) },
    ida: { cadera: [30, 79], tronco: 98, cabeza: 10, manos: dos([80, 90]), pies: dos([26.5, 91]) },
    rodilla: [1, 0.5],
    codo: [0, 1],
    quieto: true
  },
  superman: {
    vuelta: { cadera: [46, 88], tronco: 90, manos: dos([97.9, 88]), pies: dos([6.2, 88]) },
    ida: { cadera: [46, 88], tronco: 78, manos: dos([95.9, 74]), pies: dos([8, 77]) },
    rodilla: [0, 1]
  },
  pressPecho: {
    vuelta: { cadera: [54, 70], tronco: -90, manos: dos([27, 58]), pies: dos([72, 91]) },
    ida: { cadera: [54, 70], tronco: -90, manos: dos([28, 44.2]), pies: dos([72, 91]) },
    codo: [1, 0.8],
    rodilla: [1, -1],
    objeto: 'banco'
  }
} as const satisfies Record<string, MovimientoBase>;

export type ClaveBase = keyof typeof BASES;
export const baseDe = (clave: ClaveBase): MovimientoBase => BASES[clave];

/** Lista cerrada, por el identificador del catálogo: parecerse no basta. */
const REGLAS: Readonly<Record<string, ClaveBase>> = {
  Bodyweight_Squat: 'sentadilla',
  Dumbbell_Squat: 'sentadilla',
  Freehand_Jump_Squat: 'sentadilla',
  Goblet_Squat: 'sentadilla',
  Bodyweight_Walking_Lunge: 'zancada',
  Dumbbell_Lunges: 'zancada',
  Dumbbell_Rear_Lunge: 'zancada',
  Split_Squats: 'zancada',
  Split_Squat_with_Dumbbells: 'zancada',
  Pushups: 'flexion',
  'Push-Up_Wide': 'flexion',
  'Push-Ups_-_Close_Triceps_Position': 'flexion',
  'Plyo_Push-up': 'flexion',
  Pushups_Close_and_Wide_Hand_Positions: 'flexion',
  Plank: 'plancha',
  Side_Bridge: 'planchaLateral',
  Mountain_Climbers: 'escalador',
  Butt_Lift_Bridge: 'puente',
  Pelvic_Tilt_Into_Bridge: 'puente',
  Barbell_Glute_Bridge: 'puente',
  '3_4_Sit-Up': 'abdominal',
  Crunches: 'abdominal',
  'Sit-Up': 'abdominal',
  Flat_Bench_Lying_Leg_Raise: 'elevacionPiernas',
  'Chin-Up': 'dominada',
  Pullups: 'dominada',
  'V-Bar_Pullup': 'dominada',
  Bench_Dips: 'fondos',
  Bent_Over_Barbell_Row: 'remo',
  'Bent_Over_Two-Dumbbell_Row': 'remo',
  'Bent_Over_Two-Dumbbell_Row_With_Palms_In': 'remo',
  Dumbbell_Shoulder_Press: 'pressHombros',
  Standing_Dumbbell_Press: 'pressHombros',
  Standing_Military_Press: 'pressHombros',
  Barbell_Curl: 'curl',
  Dumbbell_Bicep_Curl: 'curl',
  Hammer_Curls: 'curl',
  Side_Lateral_Raise: 'elevacionLateral',
  Romanian_Deadlift: 'pesoMuerto',
  'Stiff-Legged_Barbell_Deadlift': 'pesoMuerto',
  'Stiff-Legged_Dumbbell_Deadlift': 'pesoMuerto',
  'Calf_Raises_-_With_Bands': 'gemelos',
  Standing_Barbell_Calf_Raise: 'gemelos',
  Standing_Calf_Raises: 'gemelos',
  Standing_Dumbbell_Calf_Raise: 'gemelos',
  Star_Jump: 'saltoTijera',
  Fast_Skipping: 'marcha',
  Trail_Running_Walking: 'marcha',
  Standing_Toe_Touches: 'tocarPuntas',
  Cat_Stretch: 'cuadrupedia',
  Childs_Pose: 'posturaNino',
  Superman: 'superman',
  'Barbell_Bench_Press_-_Medium_Grip': 'pressPecho',
  Dumbbell_Bench_Press: 'pressPecho'
};

export const EJERCICIOS_CON_FIGURA = Object.keys(REGLAS);

export const baseDeEjercicio = (id: string): ClaveBase | null =>
  Object.hasOwn(REGLAS, id) ? (REGLAS[id] ?? null) : null;
