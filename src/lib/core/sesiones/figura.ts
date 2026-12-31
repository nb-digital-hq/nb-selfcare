/**
 * La figura que enseña cada movimiento. Dos formas de describir una postura acaban en las
 * mismas articulaciones: por ángulos y de frente (las pausas, iguales a las del teléfono,
 * `active_break_catalog.dart`) y por apoyos (los ejercicios: se dice dónde están cadera,
 * manos y pies, y codos y rodillas salen solos con brazos y piernas de largo fijo).
 *
 * El lienzo mide 100 × 100 con el suelo en `SUELO`; hacia abajo crece la `y`.
 */
export type Punto = readonly [x: number, y: number];
type Par = readonly [Punto, Punto];

export const SUELO = 92;
const TRONCO = 26;
const BRAZO = 13;
const PIERNA = 20;
const RADIO_CABEZA = 6.5;
const CUELLO = 9.5;

export interface Articulaciones {
  readonly cabeza: Punto;
  readonly radio: number;
  readonly ojos: readonly Punto[];
  readonly ojosCerrados: boolean;
  readonly cuello: Punto;
  readonly cadera: Punto;
  readonly hombros: Par;
  readonly codos: Par;
  readonly manos: Par;
  readonly ingles: Par;
  readonly rodillas: Par;
  readonly pies: Par;
}

const rad = (g: number) => (g * Math.PI) / 180;
const sumar = (a: Punto, dx: number, dy: number): Punto => [a[0] + dx, a[1] + dy];

/** Una postura vista de frente, por ángulos en grados. 0 = colgando; positivo = hacia fuera. */
export interface PosturaDeFrente {
  readonly tronco?: number;
  readonly cabeza?: number;
  /** Giro de la cabeza, de −1 (izquierda) a 1 (derecha). */
  readonly giro?: number;
  readonly hombros?: number;
  readonly brazos?: readonly [izquierdo: number, derecho: number];
  readonly antebrazos?: readonly [number, number];
  readonly piernas?: readonly [number, number];
  readonly espinillas?: readonly [number, number];
  readonly sentada?: boolean;
  readonly ojosCerrados?: boolean;
}

export type Ajuste = Required<PosturaDeFrente>;

export const completar = (p: PosturaDeFrente): Ajuste => ({
  tronco: 0,
  cabeza: 0,
  giro: 0,
  hombros: 0,
  brazos: [12, 12],
  antebrazos: [0, 0],
  piernas: p.sentada ? [70, 70] : [6, 6],
  espinillas: p.sentada ? [70, 70] : [0, 0],
  sentada: false,
  ojosCerrados: false,
  ...p
});

const mezcla = (a: number, b: number, t: number) => a + (b - a) * t;
const mezclaPar = (a: readonly [number, number], b: readonly [number, number], t: number) =>
  [mezcla(a[0], b[0], t), mezcla(a[1], b[1], t)] as const;

export function entrePosturas(a: PosturaDeFrente, b: PosturaDeFrente, t: number): Ajuste {
  const [x, y] = [completar(a), completar(b)];
  return {
    tronco: mezcla(x.tronco, y.tronco, t),
    cabeza: mezcla(x.cabeza, y.cabeza, t),
    giro: mezcla(x.giro, y.giro, t),
    hombros: mezcla(x.hombros, y.hombros, t),
    brazos: mezclaPar(x.brazos, y.brazos, t),
    antebrazos: mezclaPar(x.antebrazos, y.antebrazos, t),
    piernas: mezclaPar(x.piernas, y.piernas, t),
    espinillas: mezclaPar(x.espinillas, y.espinillas, t),
    sentada: y.sentada,
    ojosCerrados: t > 0.5 ? y.ojosCerrados : x.ojosCerrados
  };
}

function rostro(cabeza: Punto, inclinacion: number, giro: number): readonly Punto[] {
  const eje: Punto = [Math.cos(inclinacion), Math.sin(inclinacion)];
  return [-1, 1].map((s) =>
    sumar(
      cabeza,
      eje[0] * (giro * RADIO_CABEZA * 0.45 + s * RADIO_CABEZA * 0.36) + eje[1] * 0.8,
      eje[1] * (giro * RADIO_CABEZA * 0.45 + s * RADIO_CABEZA * 0.36) - eje[0] * 0.8
    )
  );
}

export function deFrente(postura: PosturaDeFrente): Articulaciones {
  const p = completar(postura);
  const cadera: Punto = [50, p.sentada ? 63 : 53];
  const lado = rad(p.tronco);
  const cuello = sumar(cadera, Math.sin(lado) * TRONCO, -Math.cos(lado) * TRONCO);
  const medio = 9;
  const alza = 2 - p.hombros * 4;
  const hombro = (s: number) =>
    sumar(cuello, s * Math.cos(lado) * medio, s * Math.sin(lado) * medio + alza);
  const segmento = (desde: Punto, angulo: number, largo: number) =>
    sumar(desde, Math.sin(angulo) * largo, Math.cos(angulo) * largo);
  const largoPierna = p.sentada ? 15 : 19.5;
  const brazo = (i: 0 | 1) => {
    const s = i === 0 ? -1 : 1;
    const inicio = hombro(s);
    const a1 = rad(p.brazos[i]) * s + lado;
    const codo = segmento(inicio, a1, BRAZO);
    return { inicio, codo, fin: segmento(codo, a1 - rad(p.antebrazos[i]) * s, BRAZO) };
  };
  const pierna = (i: 0 | 1) => {
    const s = i === 0 ? -1 : 1;
    const inicio = sumar(cadera, s * 4, 0);
    const a1 = rad(p.piernas[i]) * s;
    const rodilla = segmento(inicio, a1, largoPierna);
    return {
      inicio,
      codo: rodilla,
      fin: segmento(rodilla, a1 - rad(p.espinillas[i]) * s, largoPierna)
    };
  };
  const [bi, bd, pi, pd] = [brazo(0), brazo(1), pierna(0), pierna(1)];
  const inclinacion = lado + rad(p.cabeza);
  const cabeza = sumar(cuello, Math.sin(inclinacion) * CUELLO, -Math.cos(inclinacion) * CUELLO);
  return {
    cabeza,
    radio: RADIO_CABEZA,
    ojos: rostro(cabeza, inclinacion, p.giro),
    ojosCerrados: p.ojosCerrados,
    cuello,
    cadera,
    hombros: [bi.inicio, bd.inicio],
    codos: [bi.codo, bd.codo],
    manos: [bi.fin, bd.fin],
    ingles: [pi.inicio, pd.inicio],
    rodillas: [pi.codo, pd.codo],
    pies: [pi.fin, pd.fin]
  };
}

