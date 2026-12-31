import { describe, expect, it } from 'vitest';
import catalogo from '../../../../src-tauri/semilla/ejercicios.json';
import { leerGustos } from './calma.svelte';
import {
  BASES,
  baseDe,
  baseDeEjercicio,
  type ClaveBase,
  EJERCICIOS_CON_FIGURA
} from './ejercicios';
import { deApoyos, deFrente, entreApoyos, entrePosturas, type Punto } from './figura';
import { capasDe, PAISAJES } from './paisajes';
import { movimientoDe, PAUSAS, vaiven } from './pausas';
import { nivelSugerido, pasosDePelvico, pasosDeRelajar } from './pelvico';
import {
  ciclosDe,
  pasosDeRespiracion,
  patronDe,
  pulmon,
  ritmoDe,
  segundosDeCiclo
} from './respiracion';
import { diaQueToca, diasDe, pasosDeRutina } from './rutina';
import { inicioDe, momentoDe, reloj, totalDe } from './secuencia';
import { muestras, SONIDOS } from './sonido';

const largo = (a: Punto, b: Punto) => Math.hypot(a[0] - b[0], a[1] - b[1]);

describe('una sesión guiada', () => {
  const pasos = [
    { indicacion: 'a', segundos: 3 },
    { indicacion: 'b', segundos: 2 }
  ];
  it('dice en qué paso va y cuánto queda', () => {
    expect(momentoDe(pasos, 0)).toMatchObject({
      indice: 0,
      quedanPaso: 3,
      quedan: 5,
      hecha: false
    });
    expect(momentoDe(pasos, 3)).toMatchObject({ indice: 1, quedanPaso: 2 });
    expect(momentoDe(pasos, 4.2)).toMatchObject({ indice: 1, quedanPaso: 1, quedan: 1 });
    expect(momentoDe(pasos, 99)).toMatchObject({ indice: 1, avance: 1, hecha: true });
    expect(momentoDe(pasos, Number.NaN).indice).toBe(0);
  });
  it('salta al principio de un paso', () => {
    expect(inicioDe(pasos, 1)).toBe(3);
    expect(inicioDe(pasos, 9)).toBe(totalDe(pasos));
    expect(reloj(125.9)).toBe('2:05');
  });
});

describe('la respiración', () => {
  it('nunca se corta a mitad de una exhalación', () => {
    for (const clave of ['box', 'triangle', 'relax', 'coherence']) {
      const p = patronDe(clave);
      for (const m of [1, 3, 5])
        expect(totalDe(pasosDeRespiracion(p, m))).toBe(ciclosDe(p, m) * segundosDeCiclo(p));
    }
    expect(ritmoDe(patronDe('relax'))).toBe('4-7-8');
    expect(ciclosDe(patronDe('coherence'), 1)).toBe(6);
  });
  it('los pulmones van de vacíos a llenos y vuelven sin saltos', () => {
    expect([pulmon('inhale', 0), pulmon('inhale', 1), pulmon('holdIn', 0.5)]).toEqual([0, 1, 1]);
    expect([pulmon('exhale', 0), pulmon('exhale', 1), pulmon('holdOut', 0.5)]).toEqual([1, 0, 0]);
  });
});

describe('el suelo pélvico', () => {
  it('siempre termina soltando y descansa tanto como aprieta', () => {
    for (let n = 1; n <= 5; n++) {
      const pasos = pasosDePelvico(n);
      expect(pasos.at(-1)?.indicacion).toBe('lengthenExhale');
      const suma = (i: string) =>
        pasos.filter((p) => p.indicacion === i).reduce((s, p) => s + p.segundos, 0);
      expect(suma('release')).toBeGreaterThanOrEqual(suma('squeeze'));
    }
    expect(pasosDeRelajar().some((p) => p.indicacion === 'squeeze')).toBe(false);
  });
  it('solo sugiere subir, y nunca más allá del último nivel', () => {
    expect(nivelSugerido(1, 5)).toBeNull();
    expect(nivelSugerido(1, 6)).toBe(2);
    expect(nivelSugerido(5, 60)).toBeNull();
  });
});

