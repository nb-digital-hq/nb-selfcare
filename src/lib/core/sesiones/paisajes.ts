/**
 * Los paisajes de la Sala de calma: cuatro capas dibujadas por fórmulas, de la más lejana
 * a la más cercana. Todo es propio y vectorial; no hay fotos ni archivos que cargar.
 */
export type ClavePaisaje = 'mar' | 'bosque' | 'noche' | 'montana';
export const PAISAJES: readonly ClavePaisaje[] = ['mar', 'bosque', 'noche', 'montana'];

/** El lienzo de cada capa: más ancho que la escena, para poder desplazarla sin huecos. */
export const LIENZO = { ancho: 1920, alto: 900 } as const;

export interface Capa {
  readonly d: string;
  /** Cuánto se mueve con la respiración, en % de su alto. */
  readonly aire: number;
  /** Vaivén horizontal en % de su ancho, y su periodo en segundos. */
  readonly deriva: number;
  readonly periodo: number;
}

/** Aleatorio con semilla: el paisaje es siempre el mismo. */
export function azar(semilla: number): () => number {
  let s = semilla >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4_294_967_296;
  };
}

const { ancho: W, alto: H } = LIENZO;
const f = (n: number) => n.toFixed(1);
const cerrar = (puntos: string[]) => `M0 ${H}L${puntos.join('L')}L${W} ${H}Z`;

function ondas(base: number, alto: number, largo: number, fase: number): string {
  const p: string[] = [];
  for (let x = 0; x <= W; x += 12) {
    const y =
      base +
      Math.sin((x / largo) * Math.PI * 2 + fase) * alto +
      Math.sin((x / (largo * 0.43)) * Math.PI * 2 + fase * 2.1) * alto * 0.35;
    p.push(`${x} ${f(y)}`);
  }
  return cerrar(p);
}

/** Una cordillera por desplazamiento del punto medio. */
function picos(base: number, alto: number, rugosidad: number, semilla: number): string {
  const r = azar(semilla);
  let ys = [0.4, 0.9, 0.3, 1, 0.5, 0.8, 0.35].map((v) => v * (0.75 + r() * 0.35));
  let salto = 0.26;
  for (let i = 0; i < 5; i++) {
    ys = ys.flatMap((y, j) => {
      const sig = ys[j + 1];
      return sig === undefined ? [y] : [y, (y + sig) / 2 + (r() - 0.5) * salto];
    });
    salto *= rugosidad;
  }
  return cerrar(ys.map((y, i) => `${f((i / (ys.length - 1)) * W)} ${f(base - y * alto)}`));
}

/** Una loma con pinos: triángulos escalonados sobre una onda suave. */
function pinos(base: number, alto: number, paso: number, semilla: number): string {
  const r = azar(semilla);
  const suelo = (x: number) => base + Math.sin((x / W) * Math.PI * 3 + semilla) * alto * 0.35;
  const p: string[] = [`0 ${f(suelo(0))}`];
  for (let x = paso * 0.6; x < W - paso * 0.5; x += paso * (0.62 + r() * 0.5)) {
    const h = alto * (0.6 + r() * 0.65);
    const a = h * 0.2;
    const y = suelo(x);
    const punto = (dx: number, k: number) => p.push(`${f(x + dx)} ${f(y - h * k)}`);
    punto(-a, 0);
    punto(-a * 0.42, 0.3);
    punto(-a * 0.74, 0.3);
    punto(-a * 0.3, 0.62);
    punto(-a * 0.48, 0.62);
    punto(0, 1);
    punto(a * 0.48, 0.62);
    punto(a * 0.3, 0.62);
    punto(a * 0.74, 0.3);
    punto(a * 0.42, 0.3);
    punto(a, 0);
  }
  p.push(`${W} ${f(suelo(W))}`);
  return cerrar(p);
}

const CAPAS: Readonly<Record<ClavePaisaje, readonly Capa[]>> = {
  mar: [
    { d: ondas(560, 5, 620, 0.4), aire: -1.2, deriva: 1.2, periodo: 26 },
    { d: ondas(625, 9, 520, 1.7), aire: -2.4, deriva: 1.8, periodo: 21 },
    { d: ondas(705, 14, 640, 3.1), aire: -4, deriva: 2.4, periodo: 17 },
    { d: ondas(795, 19, 760, 4.6), aire: -6, deriva: 3, periodo: 14 }
  ],
  bosque: [
    { d: pinos(560, 90, 34, 3), aire: -0.8, deriva: 0.4, periodo: 60 },
    { d: pinos(650, 150, 54, 11), aire: -1.6, deriva: 0.6, periodo: 52 },
    { d: pinos(755, 230, 82, 23), aire: -2.6, deriva: 0.9, periodo: 44 },
    { d: pinos(890, 330, 130, 41), aire: -4, deriva: 1.2, periodo: 38 }
  ],
  noche: [
    { d: picos(640, 190, 0.5, 7), aire: -0.8, deriva: 0.3, periodo: 70 },
    { d: ondas(690, 34, 1500, 2.2), aire: -1.6, deriva: 0.5, periodo: 60 },
    { d: pinos(780, 120, 46, 29), aire: -2.4, deriva: 0.7, periodo: 50 },
    { d: ondas(845, 24, 1700, 0.8), aire: -3.6, deriva: 0.9, periodo: 42 }
  ],
  montana: [
    { d: picos(610, 340, 0.55, 5), aire: -0.8, deriva: 0.3, periodo: 70 },
    { d: picos(700, 320, 0.52, 17), aire: -1.8, deriva: 0.5, periodo: 58 },
    { d: picos(800, 270, 0.48, 31), aire: -3, deriva: 0.8, periodo: 48 },
    { d: pinos(900, 150, 60, 13), aire: -4.4, deriva: 1.1, periodo: 40 }
  ]
};
export const capasDe = (p: ClavePaisaje): readonly Capa[] => CAPAS[p];

/** Las estrellas de la noche: posición en %, tamaño y desfase del parpadeo. */
export const ESTRELLAS: readonly { x: number; y: number; r: number; fase: number }[] = (() => {
  const r = azar(97);
  return Array.from({ length: 110 }, () => ({
    x: r() * 1600,
    y: r() ** 1.3 * 560,
    r: 0.7 + r() * 1.5,
    fase: r()
  }));
})();
