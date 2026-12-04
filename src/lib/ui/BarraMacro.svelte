<!--
  @component
  Barra proporcional de macronutriente o recurso con color semántico diferenciado.
-->
<script lang="ts">
  import { numero } from '#lib/core/dia.ts';

  let {
    titulo,
    valor,
    meta,
    unidad = '',
    tono = 'primario'
  }: {
    titulo: string;
    valor: number;
    meta?: number | null;
    unidad?: string;
    tono?:
      | 'primario'
      | 'proteina'
      | 'carbo'
      | 'grasa'
      | 'agua'
      | 'ok'
      | 'aviso'
      | 'alerta'
      | 'ayuno'
      | 'info';
  } = $props();

  const maximo = $derived(meta && meta > 0 ? meta : 1);
  const porcentaje = $derived(Math.max(0, Math.min(100, (valor / maximo) * 100)));
</script>

<div class="macro" data-tono={tono}>
  <div class="cabecera">
    <span class="nombre">{titulo}</span>
    <span class="cifras tabular">
      <strong>{numero(valor, 1)}</strong>{#if meta}{' '}<small>/ {numero(meta)} {unidad}</small
        >{:else if unidad}{' '}<small>{unidad}</small>{/if}
    </span>
  </div>
  <div
    class="pista"
    role="progressbar"
    aria-label={titulo}
    aria-valuemin="0"
    aria-valuemax={Math.round(maximo)}
    aria-valuenow={Math.round(Math.max(0, valor))}
  >
    <div class="relleno" style:width={`${porcentaje}%`}></div>
  </div>
</div>

<style>
  .macro {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    min-width: 0;
  }
  .cabecera {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--sc-espacio-2);
    font-size: var(--sc-texto-sm);
  }
  .nombre {
    color: var(--m3c-on-surface);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cifras {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .cifras small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .pista {
    width: 100%;
    height: 0.45rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-surface) 10%, transparent);
    overflow: hidden;
  }
  .relleno {
    height: 100%;
    border-radius: var(--sc-radio-pleno);
    background: var(--barra-color, var(--m3c-primary));
    transition: width var(--sc-duracion-media) var(--sc-curva);
  }
  .macro[data-tono='proteina'] {
    --barra-color: var(--sc-proteina);
  }
  .macro[data-tono='carbo'] {
    --barra-color: var(--sc-carbo);
  }
  .macro[data-tono='grasa'] {
    --barra-color: var(--sc-grasa);
  }
  .macro[data-tono='agua'] {
    --barra-color: var(--sc-agua);
  }
  .macro[data-tono='ok'] {
    --barra-color: var(--sc-ok);
  }
  .macro[data-tono='aviso'] {
    --barra-color: var(--sc-aviso);
  }
  .macro[data-tono='alerta'] {
    --barra-color: var(--sc-alerta);
  }
  .macro[data-tono='ayuno'] {
    --barra-color: var(--sc-ayuno);
  }
  .macro[data-tono='info'] {
    --barra-color: var(--sc-info);
  }
</style>
