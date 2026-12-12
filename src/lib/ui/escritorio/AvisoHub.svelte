<!--
  @component
  Ocupa el sitio de un control que pasó a NB Hub: dice quién lo gestiona y lleva a
  la sección NB Hub de Ajustes, como en NB Sound.
-->
<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';

  let { descripcion, onabrir }: { descripcion: string; onabrir: () => void } = $props();
</script>

<section class="aviso-hub" aria-label={t.hub.gestionadoTitulo}>
  <Icon nombre="tablero" tamano={20} />
  <div>
    <strong>{t.hub.gestionadoTitulo}</strong>
    <p>{descripcion}</p>
    <Boton type="button" variante="contorno" onclick={onabrir}>{t.hub.abrirHub}</Boton>
  </div>
</section>

<style>
  .aviso-hub {
    display: flex;
    align-items: flex-start;
    gap: var(--sc-espacio-4);
    padding: var(--sc-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
    color: var(--m3c-on-surface);
  }
  div {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sc-espacio-2);
  }
  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    line-height: 1.5;
  }
</style>
