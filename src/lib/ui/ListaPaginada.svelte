<script lang="ts" generics="T">
  import type { Snippet } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { calcularPagina } from './paginacion';
  import Boton from './Boton.svelte';

  let {
    elementos,
    contenido,
    limite = 5,
    indice = $bindable(0)
  }: {
    elementos: readonly T[];
    contenido: Snippet<[readonly T[]]>;
    limite?: number;
    indice?: number;
  } = $props();
  /** Una o dos filas de más caben en la misma página: no merecen una página propia. */
  const tope = $derived(elementos.length <= limite + 2 ? limite + 2 : limite);
  const corte = $derived(calcularPagina(elementos.length, tope, indice));
  const { pagina, ultima, inicio, fin } = $derived(corte);
  $effect(() => {
    if (indice !== pagina) indice = pagina;
  });
</script>

{@render contenido(elementos.slice(inicio, fin))}
{#if ultima > 0}
  <div class="acciones">
    <Boton
      icono="izquierda"
      etiqueta={textos.ui.paginaAnterior}
      disabled={pagina === 0}
      onclick={() => (indice = pagina - 1)}
    />
    <span aria-live="polite">{pagina + 1} / {ultima + 1}</span>
    <Boton
      icono="derecha"
      etiqueta={textos.ui.paginaSiguiente}
      disabled={pagina === ultima}
      onclick={() => (indice = pagina + 1)}
    />
  </div>
{/if}
