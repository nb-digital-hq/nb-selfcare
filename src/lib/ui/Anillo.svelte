<script lang="ts">
  import { numero } from '#lib/core/dia.ts';
  let {
    valor,
    maximo = 100,
    etiqueta,
    unidad = '',
    texto,
    animar = true,
    tono = 'primario'
  }: {
    valor: number;
    maximo?: number;
    etiqueta: string;
    unidad?: string;
    texto?: string;
    animar?: boolean;
    tono?: 'primario' | 'ok' | 'aviso' | 'alerta' | 'info' | 'ayuno';
  } = $props();
  const contenido = $derived(texto ?? numero(valor));
  const proporcion = $derived(Math.min(1, Math.max(0, valor / Math.max(1, maximo))));
</script>

<div
  class="anillo"
  data-tono={tono}
  class:sinAnimacion={!animar}
  role="progressbar"
  aria-label={etiqueta}
  aria-valuemin="0"
  aria-valuemax={Math.max(1, maximo)}
  aria-valuenow={Math.min(Math.max(1, maximo), Math.max(0, valor))}
  aria-valuetext={`${contenido} ${unidad}`}
>
  <svg viewBox="0 0 120 120" aria-hidden="true"
    ><circle class="pista" cx="60" cy="60" r="51" /><circle
      class="avance"
      cx="60"
      cy="60"
      r="51"
      pathLength="100"
      stroke-dasharray="100"
      stroke-dashoffset={100 - proporcion * 100}
    /></svg
  >
  <!-- Un valor de cinco o más caracteres («1,209», «14:30:01») reduce la cifra para no
       salirse del anillo; el tamaño sigue la escala, así que el ajuste de letra sigue valiendo. -->
  <div class:largo={contenido.length >= 5}>
    <strong>{contenido}</strong>{#if unidad}<span>{unidad}</span>{/if}
  </div>
</div>

<style>
  .anillo {
    position: relative;
    width: var(--anillo-tamano, 9rem);
    aspect-ratio: 1;
    flex-shrink: 0;
    color: var(--m3c-primary);
  }
  .anillo[data-tono='ok'] {
    color: var(--sc-ok);
  }
  .anillo[data-tono='aviso'] {
    color: var(--sc-aviso);
  }
  .anillo[data-tono='alerta'] {
    color: var(--sc-alerta);
  }
  .anillo[data-tono='info'] {
    color: var(--sc-info);
  }
  .anillo[data-tono='ayuno'] {
    color: var(--sc-ayuno);
  }
  svg {
    display: block;
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 9;
  }
  /* La pista se ve siempre, también con el valor a cero y sobre tarjetas elevadas. */
  .pista {
    stroke: color-mix(in srgb, var(--m3c-on-surface) 12%, transparent);
  }
  .avance {
    stroke: currentColor;
    stroke-linecap: round;
    transition: stroke-dashoffset var(--sc-duracion-media) var(--sc-curva);
  }
  .anillo > div {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: var(--m3c-on-surface);
  }
  strong {
    font-size: var(--anillo-texto, var(--sc-texto-2xl));
    font-weight: 650;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums;
  }
  .largo strong {
    font-size: calc(var(--anillo-texto, var(--sc-texto-2xl)) * 0.78);
  }
  span {
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
  .sinAnimacion .avance {
    transition: none;
  }
</style>
