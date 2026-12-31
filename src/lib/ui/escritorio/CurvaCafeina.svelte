<!--
  @component
  La curva de cafeína de hoy: una sola serie (línea de 2 px en el acento), la
  hora límite y la de dormir como referencias verticales, y lo tolerable al
  dormir como línea discontinua. Al pasar el ratón se ve la hora y los mg; la
  tabla oculta da lo mismo a los lectores de pantalla.
-->
<script lang="ts">
  import type { PuntoCafeina } from '#lib/core/ipc/escritorio.ts';
  import { hora, numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';

  let {
    puntos,
    dormir,
    limite,
    tolerable,
    etiqueta,
    textoDormir,
    textoLimite
  }: {
    puntos: readonly PuntoCafeina[];
    dormir: number;
    limite: number;
    tolerable: number;
    etiqueta: string;
    textoDormir: string;
    textoLimite: string;
  } = $props();

  /** Un píxel es un píxel: al ensanchar crece la curva, no las letras. */
  let medido = $state(480);
  const W = $derived(Math.max(280, medido));
  const H = 230;
  const M = { izq: 40, der: 16, arr: 12, aba: 48 };
  const x0 = $derived(puntos[0]?.minuto ?? 360);
  const x1 = $derived(puntos.at(-1)?.minuto ?? 1500);
  const maxY = $derived(Math.max(tolerable * 2, ...puntos.map((p) => p.mg)) * 1.1);
  const x = (m: number) => M.izq + ((m - x0) / Math.max(1, x1 - x0)) * (W - M.izq - M.der);
  const y = (mg: number) => H - M.aba - (mg / maxY) * (H - M.arr - M.aba);
  const linea = $derived(
    puntos.map((p, i) => `${i ? 'L' : 'M'}${x(p.minuto)} ${y(p.mg)}`).join('')
  );
  const horaDe = (m: number) => hora(((m % 1440) + 1440) % 1440);
  let activo = $state<PuntoCafeina | null>(null);

  /** Con el teclado, las flechas recorren la curva punto a punto. */
  function teclado(e: KeyboardEvent) {
    const paso = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!paso || puntos.length === 0) return;
    e.preventDefault();
    const i = activo ? puntos.indexOf(activo) : -1;
    activo = puntos[Math.max(0, Math.min(puntos.length - 1, i + paso))] ?? null;
  }
  function mover(e: PointerEvent) {
    const caja = (e.currentTarget as SVGElement).getBoundingClientRect();
    const px = ((e.clientX - caja.left) / caja.width) * W;
    activo = puntos.reduce<PuntoCafeina | null>(
      (mejor, p) =>
        !mejor || Math.abs(x(p.minuto) - px) < Math.abs(x(mejor.minuto) - px) ? p : mejor,
      null
    );
  }
</script>

<figure class="curva" bind:clientWidth={medido}>
  <!-- Las flechas recorren la curva: el gráfico es navegable con teclado. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <svg
    viewBox={`0 0 ${W} ${H}`}
    role="img"
    aria-label={etiqueta}
    tabindex="0"
    onkeydown={teclado}
    onblur={() => (activo = null)}
    onpointermove={mover}
    onpointerleave={() => (activo = null)}
  >
    {#each [0, maxY / 2] as v (v)}
      <line class="rejilla" x1={M.izq} x2={W - M.der} y1={y(v)} y2={y(v)} />
      <text class="eje" x={M.izq - 8} y={y(v) + 4} text-anchor="end">{numero(v)}</text>
    {/each}
    <line class="tolerable" x1={M.izq} x2={W - M.der} y1={y(tolerable)} y2={y(tolerable)} />
    {#each [{ m: limite, t: textoLimite }, { m: dormir, t: textoDormir }] as r (r.t)}
      {#if r.m >= x0 && r.m <= x1}
        <line class="referencia" x1={x(r.m)} x2={x(r.m)} y1={M.arr} y2={H - M.aba} />
        <text
          class="eje"
          x={x(r.m)}
          y={r.m === dormir && limite >= x0 && Math.abs(x(dormir) - x(limite)) < 110
            ? H - 8
            : H - 28}
          text-anchor="middle">{r.t}</text
        >
      {/if}
    {/each}
    <path class="serie" d={linea} />
    {#if activo}
      <line
        class="referencia"
        x1={x(activo.minuto)}
        x2={x(activo.minuto)}
        y1={M.arr}
        y2={H - M.aba}
      />
      <circle class="punto" cx={x(activo.minuto)} cy={y(activo.mg)} r="4" />
    {/if}
  </svg>
  <table class="sc-solo-lectores">
    <tbody>
      {#each puntos.filter((_, i) => i % 2 === 0) as p (p.minuto)}
        <tr><td>{horaDe(p.minuto)}</td><td>{numero(p.mg)}</td></tr>
      {/each}
    </tbody>
  </table>
  <figcaption class="tooltip tabular" class:oculto={!activo}>
    {#if activo}
      {horaDe(activo.minuto)} · {numero(activo.mg)}
      {textos.unidades.mg}
    {/if}
  </figcaption>
</figure>

<style>
  .curva {
    position: relative;
    margin: var(--sc-espacio-3) 0 0;
  }
  svg {
    width: 100%;
    height: auto;
    display: block;
  }
  .rejilla {
    stroke: color-mix(in srgb, var(--m3c-outline-variant) 50%, transparent);
    stroke-width: 1;
  }
  .eje {
    fill: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .tolerable {
    stroke: var(--m3c-on-surface-variant);
    stroke-dasharray: 3 3;
    stroke-width: 1;
  }
  .referencia {
    stroke: var(--m3c-outline);
    stroke-width: 1;
  }
  .serie {
    fill: none;
    stroke: var(--m3c-primary);
    stroke-width: 2;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .punto {
    fill: var(--m3c-primary);
    stroke: var(--m3c-surface-container-high);
    stroke-width: 2;
  }
  .tooltip.oculto {
    visibility: hidden;
  }
  .tooltip {
    min-height: 1lh;
    box-sizing: content-box;
    font-size: var(--sc-texto-sm);
    width: fit-content;
    margin-left: auto;
    padding: var(--sc-espacio-1) var(--sc-espacio-2);
    border-radius: var(--sc-radio-sm);
    background: var(--m3c-inverse-surface);
    color: var(--m3c-inverse-on-surface);
  }
</style>
