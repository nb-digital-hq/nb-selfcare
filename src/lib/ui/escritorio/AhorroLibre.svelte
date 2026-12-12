<!--
  @component
  Los beneficios acumulados de un contador de «Libre»: dinero, unidades y tiempo
  que no se gastaron desde el inicio de la racha.
-->
<script lang="ts">
  import type { Contador } from '#lib/core/ipc/index.ts';
  import { ahorro } from '#lib/core/ahorro.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';

  let { contador }: { contador: Contador } = $props();
  const a = $derived(ahorro(contador));
</script>

{#if a.dinero !== null || a.unidades !== null || a.minutos !== null}
  <div class="ahorro">
    {#if a.dinero !== null}<div>
        <small>{t.libre.dinero}</small><strong class="tabular">{numero(a.dinero, 2)}</strong>
      </div>{/if}
    {#if a.unidades !== null}<div>
        <small>{t.libre.unidades}</small><strong class="tabular">{numero(a.unidades)}</strong>
      </div>{/if}
    {#if a.minutos !== null}<div>
        <small>{t.libre.tiempo}</small><strong class="tabular"
          >{t.libre.horas(numero(a.minutos / 60, 1))}</strong
        >
      </div>{/if}
  </div>
{/if}

<style>
  .ahorro {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(8rem, 1fr));
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-3) 0;
  }
  .ahorro div {
    display: flex;
    flex-direction: column;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: color-mix(in srgb, var(--m3c-primary) 10%, var(--m3c-surface-container-high));
  }
  small {
    color: var(--m3c-on-surface-variant);
  }
  strong {
    font-size: var(--sc-texto-lg);
  }
</style>
