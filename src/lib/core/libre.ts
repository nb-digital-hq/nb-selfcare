/**
 * «Libre»: lo que lleva ganado un contador, sus hitos y lo que recupera el cuerpo. Las
 * mismas reglas y fuentes que en el teléfono (`quit_catalog.dart`, `quit_progress.dart`):
 * los dos cuentan el mismo contador y tienen que decir lo mismo.
 */
const DIA = 86_400;
const H = 3_600;
const MIN = 60;

export type Medida = 'unidades' | 'tiempo' | 'nada';
type Beneficio = readonly [segundos: number, clave: ClaveBeneficio];

const AZUCAR = [
  [3 * DIA, 'sugar_3d'],
  [14 * DIA, 'sugar_2w'],
  [30 * DIA, 'sugar_1m'],
  [90 * DIA, 'sugar_3m']
] as const;
const PANTALLA = [
  [DIA, 'screen_1d'],
  [7 * DIA, 'screen_1w'],
  [21 * DIA, 'screen_3w']
] as const;

const BENEFICIOS = {
  tobacco: [
    [20 * MIN, 'tobacco_20m'],
    [12 * H, 'tobacco_12h'],
    [2 * DIA, 'tobacco_2d'],
    [3 * DIA, 'tobacco_3d'],
    [14 * DIA, 'tobacco_2w'],
    [30 * DIA, 'tobacco_1m'],
    [365 * DIA, 'tobacco_1y'],
    [5 * 365 * DIA, 'tobacco_5y'],
    [10 * 365 * DIA, 'tobacco_10y']
  ],
  vape: [
    [20 * MIN, 'vape_20m'],
    [3 * DIA, 'vape_3d'],
    [14 * DIA, 'vape_2w'],
    [28 * DIA, 'vape_4w'],
    [90 * DIA, 'vape_3m']
  ],
  alcohol: [
    [DIA, 'alcohol_1d'],
    [3 * DIA, 'alcohol_3d'],
    [7 * DIA, 'alcohol_1w'],
    [14 * DIA, 'alcohol_2w'],
    [30 * DIA, 'alcohol_1m'],
    [90 * DIA, 'alcohol_3m'],
    [365 * DIA, 'alcohol_1y']
  ],
  sugar: AZUCAR,
  soda: AZUCAR,
  junk_food: AZUCAR,
  caffeine: [
    [DIA, 'caffeine_1d'],
    [2 * DIA, 'caffeine_2d'],
    [9 * DIA, 'caffeine_9d'],
    [14 * DIA, 'caffeine_2w']
  ],
  social_media: PANTALLA,
  gaming: PANTALLA,
  gambling: [
    [DIA, 'gambling_1d'],
    [7 * DIA, 'gambling_1w'],
    [30 * DIA, 'gambling_1m'],
    [90 * DIA, 'gambling_3m']
  ],
  cannabis: [
    [2 * DIA, 'cannabis_2d'],
    [7 * DIA, 'cannabis_1w'],
    [14 * DIA, 'cannabis_2w'],
    [28 * DIA, 'cannabis_4w']
  ],
  adult_content: [],
  nail_biting: [
    [7 * DIA, 'nails_1w'],
    [30 * DIA, 'nails_1m'],
    [120 * DIA, 'nails_4m']
  ],
  custom: []
} as const;

export type ClaveLibre = keyof typeof BENEFICIOS;
export type ClaveBeneficio = (typeof BENEFICIOS)[ClaveLibre][number][1];

export const CLAVES_LIBRE = Object.keys(BENEFICIOS) as ClaveLibre[];

/** Una clave que no se conoce (datos de otra versión) se trata como un hábito propio. */
export const claveLibre = (clave: string): ClaveLibre =>
  Object.hasOwn(BENEFICIOS, clave) ? (clave as ClaveLibre) : 'custom';

export function medidaDe(clave: string): Medida {
  const c = claveLibre(clave);
  if (c === 'social_media' || c === 'gaming' || c === 'adult_content') return 'tiempo';
  return c === 'gambling' || c === 'nail_biting' ? 'nada' : 'unidades';
}

/** Cómo se pregunta y se cuenta lo que no se consumió. */
export function unidadDe(clave: string) {
  const c = claveLibre(clave);
  if (c === 'sugar' || c === 'junk_food') return 'porciones';
  if (c === 'tobacco' || c === 'alcohol' || c === 'soda' || c === 'caffeine') return c;
  return 'veces';
}

export const beneficiosDe = (clave: string): readonly Beneficio[] => BENEFICIOS[claveLibre(clave)];

/** Los hitos de una racha, en segundos: los de `HITOS_LIBRE` en el motor. */
export const HITOS: readonly number[] = [1, 3, 7, 14, 30, 66, 90, 180, 365, 730].map(
  (d) => d * DIA
);

export interface DatosLibre {
  inicio: string;
  rachaMaxima: number;
  acumulado: number;
  costeDiario: number | null;
  unidadesDiarias: number | null;
  minutosDiarios: number | null;
}

export interface Progreso {
  /** Segundos de la racha en curso. */
  racha: number;
  /** Segundos libres en total: esta racha y las anteriores. */
  total: number;
  mejor: number;
  dinero: number | null;
  unidades: number | null;
  minutos: number | null;
  hitos: number;
  proximo: number | null;
  /** De 0 a 1, del hito anterior al próximo. */
  avance: number;
}

export function progreso(c: DatosLibre, ahora: Date = new Date()): Progreso {
  const inicio = new Date(c.inicio).getTime();
  // Un inicio en el futuro (reloj cambiado) cuenta como recién empezado.
  const racha = Number.isNaN(inicio)
    ? 0
    : Math.max(0, Math.floor((ahora.getTime() - inicio) / 1000));
  const total = racha + Math.max(0, c.acumulado);
  const dias = total / DIA;
  const por = (v: number | null) => (v === null || v <= 0 ? null : v * dias);
  const hitos = HITOS.filter((h) => racha >= h).length;
  const proximo = HITOS[hitos] ?? null;
  const previo = HITOS[hitos - 1] ?? 0;
  return {
    racha,
    total,
    mejor: Math.max(c.rachaMaxima, racha),
    dinero: por(c.costeDiario),
    unidades: por(c.unidadesDiarias),
    minutos: por(c.minutosDiarios),
    hitos,
    proximo,
    avance: proximo === null ? 1 : (racha - previo) / (proximo - previo)
  };
}

/** Los trozos de una duración, para escribirla corta: «12 d 4 h». */
export const partes = (segundos: number) => ({
  dias: Math.floor(segundos / DIA),
  horas: Math.floor((segundos % DIA) / H),
  minutos: Math.floor((segundos % H) / MIN)
});

/** Una duración redonda y su unidad: «3 semanas», «1 año». */
export function lapso(segundos: number): {
  unidad: 'minutos' | 'horas' | 'dias' | 'semanas' | 'meses' | 'anios';
  n: number;
} {
  const d = Math.floor(segundos / DIA);
  if (d === 0) {
    const h = Math.floor(segundos / H);
    return h > 0 ? { unidad: 'horas', n: h } : { unidad: 'minutos', n: Math.floor(segundos / MIN) };
  }
  if (d % 365 === 0) return { unidad: 'anios', n: d / 365 };
  if (d % 30 === 0 && d < 365) return { unidad: 'meses', n: d / 30 };
  if (d % 7 === 0 && d < 30) return { unidad: 'semanas', n: d / 7 };
  return { unidad: 'dias', n: d };
}
