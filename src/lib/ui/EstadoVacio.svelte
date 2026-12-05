<script lang="ts">
  import Icon from './Icon.svelte';
  import type { NombreDeIcono } from './iconos';
  let {
    titulo,
    texto,
    icono = 'lista'
  }: { titulo: string; texto?: string; icono?: NombreDeIcono } = $props();
</script>

<div class="vacio">
  <span class="icono"><Icon nombre={icono} tamano={30} /></span><strong>{titulo}</strong
  >{#if texto}<p>
      {texto}
    </p>{/if}
</div>

<style>
  .vacio {
    display: grid;
    justify-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-5) var(--sc-espacio-4);
    text-align: center;
    color: var(--m3c-on-surface-variant);
  }
  .icono {
    display: grid;
    place-items: center;
    width: 4rem;
    height: 4rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-primary) 14%, transparent);
    color: var(--m3c-primary);
  }
  .vacio strong {
    color: var(--m3c-on-surface);
  }
  .vacio p {
    margin: 0;
    max-width: 36rem;
  }
</style>
