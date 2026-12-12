<!--
  @component
  Una métrica compacta del arquetipo de datos de la suite: separación por tono,
  sin borde, cifra tabular y una pista de progreso fina hacia la meta.
-->
<script lang="ts">
  import { numero } from '#lib/core/dia.ts';
  let {
    titulo,
    valor,
    meta,
    unidad = '',
    textoMeta,
    tono = 'primario'
  }: {
    titulo: string;
    valor: number | null;
    meta?: number;
    unidad?: string;
    /** Sustituye la línea de la meta cuando la cifra sola no se entiende. */
    textoMeta?: string;
    tono?:
      | 'primario'
      | 'ok'
      | 'aviso'
      | 'alerta'
      | 'info'
      | 'ayuno'
      | 'proteina'
      | 'carbo'
      | 'grasa'
      | 'agua';
  } = $props();
  const proporcion = $derived(
    meta !== undefined && meta > 0 ? Math.max(0, Math.min(1, (valor ?? 0) / meta)) * 100 : null
  );
</script>

<div class="metrica tarjeta-dato" data-tono={tono}>
  <span class="etiqueta">{titulo}</span>
  <div class="cifra-fila">
    <strong>{numero(valor, 1)}</strong>{#if unidad}<small>{unidad}</small>{/if}
  </div>
  {#if proporcion !== null && meta !== undefined}
    <div
      class="pista"
      role="progressbar"
      aria-label={titulo}
      aria-valuemin="0"
      aria-valuemax={Math.round(meta)}
      aria-valuenow={Math.round(valor ?? 0)}
    >
      <div class="relleno" style:width={`${proporcion}%`}></div>
    </div>
    <small class="meta">{textoMeta ?? `${numero(meta)} ${unidad}`.trim()}</small>
  {/if}
</div>

<style>
  .metrica {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    min-width: 0;
  }
  .etiqueta {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-weight: 700;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }
  .cifra-fila {
    display: flex;
    align-items: baseline;
    gap: var(--sc-espacio-2);
  }
  strong {
    font-size: var(--sc-texto-xl);
    font-weight: 750;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-weight: 600;
  }
  .pista {
    width: 100%;
    height: 0.375rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-surface) 10%, transparent);
    overflow: hidden;
  }
  .relleno {
    height: 100%;
    border-radius: var(--sc-radio-pleno);
    background: var(--metrica-acento, var(--m3c-primary));
  }
  .metrica[data-tono='ok'] {
    --metrica-acento: var(--sc-ok);
  }
  .metrica[data-tono='aviso'] {
    --metrica-acento: var(--sc-aviso);
  }
  .metrica[data-tono='alerta'] {
    --metrica-acento: var(--sc-alerta);
  }
  .metrica[data-tono='info'] {
    --metrica-acento: var(--sc-info);
  }
  .metrica[data-tono='ayuno'] {
    --metrica-acento: var(--sc-ayuno);
  }
  .metrica[data-tono='proteina'] {
    --metrica-acento: var(--sc-proteina);
  }
  .metrica[data-tono='carbo'] {
    --metrica-acento: var(--sc-carbo);
  }
  .metrica[data-tono='grasa'] {
    --metrica-acento: var(--sc-grasa);
  }
  .metrica[data-tono='agua'] {
    --metrica-acento: var(--sc-agua);
  }
  .meta {
    font-variant-numeric: tabular-nums;
  }
</style>
