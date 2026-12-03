<!--
  @component
  Control segmentado: una fila de opciones excluyentes en una sola píldora. Se usa
  donde un desplegable escondería algo que se compara de un vistazo (la escala de
  la interfaz, las raciones, el lenguaje de diseño). Cifras en `tabular-nums`.
-->
<script lang="ts" generics="T extends string | number">
  interface Opcion {
    valor: T;
    etiqueta: string;
  }
  let {
    opciones,
    valor,
    etiqueta,
    deshabilitado = false,
    onchange
  }: {
    opciones: readonly Opcion[];
    valor: T;
    etiqueta: string;
    deshabilitado?: boolean;
    onchange: (valor: T) => void;
  } = $props();

  function teclado(e: KeyboardEvent, indice: number) {
    const paso = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!paso) return;
    e.preventDefault();
    const siguiente = opciones[(indice + paso + opciones.length) % opciones.length];
    if (siguiente) onchange(siguiente.valor);
  }
</script>

<div class="segmentado" role="radiogroup" aria-label={etiqueta}>
  {#each opciones as opcion, indice (opcion.valor)}
    <button
      type="button"
      role="radio"
      aria-checked={opcion.valor === valor}
      tabindex={opcion.valor === valor ? 0 : -1}
      class:activo={opcion.valor === valor}
      disabled={deshabilitado}
      onclick={() => onchange(opcion.valor)}
      onkeydown={(e) => teclado(e, indice)}>{opcion.etiqueta}</button
    >
  {/each}
</div>

<style>
  .segmentado {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.125rem;
    padding: 0.1875rem;
    border-radius: var(--nb-radio-segmentado);
    background: var(--m3c-surface-container-high);
  }
  button {
    min-height: 2.125rem;
    padding: 0 var(--sc-espacio-4);
    border: none;
    white-space: nowrap;
    border-radius: var(--nb-radio-segmento);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  button:hover:not(:disabled) {
    border-color: transparent;
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
  }
  button.activo,
  button.activo:hover:not(:disabled) {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
</style>
