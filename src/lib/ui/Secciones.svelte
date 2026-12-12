<script lang="ts">
  let {
    clave,
    opciones,
    actual = $bindable(),
    etiqueta
  }: {
    clave: string;
    opciones: readonly { id: string; titulo: string }[];
    actual: string;
    etiqueta: string;
  } = $props();
  function teclado(e: KeyboardEvent, indice: number) {
    let siguiente = indice;
    if (e.key === 'ArrowRight') siguiente = (indice + 1) % opciones.length;
    else if (e.key === 'ArrowLeft') siguiente = (indice + opciones.length - 1) % opciones.length;
    else if (e.key === 'Home') siguiente = 0;
    else if (e.key === 'End') siguiente = opciones.length - 1;
    else return;
    e.preventDefault();
    const opcion = opciones[siguiente];
    if (!opcion) return;
    actual = opcion.id;
    // Se enfoca la opción elegida, no `actual`: cuando la pestaña vive en la dirección, el
    // valor enlazado no cambia hasta que termina la navegación y el foco se quedaba atrás.
    document.getElementById(`${clave}-${opcion.id}`)?.focus();
  }
</script>

<div class="secciones" role="tablist" aria-label={etiqueta}>
  {#each opciones as opcion, indice}<button
      id={`${clave}-${opcion.id}`}
      type="button"
      role="tab"
      aria-selected={actual === opcion.id}
      aria-controls={`${clave}-contenido`}
      tabindex={actual === opcion.id ? 0 : -1}
      class="tab-seccion"
      class:activa={actual === opcion.id}
      onclick={() => (actual = opcion.id)}
      onkeydown={(e) => teclado(e, indice)}>{opcion.titulo}</button
    >{/each}
</div>

<style>
  /* Riel unificado de pestañas, el mismo que la Biblioteca de NB Books: con
     desplazamiento horizontal si no caben, nunca en varias filas sueltas. */
  .secciones {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    max-width: 100%;
    margin-bottom: var(--ns-espacio-5);
    padding: var(--ns-espacio-1);
    overflow-x: auto;
    scrollbar-width: none;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-segmentado);
    background: var(--m3c-surface-container-low);
  }
  .secciones::-webkit-scrollbar {
    display: none;
  }
  button {
    flex-shrink: 0;
    min-height: 2rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--nb-radio-segmento);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 500;
    white-space: nowrap;
  }
  button:hover:not(:disabled) {
    border-color: transparent;
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
    color: var(--m3c-on-surface);
  }
  button.activa {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-primary);
    font-weight: 700;
    box-shadow: 0 1px 3px color-mix(in srgb, var(--m3c-shadow) 14%, transparent);
  }
</style>