/** Una postura por apoyos: dónde están la cadera, las manos y los pies. */
export interface Apoyos {
  readonly cadera: Punto;
  /** Hacia dónde apunta el tronco: 0 = arriba, 90 = derecha, −90 = izquierda. */
  readonly tronco: number;
  readonly cabeza?: number;
  readonly manos: Par;
  readonly pies: Par;
}

/** Hacia dónde se doblan codos y rodillas, y si se mira de frente o de lado. */
export interface Vista {
  readonly codo?: Punto;
  readonly rodilla?: Punto;
  readonly frente?: boolean;
}

/** Codo o rodilla: el punto a la misma distancia de los dos extremos, hacia donde se dobla. */
function doblez(desde: Punto, hasta: Punto, largo: number, hacia: Punto): [Punto, Punto] {
  const [dx, dy] = [hasta[0] - desde[0], hasta[1] - desde[1]];
  const d = Math.hypot(dx, dy) || 1e-6;
  // Lo que queda más lejos que el brazo estirado se acerca: nunca se alarga el dibujo.
  const k = Math.min(1, (2 * largo * 0.999) / d);
  const fin = sumar(desde, dx * k, dy * k);
  const media = (d * k) / 2;
  const alto = Math.sqrt(Math.max(0, largo * largo - media * media));
  const [nx, ny] = [-dy / d, dx / d];
  const signo = nx * hacia[0] + ny * hacia[1] >= 0 ? 1 : -1;
  return [sumar(desde, (dx * k) / 2 + nx * alto * signo, (dy * k) / 2 + ny * alto * signo), fin];
}

const mezclaPunto = (a: Punto, b: Punto, t: number): Punto => [
  mezcla(a[0], b[0], t),
  mezcla(a[1], b[1], t)
];

export function entreApoyos(a: Apoyos, b: Apoyos, t: number): Apoyos {
  return {
    cadera: mezclaPunto(a.cadera, b.cadera, t),
    tronco: mezcla(a.tronco, b.tronco, t),
    cabeza: mezcla(a.cabeza ?? 0, b.cabeza ?? 0, t),
    manos: [mezclaPunto(a.manos[0], b.manos[0], t), mezclaPunto(a.manos[1], b.manos[1], t)],
    pies: [mezclaPunto(a.pies[0], b.pies[0], t), mezclaPunto(a.pies[1], b.pies[1], t)]
  };
}

export function deApoyos(a: Apoyos, vista: Vista = {}): Articulaciones {
  const { codo = [-1, 0.4], rodilla = [1, 0], frente = false } = vista;
  const lado = rad(a.tronco);
  const cuello = sumar(a.cadera, Math.sin(lado) * TRONCO, -Math.cos(lado) * TRONCO);
  const inclinacion = lado + rad(a.cabeza ?? 0);
  const cabeza = sumar(cuello, Math.sin(inclinacion) * CUELLO, -Math.cos(inclinacion) * CUELLO);
  const hombros: Par = frente ? [sumar(cuello, -9, 1.5), sumar(cuello, 9, 1.5)] : [cuello, cuello];
  const ingles: Par = frente
    ? [sumar(a.cadera, -4, 0), sumar(a.cadera, 4, 0)]
    : [a.cadera, a.cadera];
  // De frente, codos y rodillas se abren cada uno hacia su lado.
  const espejo = (v: Punto, i: 0 | 1): Punto => (frente && i === 0 ? [-v[0], v[1]] : v);
  const brazo = (i: 0 | 1) => doblez(hombros[i], a.manos[i], BRAZO, espejo(codo, i));
  const pierna = (i: 0 | 1) => doblez(ingles[i], a.pies[i], PIERNA, espejo(rodilla, i));
  const [bi, bd, pi, pd] = [brazo(0), brazo(1), pierna(0), pierna(1)];
  return {
    cabeza,
    radio: RADIO_CABEZA,
    // De lado se ve un ojo, hacia donde mira.
    ojos: frente
      ? rostro(cabeza, inclinacion, 0)
      : [sumar(cabeza, Math.cos(inclinacion) * 3, Math.sin(inclinacion) * 3)],
    ojosCerrados: false,
    cuello,
    cadera: a.cadera,
    hombros,
    codos: [bi[0], bd[0]],
    manos: [bi[1], bd[1]],
    ingles,
    rodillas: [pi[0], pd[0]],
    pies: [pi[1], pd[1]]
  };
}
