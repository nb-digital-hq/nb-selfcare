<!--
  Fila de lista limpia sin recuadro por fila (para movimientos en NB Capital,
  registros en NB SelfCare o documentos en NB Vault).
  Icono en disco tonal a la izquierda + título/subtítulo + cifra tabular a la derecha.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    titulo: string;
    subtitulo?: string;
    valor?: string;
    estadoValor?: 'positivo' | 'negativo' | 'neutro';
    metaDerecha?: string;
    icono?: Snippet;
    onClick?: () => void;
  }

  let {
    titulo,
    subtitulo,
    valor,
    estadoValor = 'neutro',
    metaDerecha,
    icono,
    onClick
  }: Props = $props();
</script>

{#snippet cuerpo()}
  {#if icono}
    <span class="insignia" aria-hidden="true">{@render icono()}</span>
  {/if}
  <span class="textos">
    <strong>{titulo}</strong>
    {#if subtitulo}<small>{subtitulo}</small>{/if}
  </span>
  {#if valor || metaDerecha}
    <span class="derecha">
      {#if valor}
        <strong class="valor" data-estado={estadoValor}>{valor}</strong>
      {/if}
      {#if metaDerecha}<small>{metaDerecha}</small>{/if}
    </span>
  {/if}
{/snippet}

{#if onClick}
  <button type="button" class="fila interactiva" onclick={onClick}>
    {@render cuerpo()}
  </button>
{:else}
  <div class="fila">
    {@render cuerpo()}
  </div>
{/if}

<style>
  .fila {
    display: flex;
    align-items: center;
    gap: var(--nb-espacio-3);
    width: 100%;
    min-height: 3.5rem;
    padding: var(--nb-espacio-2) var(--nb-espacio-3);
    border: none;
    border-radius: var(--nb-radio-md);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    transition: background-color var(--nb-duracion-corta) var(--nb-curva);
  }

  .fila.interactiva {
    cursor: pointer;
  }

  .fila.interactiva:hover {
    background: var(--m3c-surface-container);
  }

  .insignia {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 2.375rem;
    height: 2.375rem;
    border-radius: var(--nb-radio-pleno);
    background: color-mix(in srgb, var(--m3c-primary) 14%, transparent);
    color: var(--m3c-primary);
  }

  .textos {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    min-width: 0;
    flex: 1 1 auto;
  }

  .textos strong,
  .textos small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .textos strong {
    font-size: var(--nb-texto-sm);
    font-weight: 600;
  }

  .textos small,
  .derecha small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-texto-xs);
  }

  .derecha {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 0.125rem;
    flex-shrink: 0;
    text-align: right;
  }

  .valor {
    font-size: var(--nb-texto-sm);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .valor[data-estado='positivo'] {
    color: var(--m3c-primary);
  }

  .valor[data-estado='negativo'] {
    color: var(--m3c-error);
  }
</style>
