/** La imagen de «Tu año»: solo días y totales, con los colores del tema en uso. */
import { type Casilla, columnasDeMes, nivelDe } from './anio.ts';

export interface DatosDeImagen {
  anio: number;
  titulo: string;
  resumen: string;
  meses: readonly string[];
  casillas: readonly Casilla[];
  totales: readonly { nombre: string; valor: string; detalle: string }[];
}

const ANCHO = 1920;
const ALTO = 1080;
const MARGEN = 110;

export async function imagenDelAnio(d: DatosDeImagen): Promise<Uint8Array> {
  const lienzo = document.createElement('canvas');
  lienzo.width = ANCHO;
  lienzo.height = ALTO;
  const c = lienzo.getContext('2d');
  if (!c) throw new Error('canvas');
  const estilo = getComputedStyle(document.documentElement);
  const color = (v: string) => estilo.getPropertyValue(v).trim();
  const fuente = getComputedStyle(document.body).fontFamily;
  const letra = (peso: number, px: number) => {
    c.font = `${peso} ${px}px ${fuente}`;
  };
  await document.fonts.ready;
  const tinta = color('--m3c-on-surface');
  const suave = color('--m3c-on-surface-variant');
  const acento = color('--m3c-primary');

  c.fillStyle = color('--m3c-surface');
  c.fillRect(0, 0, ANCHO, ALTO);
  c.textBaseline = 'alphabetic';
  c.fillStyle = tinta;
  letra(700, 132);
  c.fillText(String(d.anio), MARGEN - 6, 210);
  letra(600, 44);
  c.textAlign = 'right';
  c.fillText(d.titulo, ANCHO - MARGEN, 160);
  c.fillStyle = suave;
  letra(400, 32);
  c.fillText(d.resumen, ANCHO - MARGEN, 208);
  c.textAlign = 'left';

  const paso = (ANCHO - MARGEN * 2) / ((d.casillas.at(-1)?.columna ?? 52) + 1);
  const lado = paso * 0.8;
  const arriba = 330;
  letra(500, 24);
  columnasDeMes(d.casillas).forEach((col, m) => {
    // Un mes que empieza a mitad de semana se rotula en la primera completa.
    c.fillText(d.meses[m] ?? '', MARGEN + (m === 0 ? 0 : col + 1) * paso, arriba - 22);
  });
  for (const k of d.casillas) {
    const n = nivelDe(k.clases, null);
    c.globalAlpha = n === 0 ? 1 : 0.25 + n * 0.1875;
    c.fillStyle = n === 0 ? color('--m3c-surface-container-high') : acento;
    c.beginPath();
    c.roundRect(MARGEN + k.columna * paso, arriba + k.fila * paso, lado, lado, lado * 0.28);
    c.fill();
  }
  c.globalAlpha = 1;

  const columnas = 4;
  const ancho = (ANCHO - MARGEN * 2) / columnas;
  const base = arriba + 7 * paso + 90;
  d.totales.slice(0, 8).forEach((t, i) => {
    const x = MARGEN + (i % columnas) * ancho;
    const y = base + Math.floor(i / columnas) * 150;
    c.fillStyle = suave;
    letra(400, 26);
    c.fillText(t.nombre, x, y);
    c.fillStyle = tinta;
    letra(650, 46);
    c.fillText(t.valor, x, y + 52);
    c.fillStyle = suave;
    letra(400, 24);
    c.fillText(t.detalle, x, y + 88);
  });
  c.fillStyle = suave;
  letra(500, 24);
  c.textAlign = 'right';
  c.fillText('NB SelfCare', ANCHO - MARGEN, ALTO - 50);

  const blob = await new Promise<Blob | null>((r) => lienzo.toBlob(r, 'image/png'));
  if (!blob) throw new Error('png');
  return new Uint8Array(await blob.arrayBuffer());
}