describe('la figura', () => {
  const comprobar = (a: ReturnType<typeof deFrente>, pierna: number) => {
    for (const i of [0, 1] as const) {
      expect(largo(a.hombros[i], a.codos[i])).toBeCloseTo(13, 1);
      expect(largo(a.codos[i], a.manos[i])).toBeCloseTo(13, 1);
      expect(largo(a.ingles[i], a.rodillas[i])).toBeCloseTo(pierna, 1);
      expect(largo(a.rodillas[i], a.pies[i])).toBeCloseTo(pierna, 1);
    }
    for (const [x, y] of [...a.manos, ...a.pies, ...a.codos, ...a.rodillas, a.cabeza]) {
      expect(x).toBeGreaterThan(-4);
      expect(x).toBeLessThan(104);
      expect(y).toBeGreaterThan(-8);
      // Nadie atraviesa el suelo.
      expect(y).toBeLessThan(97);
    }
  };
  it('no estira brazos ni piernas ni se sale del dibujo en ningún ejercicio', () => {
    for (const clave of Object.keys(BASES) as ClaveBase[]) {
      const b = baseDe(clave);
      for (let t = 0; t <= 1; t += 0.1) comprobar(deApoyos(entreApoyos(b.vuelta, b.ida, t), b), 20);
    }
  });
  it('tampoco en ninguna pausa', () => {
    for (const p of Object.values(PAUSAS).flat()) {
      const m = movimientoDe(p.indicacion);
      for (let t = 0; t <= 1; t += 0.25)
        comprobar(deFrente(entrePosturas(m.vuelta, m.ida, t)), m.ida.sentada ? 15 : 19.5);
    }
  });
  it('un estiramiento llega y se queda; lo demás va y viene', () => {
    expect(vaiven({ quieto: true }, 10)).toBe(1);
    expect(vaiven({}, 0)).toBe(0);
    expect(vaiven({}, 1.5)).toBeCloseTo(1);
    expect(vaiven({}, 3)).toBeCloseTo(0);
  });
});

describe('los ejercicios con figura', () => {
  it('existen todos en el catálogo', () => {
    const ids = new Set((catalogo as { id: string }[]).map((e) => e.id));
    expect(EJERCICIOS_CON_FIGURA.filter((id) => !ids.has(id))).toEqual([]);
  });
  it('lo que no está en la lista no enseña figura', () => {
    expect(baseDeEjercicio('Pushups')).toBe('flexion');
    expect(baseDeEjercicio('Clean_and_Jerk')).toBeNull();
    expect(baseDeEjercicio('toString')).toBeNull();
  });
});

describe('una rutina paso a paso', () => {
  const b = (dia: number, series: number, descansoS: number, porTiempo = false) => ({
    bloque: { ejercicio: 'Plank', dia, series, repeticiones: 30, descansoS },
    nombre: 'Plancha',
    zonas: [],
    porTiempo
  });
  it('alterna series y descansos, y no descansa al final', () => {
    const pasos = pasosDeRutina([b(1, 2, 60), b(2, 1, 60), b(1, 1, 45, true)], 1);
    expect(pasos.map((p) => p.tipo)).toEqual(['serie', 'descanso', 'serie', 'descanso', 'serie']);
    expect(pasos.at(-1)).toMatchObject({ serie: 1, series: 1, cantidad: 30, porTiempo: true });
    expect(pasosDeRutina([], 1)).toEqual([]);
  });
  it('propone hoy o el siguiente día con ejercicios', () => {
    const dias = diasDe([b(5, 1, 0), b(1, 1, 0), b(5, 1, 0)]);
    expect(dias).toEqual([1, 5]);
    expect([diaQueToca(dias, 1), diaQueToca(dias, 3), diaQueToca(dias, 6)]).toEqual([1, 5, 1]);
    expect(diaQueToca([], 3)).toBeNull();
  });
});

describe('la Sala de calma', () => {
  it('genera sonido audible, sin saturar y sin salto en el bucle', () => {
    for (const s of SONIDOS) {
      const m = muestras(s, 8000, 11);
      const rms = Math.sqrt(m.reduce((a, v) => a + v * v, 0) / m.length);
      if (s === 'ninguno') expect(rms).toBe(0);
      else {
        expect(rms).toBeGreaterThan(0.03);
        expect(m.filter((v) => Math.abs(v) >= 1).length / m.length).toBeLessThan(0.001);
        const saltos = m.map((v, i) => Math.abs(v - (m[i + 1] ?? v)));
        expect(Math.abs((m[0] ?? 0) - (m.at(-1) ?? 0))).toBeLessThanOrEqual(
          saltos.reduce((mayor, x) => Math.max(mayor, x), 0) * 1.5
        );
      }
    }
  });
  it('dibuja cuatro capas por paisaje, siempre iguales y sin valores rotos', () => {
    for (const p of PAISAJES) {
      expect(capasDe(p)).toHaveLength(4);
      for (const c of capasDe(p)) expect(c.d).not.toMatch(/NaN|undefined|Infinity/);
    }
  });
  it('recuerda lo elegido y descarta lo que no entiende', () => {
    expect(
      leerGustos('{"patron":"box","minutos":5,"paisaje":"noche","sonido":"lluvia","volumen":0.2}')
    ).toEqual({
      patron: 'box',
      minutos: 5,
      paisaje: 'noche',
      sonido: 'lluvia',
      volumen: 0.2
    });
    expect(leerGustos('{"patron":"x","minutos":99,"volumen":7}')).toEqual(leerGustos(null));
    expect(leerGustos('roto')).toEqual(leerGustos(null));
  });
});
