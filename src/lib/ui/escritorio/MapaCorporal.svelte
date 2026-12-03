<!--
  @component
  Un mapa corporal sencillo, de frente y de espaldas, con las ocho zonas del
  catálogo de ejercicios. Cada zona se tiñe según su intensidad (de 0 a 1) y se
  puede pulsar para elegirla. Formas geométricas propias: no es una lámina
  anatómica, es una guía que se entiende de un vistazo a cualquier edad.
-->
<script lang="ts">
  import type { Zona } from '#lib/core/ipc/escritorio.ts';

  let {
    intensidad = {},
    seleccion = null,
    nombres,
    etiqueta,
    onelegir
  }: {
    intensidad?: Partial<Record<Zona, number>>;
    seleccion?: Zona | null;
    nombres: Record<Zona, string>;
    etiqueta: string;
    onelegir?: (zona: Zona) => void;
  } = $props();

  interface Forma {
    zona: Zona;
    d: string;
  }
  // Frente (x 0–120) y espalda (x 140–260), sobre una rejilla de 240 de alto.
  const FORMAS: readonly Forma[] = [
    { zona: 'cuello', d: 'M54 30h12v9H54z' },
    { zona: 'hombros', d: 'M30 44a10 8 0 1 1 18 0v6H30zM72 44a10 8 0 1 1 18 0v6H72z' },
    { zona: 'pecho', d: 'M46 40h28a6 6 0 0 1 6 6v14H40V46a6 6 0 0 1 6-6z' },
    { zona: 'tronco', d: 'M42 62h36v34a6 6 0 0 1-6 6H48a6 6 0 0 1-6-6z' },
    { zona: 'brazos', d: 'M26 52h12l-2 54h-10zM82 52h12v54H84z' },
    { zona: 'piernas', d: 'M43 106h16l-2 92h-12zM61 106h16l-2 92H63z' },
    { zona: 'cuello', d: 'M194 30h12v9h-12z' },
    { zona: 'hombros', d: 'M170 44a10 8 0 1 1 18 0v6h-18zM212 44a10 8 0 1 1 18 0v6h-18z' },
    { zona: 'espalda', d: 'M186 40h28a6 6 0 0 1 6 6v46h-40V46a6 6 0 0 1 6-6z' },
    { zona: 'brazos', d: 'M166 52h12l-2 54h-10zM222 52h12v54h-10z' },
    { zona: 'gluteos', d: 'M182 94h36v14a8 8 0 0 1-8 8h-20a8 8 0 0 1-8-8z' },
    { zona: 'piernas', d: 'M183 118h16l-2 80h-12zM201 118h16l-2 80h-12z' }
  ];
</script>

<svg
  class="mapa"
  viewBox="0 0 260 214"
  role={onelegir ? 'group' : 'img'}
  aria-label={etiqueta}
  stroke-width="1.5"
>
  <circle class="cabeza" cx="60" cy="17" r="12" />
  <circle class="cabeza" cx="200" cy="17" r="12" />
  {#each FORMAS as f, i (i)}
    {@const valor = Math.max(0, Math.min(1, intensidad[f.zona] ?? 0))}
    <!-- Con `onelegir` cada zona es un botón (rol y teclado incluidos); sin él, solo dibujo. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <path
      d={f.d}
      class="zona"
      class:elegida={seleccion === f.zona}
      style:--intensidad={`${Math.round(12 + valor * 70)}%`}
      role={onelegir ? 'button' : undefined}
      tabindex={onelegir ? 0 : undefined}
      aria-label={onelegir ? nombres[f.zona] : undefined}
      onclick={() => onelegir?.(f.zona)}
      onkeydown={(e) => {
        if (onelegir && (e.key === 'Enter' || e.key === ' ')) {
          e.preventDefault();
          onelegir(f.zona);
        }
      }}
    >
      <title>{nombres[f.zona]}</title>
    </path>
  {/each}
</svg>

<style>
  .mapa {
    width: 100%;
    max-width: 22rem;
    height: auto;
  }
  .cabeza {
    fill: var(--m3c-surface-container-high);
    stroke: var(--m3c-outline-variant);
  }
  .zona {
    fill: color-mix(
      in srgb,
      var(--m3c-primary) var(--intensidad),
      var(--m3c-surface-container-high)
    );
    stroke: var(--m3c-outline-variant);
    cursor: pointer;
    transition: fill var(--sc-duracion-corta) var(--sc-curva);
  }
  .zona:hover,
  .zona:focus-visible {
    stroke: var(--m3c-primary);
  }
  .zona.elegida {
    stroke: var(--m3c-primary);
    stroke-width: 2.5;
  }
</style>
