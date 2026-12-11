<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon from './Icon.svelte';
  import type { NombreDeIcono } from './iconos';

  interface Props extends Omit<HTMLButtonAttributes, 'children'> {
    variante?: 'primario' | 'secundario' | 'contorno' | 'peligro' | 'texto';
    icono?: NombreDeIcono;
    etiqueta?: string;
    ocupado?: boolean;
    deshabilitado?: boolean;
    elemento?: HTMLButtonElement;
    children?: Snippet;
  }

  let {
    variante = 'contorno',
    icono,
    etiqueta,
    ocupado = false,
    deshabilitado = false,
    disabled = false,
    elemento = $bindable(),
    type = 'button',
    class: clase,
    children,
    ...atributos
  }: Props = $props();
</script>

<button
  {...atributos}
  bind:this={elemento}
  {type}
  class={[variante, clase, { 'solo-icono': icono && !children && !etiqueta }]}
  aria-label={atributos['aria-label'] ?? (children ? undefined : etiqueta)}
  aria-busy={ocupado || undefined}
  disabled={disabled || deshabilitado || ocupado}
>
  {#if icono}<Icon nombre={icono} tamano={18} />{/if}
  {#if children}{@render children()}{:else if etiqueta}<span>{etiqueta}</span>{/if}
</button>

<style>
  .solo-icono {
    width: 2.375rem;
    min-height: 2.375rem;
    padding: 0;
  }
  .texto {
    border: none;
    background: transparent;
  }
  .texto:hover:not(:disabled) {
    background: color-mix(in srgb, var(--m3c-on-surface) 7%, transparent);
  }
</style>
