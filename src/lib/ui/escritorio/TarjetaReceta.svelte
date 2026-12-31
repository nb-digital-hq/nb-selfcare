<!--
  @component
  Una receta del catálogo como tarjeta tonal: su plato dibujado, nombre, tiempo, cifras por ración y,
  en el modo nevera, cuánto hay ya en casa y qué falta comprar.
-->
<script lang="ts">
  import type { RecetaCatalogo } from '#lib/core/ipc/escritorio.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Plato from '#lib/ui/experiencias/Plato.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  let {
    receta,
    nevera = false,
    onabrir
  }: { receta: RecetaCatalogo; nevera?: boolean; onabrir: () => void } = $props();
  // Cada momento del día con su icono y su tono, para reconocer la receta de un vistazo.
  const ICONO: Record<string, NombreDeIcono> = {
    breakfast: 'cocina',
    lunch: 'comida',
    dinner: 'nevera',
    snack: 'favorito'
  };
  // Proteína por ración frente a 40 g, una ración generosa: la barra da la idea sin leer cifras.
  const proteina = $derived(Math.min(100, (receta.proteina / 40) * 100));
</script>

<div class="receta" data-momento={receta.momento} data-receta={receta.id}>
  <Boton variante="secundario" class="tarjeta tarjeta-dato" onclick={onabrir}>
    <span class="cabecera">
      <span class="momento"
        ><span class="icono" aria-hidden="true"
          ><Icon nombre={ICONO[receta.momento] ?? 'comida'} tamano={16} /></span
        >{textos.comidas[receta.momento as keyof typeof textos.comidas]}</span
      >
      <span class="tiempo"
        ><Icon nombre="reloj" tamano={14} />{receta.minutos} {textos.unidades.min}</span
      >
    </span>
    <span class="plato"><Plato {receta} /></span>
    <strong class="nombre">{receta.nombre}</strong>
    <span class="cifras tabular"
      >{numero(receta.kcal)}
      {textos.unidades.kcal} · {numero(receta.proteina, 1)}
      {textos.unidades.g}
      {t.cocina.proteinaCorta}</span
    >
    <span class="barra-proteina" aria-hidden="true"><span style:width={`${proteina}%`}></span></span
    >
    {#if nevera}
      <span class="pista" aria-hidden="true"
        ><span class="relleno" style:width={`${receta.coincidencia}%`}></span></span
      >
      <span class="coincidencia"
        >{receta.faltan.length === 0
          ? t.cocina.tienesTodo
          : t.cocina.faltan(receta.coincidencia, receta.faltan.join(', '))}</span
      >
    {/if}
  </Boton>
</div>

<style>
  .receta {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  .receta :global(.tarjeta) {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    justify-content: flex-start;
    gap: var(--sc-espacio-2);
    width: 100%;
    height: 100%;
    min-height: 8rem;
    padding: var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    text-align: left;
    font-weight: 400;
  }
  .receta :global(.tarjeta:hover:not(:disabled)) {
    background: var(--m3c-surface-container-highest);
  }
  .cabecera {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .momento {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .icono {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--tono, var(--m3c-primary-container)) 50%, transparent);
    color: var(--m3c-on-surface-variant);
  }
  [data-momento='breakfast'] {
    --tono: var(--m3c-tertiary-container);
  }
  [data-momento='lunch'] {
    --tono: var(--m3c-primary-container);
  }
  [data-momento='dinner'] {
    --tono: color-mix(in srgb, var(--m3c-secondary) 45%, var(--m3c-surface-container-high));
  }
  .plato {
    align-self: center;
    width: 7.5rem;
    aspect-ratio: 1;
    margin-block: var(--sc-espacio-1);
  }
  .barra-proteina {
    height: 0.25rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-surface) 10%, transparent);
    overflow: hidden;
  }
  .barra-proteina span {
    display: block;
    height: 100%;
    background: var(--m3c-tertiary);
  }
  .tiempo {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    text-transform: none;
    letter-spacing: 0;
    white-space: nowrap;
    flex-shrink: 0;
  }
  .nombre {
    font-size: var(--sc-texto-md);
    font-weight: 650;
    line-height: 1.3;
  }
  .cifras {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .pista {
    height: 0.375rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-surface) 10%, transparent);
    overflow: hidden;
  }
  .relleno {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
  }
  .coincidencia {
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
</style>
