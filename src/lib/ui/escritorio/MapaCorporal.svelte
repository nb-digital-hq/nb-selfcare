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
  // Frente (x 0–124) y espalda (x 144–268), sobre siluetas orgánicas curvas de 228 de alto.
  const FORMAS: readonly Forma[] = [
    {
      zona: 'cuello',
      d: 'M54 27c2 3 10 3 12 0l3 10c-5 2-13 2-18 0zM194 27c2 3 10 3 12 0l4 11c-6 2-14 2-20 0z'
    },
    {
      zona: 'hombros',
      d: 'M43 38c-9 1-16 8-16 17 0 4 2 7 6 7 4 0 7-4 9-10l2-10zm34 0c9 1 16 8 16 17 0 4-2 7-6 7-4 0-7-4-9-10l-2-10zM183 38c-9 1-16 8-16 17 0 4 2 7 6 7 4 0 7-4 9-10l2-10zm34 0c9 1 16 8 16 17 0 4-2 7-6 7-4 0-7-4-9-10l-2-10z'
    },
    {
      zona: 'pecho',
      d: 'M44 40c5-2 11-2 15 1v20c-7 2-14 0-17-5-1-6 0-12 2-16zm32 0c-5-2-11-2-15 1v20c7 2 14 0 17-5 1-6 0-12-2-16z'
    },
    {
      zona: 'tronco',
      d: 'M44 63c9 2 23 2 32 0l-2 37c-9 3-19 3-28 0z'
    },
    {
      zona: 'espalda',
      d: 'M183 41c9-3 25-3 34 0 3 15 0 34-6 50-7 2-15 2-22 0-6-16-9-35-6-50z'
    },
    {
      zona: 'brazos',
      d: 'M27 59c-4 12-7 31-7 48 0 4 3 6 6 5 4-1 7-17 10-32 2-8 2-16 0-21zm66 0c4 12 7 31 7 48 0 4-3 6-6 5-4-1-7-17-10-32-2-8-2-16 0-21zM167 59c-4 12-7 31-7 48 0 4 3 6 6 5 4-1 7-17 10-32 2-8 2-16 0-21zm66 0c4 12 7 31 7 48 0 4-3 6-6 5-4-1-7-17-10-32-2-8-2-16 0-21z'
    },
    {
      zona: 'gluteos',
      d: 'M186 93c8-2 20-2 28 0 5 6 5 16 1 22-8 3-22 3-30 0-4-6-4-16 1-22z'
    },
    {
      zona: 'piernas',
      d: 'M44 103c7 2 12 2 15 0l-1 46c-1 19-3 42-6 56-2 3-7 3-8 0-3-16-4-40-3-61 0-15 1-30 3-41zm17 0c3 2 8 2 15 0 2 11 3 26 3 41 1 21 0 45-3 61-1 3-6 3-8 0-3-14-5-37-6-56zM184 117c7 2 12 2 15 0l-1 40c-1 18-3 36-6 48-2 3-7 3-8 0-3-14-4-34-3-51 0-14 1-26 3-37zm17 0c3 2 8 2 15 0 2 11 3 23 3 37 1 17 0 37-3 51-1 3-6 3-8 0-3-12-5-30-6-48z'
    }
  ];
</script>

<svg
  class="mapa"
  viewBox="0 0 260 220"
  role={onelegir ? 'group' : 'img'}
  aria-label={etiqueta}
  stroke-width="1.35"
>
  <ellipse class="cabeza" cx="60" cy="16" rx="10.5" ry="12" />
  <ellipse class="cabeza" cx="200" cy="16" rx="10.5" ry="12" />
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
      aria-pressed={onelegir ? seleccion === f.zona : undefined}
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
