/**
 * El dibujo de cada receta: qué ingredientes se ven en el plato y con qué forma. Sale de
 * los propios ingredientes, así que el dibujo nunca enseña algo que la receta no lleva.
 */
export type Forma =
  | 'granos'
  | 'bolitas'
  | 'hojas'
  | 'rodajas'
  | 'filete'
  | 'cubos'
  | 'ramos'
  | 'tiras'
  | 'huevo'
  | 'aguacate'
  | 'disco'
  | 'rebanada'
  | 'camaron'
  | 'crema'
  | 'manzana';
export type Tono =
  | 'blanco'
  | 'crema'
  | 'dorado'
  | 'tostado'
  | 'marron'
  | 'rojo'
  | 'naranja'
  | 'rosa'
  | 'verde'
  | 'claro'
  | 'morado'
  | 'amarillo';
export type Recipiente = 'plato' | 'tazon' | 'vaso';

/** Por el nombre de referencia del catálogo. Lo que solo condimenta no se dibuja. */
const DIBUJO: Readonly<Record<string, readonly [Forma, Tono]>> = {
  'Apple with skin': ['manzana', 'rojo'],
  'Baked sweet potato': ['cubos', 'naranja'],
  Blueberries: ['bolitas', 'morado'],
  'Boiled cassava': ['tiras', 'crema'],
  'Boiled potato with skin': ['cubos', 'dorado'],
  Cabbage: ['hojas', 'claro'],
  'Cooked asparagus': ['tiras', 'verde'],
  'Cooked brown rice': ['granos', 'tostado'],
  'Cooked cauliflower': ['ramos', 'crema'],
  'Cooked chicken thigh (skinless)': ['filete', 'tostado'],
  'Cooked chickpeas': ['bolitas', 'dorado'],
  'Cooked green beans': ['tiras', 'verde'],
  'Cooked lentils': ['bolitas', 'marron'],
  'Cooked pumpkin': ['cubos', 'naranja'],
  'Cooked quinoa': ['granos', 'crema'],
  'Cooked red beans': ['bolitas', 'marron'],
  'Cooked shrimp': ['camaron', 'rosa'],
  'Cooked white fish (hake, cod)': ['filete', 'blanco'],
  'Cooked white rice': ['granos', 'blanco'],
  'Cooked whole wheat pasta': ['tiras', 'dorado'],
  'Cottage cheese': ['crema', 'blanco'],
  Cucumber: ['rodajas', 'claro'],
  'Firm tofu': ['cubos', 'crema'],
  'Flour tortilla': ['disco', 'crema'],
  'Fresh white cheese': ['cubos', 'blanco'],
  'Fried ripe plantain': ['rodajas', 'dorado'],
  Granola: ['granos', 'tostado'],
  'Grilled chicken breast': ['filete', 'dorado'],
  'Grilled salmon': ['filete', 'rosa'],
  'Hass avocado': ['aguacate', 'claro'],
  Hummus: ['crema', 'dorado'],
  Kale: ['hojas', 'verde'],
  'Lean beef (sirloin)': ['filete', 'marron'],
  Lettuce: ['hojas', 'claro'],
  Mushrooms: ['rodajas', 'tostado'],
  Onion: ['rodajas', 'morado'],
  'Peanut butter': ['crema', 'tostado'],
  Pineapple: ['cubos', 'amarillo'],
  'Plain Greek yogurt, unsweetened': ['crema', 'blanco'],
  'Raw carrot': ['rodajas', 'naranja'],
  'Raw spinach': ['hojas', 'verde'],
  'Red bell pepper': ['tiras', 'rojo'],
  'Ripe banana': ['rodajas', 'amarillo'],
  'Roast pork loin': ['filete', 'tostado'],
  'Roast turkey breast': ['filete', 'crema'],
  'Rolled oats': ['granos', 'crema'],
  'Steamed broccoli': ['ramos', 'verde'],
  Strawberries: ['bolitas', 'rojo'],
  Tomato: ['rodajas', 'rojo'],
  'Traditional white corn arepa': ['disco', 'dorado'],
  'Tuna in water (drained)': ['cubos', 'rosa'],
  Walnuts: ['bolitas', 'tostado'],
  'Whole egg, boiled or scrambled': ['huevo', 'amarillo'],
  'Whole wheat sandwich bread': ['rebanada', 'tostado'],
  Zucchini: ['rodajas', 'verde']
};
const TAZON = new Set([
  'avena_platano_canela',
  'yogur_frutos_rojos_granola',
  'lentejas_guisadas',
  'sopa_verduras_pollo',
  'frutas_queso_cottage'
]);
/** Las bases van debajo y ocupan el centro. */
const BASE = new Set<Forma>(['disco', 'rebanada', 'crema']);

export interface Pieza {
  readonly forma: Forma;
  readonly tono: Tono;
  readonly x: number;
  readonly y: number;
  readonly giro: number;
  readonly escala: number;
}
export interface Dibujo {
  readonly recipiente: Recipiente;
  readonly piezas: readonly Pieza[];
}

export const tieneDibujo = (ingrediente: string): boolean => Object.hasOwn(DIBUJO, ingrediente);

/** Hasta cuatro ingredientes repartidos en el plato, siempre igual para la misma receta. */
export function dibujoDe(receta: { id: string; ingredientes: readonly string[] }): Dibujo {
  const recipiente: Recipiente = receta.id.startsWith('batido')
    ? 'vaso'
    : TAZON.has(receta.id)
      ? 'tazon'
      : 'plato';
  const visibles = receta.ingredientes.flatMap((k) => (DIBUJO[k] ? [DIBUJO[k]] : [])).slice(0, 5);
  const base = visibles.find(([f]) => BASE.has(f));
  const resto = visibles.filter((v) => v !== base).slice(0, 4);
  const n = resto.length;
  const semilla = [...receta.id].reduce((s, c) => (s * 31 + c.charCodeAt(0)) % 360, 7);
  const piezas: Pieza[] = [];
  if (base) {
    piezas.push({ forma: base[0], tono: base[1], x: 50, y: 50, giro: semilla % 40, escala: 1.75 });
  }
  const radio = n === 1 ? 0 : n === 2 ? 14 : 17;
  resto.forEach(([forma, tono], i) => {
    const a = ((semilla + (360 / n) * i) * Math.PI) / 180;
    piezas.push({
      forma,
      tono,
      x: Math.round((50 + Math.cos(a) * radio) * 10) / 10,
      y: Math.round((50 + Math.sin(a) * radio) * 10) / 10,
      giro: (semilla + i * 67) % 90,
      escala: n === 1 ? 1.35 : n === 2 ? 1.1 : n === 3 ? 0.98 : 0.88
    });
  });
  return { recipiente, piezas };
}

/** Puntos repartidos en un círculo de radio 13, en espiral: parejos y sin azar. */
export const puntos = (n: number, radio = 13): readonly (readonly [number, number, number])[] =>
  Array.from({ length: n }, (_, i) => {
    const r = radio * Math.sqrt((i + 0.5) / n);
    const a = i * 2.39996;
    return [
      Math.round(Math.cos(a) * r * 100) / 100,
      Math.round(Math.sin(a) * r * 100) / 100,
      Math.round((i * 137) % 180)
    ] as const;
  });
