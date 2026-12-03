<!--
  Tarjeta de métrica o dato sin portada (para NB Capital, NB SelfCare, NB Vault, NB Hub).
  Complementa la línea base de NB Sound cuando la pantalla muestra cifras, saldos o estado
  en lugar de carátulas cuadradas.

  Reglas:
  - Separación por tono (`surface-container` sobre `surface-container-low`), SIN bordes gruesos en reposo.
  - Cifras con `font-variant-numeric: tabular-nums`.
  - Barra proporcional o delta semántico opcionales.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    etiqueta: string;
    valor: string;
    unidad?: string;
    subtitulo?: string;
    delta?: string;
    tendencia?: 'positiva' | 'negativa' | 'neutra';
    progreso?: number; // 0..1 opcional
    destacada?: boolean;
    icono?: Snippet;
    href?: string;
    onClick?: () => void;
  }

  let {
    etiqueta,
    valor,
    unidad,
    subtitulo,
    delta,
    tendencia = 'neutra',
    progreso,
    destacada = false,
    icono,
    href,
    onClick
  }: Props = $props();

  const progresoAcotado = $derived(
    progreso !== undefined ? Math.max(0, Math.min(1, progreso)) * 100 : null
  );
</script>

{#snippet contenido()}
  <div class="cabecera">
    <span class="etiqueta">{etiqueta}</span>
    {#if icono}
      <span class="icono" aria-hidden="true">{@render icono()}</span>
    {/if}
  </div>

  <div class="cifra-fila">
    <strong class="valor">{valor}</strong>
    {#if unidad}<span class="unidad">{unidad}</span>{/if}
    {#if delta}
      <span class="delta" data-tendencia={tendencia}>{delta}</span>
    {/if}
  </div>

  {#if progresoAcotado !== null}
    <div class="pista" aria-hidden="true">
      <div class="relleno" style:width={`${progresoAcotado}%`}></div>
    </div>
  {/if}

  {#if subtitulo}
    <p class="sub">{subtitulo}</p>
  {/if}
{/snippet}

{#if href}
  <a class="tarjeta" class:destacada class:interactiva={true} {href}>
    {@render contenido()}
  </a>
{:else if onClick}
  <button type="button" class="tarjeta" class:destacada class:interactiva={true} onclick={onClick}>
    {@render contenido()}
  </button>
{:else}
  <article class="tarjeta" class:destacada>
    {@render contenido()}
  </article>
{/if}

<style>
  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-espacio-2);
    width: 100%;
    padding: var(--nb-espacio-4);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    box-shadow: var(--nb-sombra-tarjeta);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    text-decoration: none;
    transition: background-color var(--nb-duracion-corta) var(--nb-curva);
  }

  .tarjeta.destacada {
    padding: var(--nb-espacio-5);
    border-radius: var(--nb-radio-hero);
    background: linear-gradient(
      135deg,
      var(--m3c-surface-container) 0%,
      color-mix(in srgb, var(--m3c-surface-container-high) 70%, var(--m3c-primary-container) 30%)
        100%
    );
  }

  .tarjeta.interactiva {
    cursor: pointer;
  }

  .tarjeta.interactiva:hover {
    background: var(--m3c-surface-container-high);
  }

  .cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-espacio-2);
  }

  .etiqueta {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-texto-xs);
    font-weight: 700;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .icono {
    display: inline-flex;
    color: var(--m3c-primary);
  }

  .cifra-fila {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--nb-espacio-2);
  }

  .valor {
    font-size: var(--nb-texto-2xl);
    font-weight: 800;
    line-height: 1.05;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }

  .tarjeta.destacada .valor {
    font-size: var(--nb-texto-3xl);
  }

  .unidad {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-texto-sm);
    font-weight: 600;
  }

  .delta {
    margin-left: auto;
    padding: 0.15rem var(--nb-espacio-2);
    border-radius: var(--nb-radio-pleno);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-texto-xs);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .delta[data-tendencia='positiva'] {
    background: color-mix(in srgb, var(--m3c-primary) 16%, transparent);
    color: var(--m3c-primary);
  }

  .delta[data-tendencia='negativa'] {
    background: color-mix(in srgb, var(--m3c-error) 16%, transparent);
    color: var(--m3c-error);
  }

  .pista {
    width: 100%;
    height: 0.375rem;
    border-radius: var(--nb-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-surface) 10%, transparent);
    overflow: hidden;
  }

  .relleno {
    height: 100%;
    border-radius: var(--nb-radio-pleno);
    background: var(--m3c-primary);
    transition: width var(--nb-duracion-media) var(--nb-curva);
  }

  .sub {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-texto-xs);
  }
</style>
