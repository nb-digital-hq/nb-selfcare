<!--
  @component
  El plato de una receta, dibujado con sus propios ingredientes. Decorativo: el nombre y las
  cifras van siempre en texto al lado.
-->
<script lang="ts">
  import { dibujoDe, puntos } from '#lib/core/platos.ts';
  let { receta }: { receta: { id: string; ingredientes: readonly string[] } } = $props();
  const d = $derived(dibujoDe(receta));
  const GRANOS = puntos(34, 13);
  const BOLITAS = puntos(13, 11);
  const HOJAS = puntos(6, 7);
  const CUBOS = puntos(6, 9);
  const RAMOS = puntos(4, 7);
  const RODAJAS = [
    [-6, -3],
    [6, -5],
    [0, 6]
  ] as const;
</script>

<svg viewBox="0 0 100 100" aria-hidden="true" class="plato">
  {#if d.recipiente === 'vaso'}
    <path class="loza" d="M30 14h40l-5 74a5 5 0 0 1 -5 4.500h-20a5 5 0 0 1 -5 -4.500z" />
    <path class="t-rosa" d="M32.5 30h35l-3.7 55a4 4 0 0 1 -4 3.700h-19.600a4 4 0 0 1 -4 -3.700z" />
    <path class="t-blanco" d="M32.5 30q8 -7 17.5 -2t17.5 2l-.5 7q-9 5 -17 0t-17 0z" />
    <path class="pajita" d="M56 32L63 6" />
    <circle class="t-rojo" cx="42" cy="29" r="5" /><circle class="t-rojo" cx="51" cy="26" r="4" />
  {:else}
    <ellipse class="sombra" cx="50" cy="53" rx="45" ry="44" />
    <circle class="loza" cx="50" cy="50" r="45" />
    <circle class={d.recipiente === 'tazon' ? 'hondo' : 'llano'} cx="50" cy="50" r="36" />
    {#each d.piezas as p, i (i)}
      <g
        class="t-{p.tono}"
        transform={`translate(${p.x} ${p.y}) rotate(${p.giro}) scale(${p.escala})`}
      >
        {#if p.forma === 'granos'}
          <circle class="fondo" r="13.5" />
          {#each GRANOS as [x, y, g], k (k)}<ellipse
              class="luz"
              cx={x}
              cy={y}
              rx="2.1"
              ry="1"
              transform={`rotate(${g} ${x} ${y})`}
            />{/each}
        {:else if p.forma === 'bolitas'}
          {#each BOLITAS as [x, y], k (k)}<circle cx={x} cy={y} r="3.4" /><circle
              class="luz"
              cx={x - 1}
              cy={y - 1}
              r="1.1"
            />{/each}
        {:else if p.forma === 'hojas'}
          {#each HOJAS as [x, y, g], k (k)}<g transform={`translate(${x} ${y}) rotate(${g * 2})`}
              ><path d="M-9 0Q0 -8.5 9 0Q0 8.5 -9 0z" /><path class="nervio" d="M-7 0H7" /></g
            >{/each}
        {:else if p.forma === 'rodajas'}
          {#each RODAJAS as [x, y], k (k)}<circle cx={x} cy={y} r="7.5" /><circle
              class="luz"
              cx={x}
              cy={y}
              r="5.2"
            /><circle cx={x} cy={y} r="1.6" />{/each}
        {:else if p.forma === 'filete'}
          <path d="M-15 -2Q-13 -11 0 -9.500T15 -3Q16 7 3 9T-15 -2z" />
          <path class="marca" d="M-8 -6L-4 6M-1 -7L3 7M6 -6.500L10 5" />
        {:else if p.forma === 'cubos'}
          {#each CUBOS as [x, y, g], k (k)}<g transform={`translate(${x} ${y}) rotate(${g})`}
              ><rect x="-4.2" y="-4.2" width="8.4" height="8.4" rx="1.8" /><rect
                class="luz"
                x="-2.8"
                y="-2.8"
                width="5"
                height="3"
                rx="1.2"
              /></g
            >{/each}
        {:else if p.forma === 'ramos'}
          {#each RAMOS as [x, y], k (k)}<path
              class="tallo"
              d={`M${x} ${y}l${-x * 0.3} ${6 - y * 0.2}`}
            /><circle cx={x - 2.8} cy={y} r="3.8" /><circle cx={x + 2.8} cy={y} r="3.8" /><circle
              cx={x}
              cy={y - 3}
              r="4"
            /><circle class="luz" cx={x - 1} cy={y - 3.5} r="1.5" />{/each}
        {:else if p.forma === 'tiras'}
          {#each [-9, -5.4, -1.8, 1.8, 5.4, 9] as y, k (k)}<path
              class="tira"
              d={`M-13 ${y}Q0 ${y + (k % 2 ? 3 : -3)} 13 ${y}`}
            />{/each}
        {:else if p.forma === 'huevo'}
          <path class="clara" d="M-12 1Q-13 -10 -2 -11T12 -3Q14 8 3 11T-12 1z" /><circle
            r="5.2"
          /><circle class="luz" cx="-1.6" cy="-1.6" r="1.5" />
        {:else if p.forma === 'aguacate'}
          <path class="cascara" d="M0 -14Q7 -13 8 -3Q13 13 0 13T-8 -3Q-7 -13 0 -14z" /><path
            d="M0 -12Q5.5 -11 6.5 -2.500Q10.5 11 0 11T-6.5 -2.500Q-5.5 -11 0 -12z"
          /><circle class="hueso" cy="3.5" r="4.4" />
        {:else if p.forma === 'disco'}
          <circle r="14" /><circle class="luz" r="11.5" /><path
            class="marca"
            d="M-7 -5L5 -8M-9 1L8 -3M-7 7L7 3"
          />
        {:else if p.forma === 'rebanada'}
          <path
            d="M-12 -7Q-13 -13 -6 -13H6Q13 -13 12 -7Q12 -4 10.5 -3V11Q10.5 13 8.5 13H-8.500Q-10.5 13 -10.5 11V-3Q-12 -4 -12 -7z"
          /><path
            class="luz"
            d="M-9.5 -7Q-10 -11 -5.5 -11H5.500Q10 -11 9.5 -7L8.5 -4V10H-8.500V-4z"
          />
        {:else if p.forma === 'camaron'}
          {#each RODAJAS as [x, y], k (k)}<path
              class="tira gruesa"
              d={`M${x - 4} ${y + 3}A5 5 0 1 1 ${x + 4} ${y + 2}`}
            />{/each}
        {:else if p.forma === 'crema'}
          <path d="M-14 1Q-14 -13 0 -13T14 0Q14 13 1 13T-14 1z" /><path
            class="remolino"
            d="M-7 2Q-6 -7 2 -6T6 3Q3 8 -1 5T1 0"
          />
        {:else}
          {#each [-9, 0, 9] as x, k (k)}<path d={`M${x - 3} -11Q${x + 9} 0 ${x - 3} 11z`} /><path
              class="luz"
              d={`M${x - 3} -8.500Q${x + 5.5} 0 ${x - 3} 8.500z`}
            />{/each}
        {/if}
      </g>
    {/each}
  {/if}
</svg>

<style>
  .plato {
    display: block;
    width: 100%;
    height: 100%;
    --t: var(--sc-plato-crema);
  }
  .plato :is(g, path, circle, rect) {
    fill: var(--t);
  }
  .plato .sombra {
    fill: color-mix(in srgb, var(--m3c-shadow) 28%, transparent);
  }
  .plato .loza {
    fill: var(--sc-plato-loza);
  }
  .plato .llano {
    fill: var(--sc-plato-borde);
  }
  .plato .hondo {
    fill: var(--sc-plato-hondo);
  }
  .plato .fondo {
    fill: color-mix(in srgb, var(--t) 82%, var(--sc-plato-marron));
  }
  .plato .luz {
    fill: color-mix(in srgb, var(--t) 62%, var(--sc-plato-loza));
  }
  .plato .clara,
  .plato .t-blanco.clara {
    fill: var(--sc-plato-blanco);
  }
  .plato .cascara {
    fill: var(--sc-plato-verde);
  }
  .plato .hueso {
    fill: var(--sc-plato-marron);
  }
  .plato :is(.tira, .nervio, .marca, .remolino, .tallo, .pajita) {
    fill: none;
    stroke-linecap: round;
  }
  .plato .tira {
    stroke: var(--t);
    stroke-width: 2.8;
  }
  .plato .gruesa {
    stroke-width: 4.2;
  }
  .plato .nervio {
    stroke: color-mix(in srgb, var(--t) 60%, var(--sc-plato-loza));
    stroke-width: 0.8;
  }
  .plato .marca {
    stroke: color-mix(in srgb, var(--t) 70%, var(--sc-plato-marron));
    stroke-width: 1.4;
  }
  .plato .remolino {
    stroke: color-mix(in srgb, var(--t) 82%, var(--sc-plato-marron));
    stroke-width: 1.4;
  }
  .plato .tallo {
    stroke: var(--sc-plato-claro);
    stroke-width: 2.6;
  }
  .plato .pajita {
    stroke: var(--sc-plato-naranja);
    stroke-width: 2.4;
  }
  .t-blanco {
    --t: var(--sc-plato-blanco);
  }
  .t-crema {
    --t: var(--sc-plato-crema);
  }
  .t-dorado {
    --t: var(--sc-plato-dorado);
  }
  .t-tostado {
    --t: var(--sc-plato-tostado);
  }
  .t-marron {
    --t: var(--sc-plato-marron);
  }
  .t-rojo {
    --t: var(--sc-plato-rojo);
  }
  .t-naranja {
    --t: var(--sc-plato-naranja);
  }
  .t-rosa {
    --t: var(--sc-plato-rosa);
  }
  .t-verde {
    --t: var(--sc-plato-verde);
  }
  .t-claro {
    --t: var(--sc-plato-claro);
  }
  .t-morado {
    --t: var(--sc-plato-morado);
  }
  .t-amarillo {
    --t: var(--sc-plato-amarillo);
  }
</style>
