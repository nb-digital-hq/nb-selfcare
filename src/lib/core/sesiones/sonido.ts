/**
 * El sonido de la Sala de calma: ruido filtrado, generado aquí. No hay grabaciones, ni
 * descargas, ni licencias de nadie. Las muestras se calculan una vez y se repiten en bucle.
 */
import { azar } from './paisajes.ts';

export type ClaveSonido = 'ninguno' | 'olas' | 'lluvia' | 'viento';
export const SONIDOS: readonly ClaveSonido[] = ['ninguno', 'olas', 'lluvia', 'viento'];

const SEGUNDOS = 14;
/** Lo que se funde el final con el principio, para que el bucle no se note. */
const FUNDIDO = 1.5;

/** Lluvia: casi todo agudo, con gotas sueltas y cercanas que se apagan enseguida. */
function lluvia(crudo: Float32Array, r: () => number): void {
  let previo = 0;
  for (let i = 0; i < crudo.length; i++) {
    const blanco = r() * 2 - 1;
    crudo[i] = (blanco - previo) * 0.34;
    previo = blanco * 0.55 + previo * 0.45;
  }
  for (let g = 0; g < SEGUNDOS * 26; g++) {
    const inicio = Math.floor(r() * Math.max(0, crudo.length - 900));
    const tono = 0.18 + r() * 0.3;
    const fuerza = 0.08 + r() ** 3 * 0.42;
    for (let i = 0; i < 700; i++)
      crudo[inicio + i] =
        (crudo[inicio + i] ?? 0) + Math.sin(i * tono) * fuerza * Math.exp(-i / 95);
  }
}

/** Ruido marrón, cada muestra cerca de la anterior, con algo de espuma encima. */
function marron(crudo: Float32Array, r: () => number, grave: number, espuma: number): void {
  let v = 0;
  for (let i = 0; i < crudo.length; i++) {
    v = (v + 0.02 * (r() * 2 - 1)) / 1.02;
    crudo[i] = v * grave + (r() * 2 - 1) * espuma;
  }
}

/** Una vuelta de ruido entre −1 y 1. Pura: con la misma semilla sale lo mismo. */
export function muestras(sonido: ClaveSonido, frecuencia: number, semilla: number): Float32Array {
  const n = Math.floor(SEGUNDOS * frecuencia);
  const cola = Math.floor(FUNDIDO * frecuencia);
  const crudo = new Float32Array(n + cola);
  const r = azar(semilla);
  if (sonido === 'lluvia') lluvia(crudo, r);
  else if (sonido !== 'ninguno')
    marron(crudo, r, sonido === 'olas' ? 3.2 : 5, sonido === 'olas' ? 0.07 : 0);
  const salida = crudo.slice(0, n);
  for (let i = 0; i < cola; i++) {
    const k = i / cola;
    salida[i] = (crudo[i] ?? 0) * Math.sqrt(k) + (crudo[n + i] ?? 0) * Math.sqrt(1 - k);
  }
  return salida.map((v) => Math.max(-1, Math.min(1, v)));
}

export class SonidoDeCalma {
  #ctx: AudioContext | null = null;
  #fuente: AudioBufferSourceNode | null = null;
  #filtro: BiquadFilterNode | null = null;
  #ola: GainNode | null = null;
  #salida: GainNode | null = null;
  #sonido: ClaveSonido = 'ninguno';

  /** Empieza a sonar; `false` si este equipo no puede reproducirlo. */
  async empezar(sonido: ClaveSonido, volumen: number): Promise<boolean> {
    this.parar();
    this.#sonido = sonido;
    if (sonido === 'ninguno') return true;
    try {
      const ctx = new AudioContext();
      this.#ctx = ctx;
      const buffer = ctx.createBuffer(2, Math.floor(SEGUNDOS * ctx.sampleRate), ctx.sampleRate);
      // Un canal con otra semilla: así se oye alrededor y no en el centro.
      buffer.getChannelData(0).set(muestras(sonido, ctx.sampleRate, 11));
      buffer.getChannelData(1).set(muestras(sonido, ctx.sampleRate, 29));
      const fuente = ctx.createBufferSource();
      fuente.buffer = buffer;
      fuente.loop = true;
      const filtro = ctx.createBiquadFilter();
      filtro.type = sonido === 'viento' ? 'bandpass' : 'lowpass';
      filtro.frequency.value = sonido === 'lluvia' ? 7500 : sonido === 'viento' ? 380 : 700;
      filtro.Q.value = sonido === 'viento' ? 0.9 : 0.3;
      const ola = ctx.createGain();
      const salida = ctx.createGain();
      salida.gain.value = 0;
      fuente.connect(filtro).connect(ola).connect(salida).connect(ctx.destination);
      fuente.start();
      this.#fuente = fuente;
      this.#filtro = filtro;
      this.#ola = ola;
      this.#salida = salida;
      await ctx.resume();
      if (this.#ctx !== ctx) return true;
      this.volumen(volumen, 1.2);
      return ctx.state === 'running';
    } catch {
      this.parar();
      return false;
    }
  }

  volumen(v: number, suavidad = 0.15): void {
    const ctx = this.#ctx;
    // El oído no es lineal: al cuadrado, la mitad del control suena a la mitad.
    if (ctx)
      this.#salida?.gain.setTargetAtTime(
        Math.max(0, Math.min(1, v)) ** 2,
        ctx.currentTime,
        suavidad
      );
  }

  /** Las olas llegan al inhalar y se retiran al exhalar; el viento arrecia un poco. */
  respirar(aire: number): void {
    const ctx = this.#ctx;
    if (!ctx || this.#sonido === 'lluvia') return;
    const olas = this.#sonido === 'olas';
    this.#ola?.gain.setTargetAtTime(
      olas ? 0.28 + aire * 0.72 : 0.65 + aire * 0.35,
      ctx.currentTime,
      0.35
    );
    this.#filtro?.frequency.setTargetAtTime(
      olas ? 420 + aire * 1500 : 300 + aire * 260,
      ctx.currentTime,
      0.5
    );
  }

  pausar(): void {
    void this.#ctx?.suspend().catch(() => {});
  }
  seguir(): void {
    void this.#ctx?.resume().catch(() => {});
  }

  /** Se apaga en medio segundo, sin chasquido, y suelta el dispositivo. */
  parar(): void {
    const ctx = this.#ctx;
    const fuente = this.#fuente;
    this.#ctx = null;
    this.#fuente = null;
    if (!ctx) return;
    this.#salida?.gain.setTargetAtTime(0, ctx.currentTime, 0.12);
    setTimeout(() => {
      try {
        fuente?.stop();
      } catch {
        /* Nunca llegó a sonar. */
      }
      void ctx.close().catch(() => {});
    }, 500);
  }
}
