<!--
  @component
  El final de una sesión: qué se hizo y qué se guardó. Sin rachas ni comparaciones.
-->
<script lang="ts">
  import Icon from '#lib/ui/Icon.svelte';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  let { resumen, nota = t.sesion.guardada }: { resumen: string; nota?: string } = $props();
</script>

<div class="hecha" role="status">
  <span class="sello"><Icon nombre="comprobado" tamano={44} /></span>
  <p class="titulo">{t.sesion.hecho}</p>
  <p>{resumen}</p>
  <p class="nota">{nota}</p>
</div>

<style>
  .hecha {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .sello {
    display: grid;
    place-items: center;
    width: 6rem;
    height: 6rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  p {
    margin: 0;
  }
  .titulo {
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
  }
  .nota {
    opacity: 0.8;
  }
</style>
