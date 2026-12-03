<!--
  @component
  La foto de progreso de una entrada del diario. Se elige con el selector nativo
  (la ruta nunca pasa por la interfaz), se guarda copiada en la carpeta privada
  de la aplicación y se muestra como `data:` URL. No viaja al teléfono.
-->
<script lang="ts">
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';

  let { entrada, tiene }: { entrada: number; tiene: boolean } = $props();
  const acciones = new Acciones();
  let imagen = $state<string | null>(null);
</script>

<div class="foto">
  {#if imagen}
    <img src={imagen} alt={t.foto.alt} draggable="false" />
  {/if}
  <div class="acciones">
    {#if tiene}
      <button
        type="button"
        class="discreto"
        disabled={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            imagen = imagen ? null : await ipc.diarioFoto(entrada);
          }, false)}
        ><Icon nombre="foto" tamano={16} />{imagen ? t.foto.ocultar : t.foto.ver}</button
      >
      <button
        type="button"
        class="discreto"
        disabled={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            await ipc.diarioFotoQuitar(entrada);
            imagen = null;
          })}>{t.foto.quitar}</button
      >
    {:else}
      <button
        type="button"
        class="discreto"
        disabled={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(() => ipc.diarioFotoPoner(entrada, t.foto.elegir), false)}
        ><Icon nombre="foto" tamano={16} />{t.foto.anadir}</button
      >
    {/if}
  </div>
</div>

<style>
  .foto img {
    display: block;
    max-width: min(100%, 22rem);
    max-height: 18rem;
    margin: var(--sc-espacio-2) 0;
    border-radius: var(--sc-radio-md);
    object-fit: cover;
  }
  .discreto {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    min-height: 2rem;
    padding: 0 var(--sc-espacio-3);
    background: transparent;
    color: var(--m3c-primary);
    font-size: var(--sc-texto-xs);
  }
</style>
