<!--
  @component
  Un paisaje que respira. Cada capa es un dibujo fijo que solo se traslada: el motor
  gráfico mueve texturas y no vuelve a pintar nada, así que va suave a pantalla completa.
-->
<script lang="ts">
  import { capasDe, type ClavePaisaje, ESTRELLAS, LIENZO } from '#lib/core/sesiones/paisajes.ts';
  let {
    clave,
    aire = 0.5,
    tiempo = 0,
    quieto = false
  }: {
    clave: ClavePaisaje;
    /** Los pulmones, de 0 a 1. */
    aire?: number;
    /** Segundos, para el vaivén lento. */
    tiempo?: number;
    quieto?: boolean;
  } = $props();
  const capas = $derived(capasDe(clave));
</script>

<div class="paisaje {clave}" aria-hidden="true">
  {#if clave === 'noche'}
    <svg class="estrellas" viewBox="0 0 1600 900" preserveAspectRatio="xMidYMin slice">
      {#each ESTRELLAS as e, i (i)}<circle
          cx={e.x}
          cy={e.y}
          r={e.r}
          opacity={0.35 + e.fase * 0.65}
        />{/each}
    </svg>
  {/if}
  <div
    class="astro"
    style:transform={`translate(-50%, ${-18 * (quieto ? 0.5 : aire)}%) scale(${0.92 + 0.16 * (quieto ? 0.5 : aire)})`}
  ></div>
  {#each capas as c, i (i)}
    <div
      class="capa c{i + 1}"
      style:transform={quieto
        ? undefined
        : `translate(${(Math.sin((tiempo / c.periodo) * Math.PI * 2) * c.deriva).toFixed(3)}%, ${(c.aire * aire).toFixed(3)}%)`}
    >
      <svg viewBox={`0 0 ${LIENZO.ancho} ${LIENZO.alto}`} preserveAspectRatio="none"
        ><path d={c.d} /></svg
      >
    </div>
  {/each}
  <div class="velo"></div>
</div>

<style>
  .paisaje {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: linear-gradient(var(--cielo-1), var(--cielo-2) 38%, var(--cielo-3) 66%);
  }
  .mar {
    --cielo-1: var(--sc-mar-cielo-1);
    --cielo-2: var(--sc-mar-cielo-2);
    --cielo-3: var(--sc-mar-cielo-3);
    --astro: var(--sc-mar-astro);
    --capa-1: var(--sc-mar-1);
    --capa-2: var(--sc-mar-2);
    --capa-3: var(--sc-mar-3);
    --capa-4: var(--sc-mar-4);
    --astro-y: 46%;
    --astro-x: 50%;
  }
  .bosque {
    --cielo-1: var(--sc-bosque-cielo-1);
    --cielo-2: var(--sc-bosque-cielo-2);
    --cielo-3: var(--sc-bosque-cielo-3);
    --astro: var(--sc-bosque-astro);
    --capa-1: var(--sc-bosque-1);
    --capa-2: var(--sc-bosque-2);
    --capa-3: var(--sc-bosque-3);
    --capa-4: var(--sc-bosque-4);
    --astro-y: 26%;
    --astro-x: 68%;
  }
  .noche {
    --cielo-1: var(--sc-noche-cielo-1);
    --cielo-2: var(--sc-noche-cielo-2);
    --cielo-3: var(--sc-noche-cielo-3);
    --astro: var(--sc-noche-astro);
    --capa-1: var(--sc-noche-1);
    --capa-2: var(--sc-noche-2);
    --capa-3: var(--sc-noche-3);
    --capa-4: var(--sc-noche-4);
    --astro-y: 16%;
    --astro-x: 72%;
  }
  .montana {
    --cielo-1: var(--sc-montana-cielo-1);
    --cielo-2: var(--sc-montana-cielo-2);
    --cielo-3: var(--sc-montana-cielo-3);
    --astro: var(--sc-montana-astro);
    --capa-1: var(--sc-montana-1);
    --capa-2: var(--sc-montana-2);
    --capa-3: var(--sc-montana-3);
    --capa-4: var(--sc-montana-4);
    --astro-y: 24%;
    --astro-x: 32%;
  }
  .estrellas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    fill: var(--astro);
  }
  .astro {
    position: absolute;
    top: var(--astro-y);
    left: var(--astro-x);
    width: 26vmin;
    max-width: 40%;
    aspect-ratio: 1;
    border-radius: 50%;
    background: radial-gradient(
      var(--astro) 0 32%,
      color-mix(in srgb, var(--astro) 38%, transparent) 33%,
      transparent 70%
    );
    will-change: transform;
  }
  .capa {
    position: absolute;
    inset: 0 -6% -8%;
    will-change: transform;
  }
  .capa svg {
    display: block;
    width: 100%;
    height: 100%;
  }
  .c1 {
    fill: var(--capa-1);
  }
  .c2 {
    fill: var(--capa-2);
  }
  .c3 {
    fill: var(--capa-3);
  }
  .c4 {
    fill: var(--capa-4);
  }
  /* Oscurece un poco el centro: el texto blanco se lee sobre cualquier escena. */
  .velo {
    position: absolute;
    inset: 0;
    background: radial-gradient(closest-side, var(--sc-escena-velo), transparent);
  }
</style>
