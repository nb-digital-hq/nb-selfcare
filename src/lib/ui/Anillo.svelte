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
  <!-- La cifra se encoge según cuántos caracteres tiene y el tamaño real del anillo:
       «1209» en un anillo de 6 rem se salía por los lados con la regla anterior, que solo
       reducía desde cinco caracteres. Sin pasar nunca del tamaño de la escala. -->
  <div style:--cifras={Math.max(3, contenido.length)}>
    <strong>{contenido}</strong>{#if unidad}<span>{unidad}</span>{/if}
  </div>
</div>

<style>
  .anillo {
    position: relative;
    container-type: inline-size;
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
    /* Cabe en el 62 % del diámetro, dentro del trazo: cada cifra tabular ocupa unos 0,6 em. */
    font-size: min(var(--anillo-texto, var(--sc-texto-2xl)), calc(103cqi / var(--cifras)));
    font-weight: 650;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums;
  }
  span {
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
  .sinAnimacion .avance {
    transition: none;
  }
</style>
