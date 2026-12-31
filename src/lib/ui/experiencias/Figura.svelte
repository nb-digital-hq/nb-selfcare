<!--
  @component
  La figura de trazo que enseña un movimiento. Vectorial y con los colores del tema; el
  tronco lleva el acento. Es decorativa: lo que hay que hacer lo dice el texto de al lado.
-->
<script lang="ts">
  import { SUELO, type Articulaciones, type Punto } from '#lib/core/sesiones/figura.ts';
  import type { Objeto } from '#lib/core/sesiones/ejercicios.ts';

  let {
    a,
    sentada = false,
    objeto = undefined
  }: { a: Articulaciones; sentada?: boolean; objeto?: Objeto | undefined } = $props();

  const linea = (...p: Punto[]) => p.map(([x, y]) => `${x.toFixed(2)},${y.toFixed(2)}`).join(' ');
  /** El lado de atrás se dibuja más claro cuando los dos no van juntos: se distingue cuál es cuál. */
  const lados = [1, 0] as const;
</script>

<svg viewBox="-4 -8 108 106" aria-hidden="true" class="figura">
  <line class="suelo" x1="4" y1={SUELO + 3} x2="96" y2={SUELO + 3} />
  {#if sentada}
    <path
      class="mueble"
      d={`M34 ${a.cadera[1] + 4}h32M36 ${a.cadera[1] + 4}V95M64 ${a.cadera[1] + 4}V95`}
    />
  {:else if objeto === 'silla'}
    <path class="mueble" d="M16 65h22M18 65V95M36 65V95" />
  {:else if objeto === 'banco'}
    <path class="mueble" d="M14 75.5h48M20 75.5V95M56 75.5V95" />
  {:else if objeto === 'barraFija'}
    <path class="mueble" d="M20 6h60" />
  {/if}
  {#each lados as i (i)}
    <polyline class="miembro" points={linea(a.ingles[i], a.rodillas[i], a.pies[i])} />
  {/each}
  <line class="tronco" x1={a.cadera[0]} y1={a.cadera[1]} x2={a.cuello[0]} y2={a.cuello[1]} />
  <polyline class="miembro" points={linea(a.hombros[0], a.cuello, a.hombros[1])} />
  {#each lados as i (i)}
    <polyline class="miembro" points={linea(a.hombros[i], a.codos[i], a.manos[i])} />
    <circle class="mano" cx={a.manos[i][0]} cy={a.manos[i][1]} r="2.3" />
    {#if objeto === 'mancuernas' || objeto === 'banco'}
      <path class="pesa" d={`M${a.manos[i][0] - 5} ${a.manos[i][1]}h10m-10 -2.6v5.2m10 -5.2v5.2`} />
    {/if}
  {/each}
  <circle class="cabeza" cx={a.cabeza[0]} cy={a.cabeza[1]} r={a.radio} />
  {#each a.ojos as [x, y], i (i)}
    {#if a.ojosCerrados}<line class="parpado" x1={x - 1.2} y1={y} x2={x + 1.2} y2={y} />
    {:else}<circle class="ojo" cx={x} cy={y} r="0.95" />{/if}
  {/each}
</svg>

<style>
  .figura {
    display: block;
    width: 100%;
    height: 100%;
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .suelo {
    stroke: var(--m3c-outline-variant);
    stroke-width: 1.2;
  }
  .mueble {
    stroke: var(--m3c-outline-variant);
    stroke-width: 2.4;
  }
  .miembro {
    stroke: var(--m3c-on-surface);
    stroke-width: 4;
  }
  .tronco {
    stroke: var(--m3c-primary);
    stroke-width: 6;
  }
  .cabeza {
    fill: var(--figura-fondo, var(--m3c-surface));
    stroke: var(--m3c-on-surface);
    stroke-width: 3;
  }
  .mano,
  .ojo {
    fill: var(--m3c-on-surface);
  }
  .parpado {
    stroke: var(--m3c-on-surface);
    stroke-width: 1.3;
  }
  .pesa {
    stroke: var(--m3c-tertiary);
    stroke-width: 2.4;
  }
</style>
