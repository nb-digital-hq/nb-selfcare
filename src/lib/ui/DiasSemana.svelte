<script lang="ts">
  import { textos } from '#lib/i18n/index.ts';
  let { valor = $bindable(127), onchange }: { valor?: number; onchange?: (valor: number) => void } =
    $props();
</script>

<fieldset class="dias">
  <legend>{textos.ui.dias}</legend>{#each Object.entries(textos.dias) as [dia, nombre]}<label
      ><input
        type="checkbox"
        checked={Boolean(valor & (1 << Number(dia)))}
        onchange={(e) => {
          valor = e.currentTarget.checked
            ? valor | (1 << Number(dia))
            : valor & ~(1 << Number(dia));
          onchange?.(valor);
        }}
      />{nombre}</label
    >{/each}
</fieldset>

<style>
  .dias {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-3);
    /* Sin los márgenes de fábrica de `fieldset` y `legend`, que lo desplazaban respecto
       a los rótulos de al lado; el rótulo con el mismo tamaño que un `label`. */
    margin: 0;
    border: 0;
    padding: 0;
  }
  .dias legend {
    margin-bottom: var(--sc-espacio-2);
    padding: 0;
    font-size: var(--sc-texto-sm);
  }
  .dias label {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-1);
  }
</style>
