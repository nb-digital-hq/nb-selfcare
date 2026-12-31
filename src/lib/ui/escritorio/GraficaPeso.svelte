<!--
  @component
  Evolución del peso: la línea de tendencia, los pesajes reales de la báscula como
  puntos sobre ella, el peso objetivo como línea punteada rotulada y una escala Y
  con marcas. Una sola serie: el título la nombra y no hace falta leyenda.
  Al pasar el cursor o con las flechas del teclado, una guía vertical señala el
  pesaje más cercano y su ficha muestra día, peso y tendencia.
-->
<script lang="ts">
  import type { Pesaje } from '#lib/core/ipc/index.ts';
  import { diaLegible, numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';

  let {
    serie,
    meta,
    etiqueta,
    textoMeta,
    textoTendencia
  }: {
    serie: readonly Pesaje[];
    meta: number | null;
    etiqueta: string;
    textoMeta: string;
    textoTendencia: string;
  } = $props();

  /** Un píxel es un píxel: el dibujo usa todo el ancho y las letras no cambian de tamaño. */
  let medido = $state(640);
  const ANCHO = $derived(Math.max(280, medido));
  const ALTO = $derived(ANCHO < 560 ? 220 : 280);
  const IZQ = 44;
  const DER = 16;
  const ARRIBA = 14;
  const ABAJO = 26;
  let activo = $state<number | null>(null);

  const escala = $derived.by(() => {
    const valores = serie.flatMap((p) => [p.pesoKg, p.tendenciaKg]);
    if (meta !== null && meta > 0) valores.push(meta);
    const lo = Math.floor(Math.min(...valores) - 0.5);
    const hi = Math.ceil(Math.max(...valores) + 0.5);
    const paso = Math.max(1, Math.ceil((hi - lo) / 4));
    const marcas: number[] = [];
    for (let v = lo; v <= hi + 0.001; v += paso) marcas.push(v);
    const tope = marcas.at(-1) ?? hi;
    return { lo, hi: Math.max(tope, lo + 1), marcas };
  });
  const tiempo = (dia: string) => new Date(`${dia}T12:00:00`).getTime();
  const inicio = $derived(tiempo(serie[0]?.dia ?? '1970-01-01'));
  const fin = $derived(tiempo(serie.at(-1)?.dia ?? '1970-01-02'));
  const x = (dia: string) =>
    IZQ + ((tiempo(dia) - inicio) / Math.max(1, fin - inicio)) * (ANCHO - IZQ - DER);
  const y = (kg: number) =>
    ARRIBA + (1 - (kg - escala.lo) / (escala.hi - escala.lo)) * (ALTO - ARRIBA - ABAJO);
  const tendencia = $derived(
    serie.map((p) => `${x(p.dia).toFixed(1)},${y(p.tendenciaKg).toFixed(1)}`).join(' ')
  );
  const punto = $derived(activo === null ? null : (serie[activo] ?? null));

  function cercano(evento: PointerEvent) {
    const caja = (evento.currentTarget as HTMLElement).getBoundingClientRect();
    const px = ((evento.clientX - caja.left) / caja.width) * ANCHO;
    let mejor = 0;
    let distancia = Infinity;
    serie.forEach((p, i) => {
      const d = Math.abs(x(p.dia) - px);
      if (d < distancia) {
        distancia = d;
        mejor = i;
      }
    });
    activo = mejor;
  }
  function teclado(e: KeyboardEvent) {
    if (!serie.length) return;
    const ultimo = serie.length - 1;
    if (e.key === 'ArrowLeft') activo = Math.max(0, (activo ?? ultimo + 1) - 1);
    else if (e.key === 'ArrowRight') activo = Math.min(ultimo, (activo ?? -1) + 1);
    else if (e.key === 'Home') activo = 0;
    else if (e.key === 'End') activo = ultimo;
    else if (e.key === 'Escape') activo = null;
    else return;
    e.preventDefault();
  }
</script>

<!-- Un deslizador sobre los pesajes: las flechas recorren la serie punto a punto. -->
<div
  class="grafica-peso"
  bind:clientWidth={medido}
  role="slider"
  tabindex="0"
  aria-label={etiqueta}
  aria-valuemin={0}
  aria-valuemax={Math.max(0, serie.length - 1)}
  aria-valuenow={activo ?? Math.max(0, serie.length - 1)}
  aria-valuetext={punto
    ? `${punto.dia} · ${numero(punto.pesoKg, 1)} ${textos.unidades.kg}`
    : undefined}
  onpointermove={cercano}
  onpointerleave={() => (activo = null)}
  onkeydown={teclado}
  onblur={() => (activo = null)}
>
  <svg viewBox={`0 0 ${ANCHO} ${ALTO}`} aria-hidden="true">
    {#each escala.marcas as m (m)}
      <line class="rejilla" x1={IZQ} x2={ANCHO - DER} y1={y(m)} y2={y(m)} />
      <text class="marca" x={IZQ - 8} y={y(m) + 4} text-anchor="end">{numero(m)}</text>
    {/each}
    {#if meta !== null && meta > 0}
      <line class="meta" x1={IZQ} x2={ANCHO - DER} y1={y(meta)} y2={y(meta)} />
      <text class="texto-meta" x={ANCHO - DER} y={y(meta) - 6} text-anchor="end"
        >{textoMeta} · {numero(meta, 1)} {textos.unidades.kg}</text
      >
    {/if}
    <polyline class="tendencia" points={tendencia} />
    {#each serie as p, i (p.id)}
      <circle class="pesaje" class:activo={i === activo} cx={x(p.dia)} cy={y(p.pesoKg)} r="4" />
    {/each}
    {#if punto}
      <line class="guia" x1={x(punto.dia)} x2={x(punto.dia)} y1={ARRIBA} y2={ALTO - ABAJO} />
    {/if}
    <text class="marca" x={IZQ} y={ALTO - 6}>{serie[0] ? diaLegible(serie[0].dia) : ''}</text>
    <text class="marca" x={ANCHO - DER} y={ALTO - 6} text-anchor="end"
      >{diaLegible(serie.at(-1)?.dia ?? '')}</text
    >
  </svg>
  {#if punto}
    <div
      class="ficha"
      role="status"
      style:left={`${(x(punto.dia) / ANCHO) * 100}%`}
      style:top={`${(y(punto.pesoKg) / ALTO) * 100}%`}
      class:a-la-izquierda={x(punto.dia) > ANCHO * 0.7}
    >
      <span class="dia tabular">{diaLegible(punto.dia)}</span>
      <strong class="tabular">{numero(punto.pesoKg, 1)} {textos.unidades.kg}</strong>
      <span class="tabular">{textoTendencia} {numero(punto.tendenciaKg, 1)}</span>
    </div>
  {/if}
</div>

<style>
  .grafica-peso {
    position: relative;
  }
  svg {
    display: block;
    width: 100%;
    height: auto;
    border-radius: var(--sc-radio-md);
    cursor: crosshair;
  }
  .grafica-peso:focus-visible {
    border-radius: var(--sc-radio-md);
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
  .rejilla {
    stroke: var(--m3c-outline-variant);
    stroke-width: 1;
    opacity: 0.6;
  }
  .marca,
  .texto-meta {
    fill: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-variant-numeric: tabular-nums;
  }
  .texto-meta {
    font-weight: 600;
  }
  .meta {
    stroke: var(--m3c-on-surface-variant);
    stroke-width: 1.5;
    stroke-dasharray: 5 5;
  }
  .tendencia {
    fill: none;
    stroke: var(--m3c-primary);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .pesaje {
    fill: var(--m3c-primary);
    stroke: var(--m3c-surface-container-high);
    stroke-width: 2;
    opacity: 0.55;
  }
  .pesaje.activo {
    opacity: 1;
    r: 6;
  }
  .guia {
    stroke: var(--m3c-on-surface-variant);
    stroke-width: 1;
  }
  .ficha {
    position: absolute;
    translate: 0.75rem -50%;
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-inverse-surface);
    color: var(--m3c-inverse-on-surface);
    font-size: var(--sc-texto-xs);
    pointer-events: none;
    white-space: nowrap;
    box-shadow: 0 2px 8px color-mix(in srgb, var(--m3c-shadow) 22%, transparent);
  }
  .ficha.a-la-izquierda {
    translate: calc(-100% - 0.75rem) -50%;
  }
  .ficha strong {
    font-size: var(--sc-texto-sm);
  }
  .dia {
    opacity: 0.8;
  }
</style>
