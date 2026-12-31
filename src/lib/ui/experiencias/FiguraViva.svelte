<!--
  @component
  La figura haciendo un ejercicio del catálogo en bucle, para enseñarlo fuera de una sesión.
  Con movimiento reducido, o si `viva` es falso, se queda en la postura que lo define.
-->
<script lang="ts">
  import { baseDe, type ClaveBase } from '#lib/core/sesiones/ejercicios.ts';
  import { deApoyos, entreApoyos } from '#lib/core/sesiones/figura.ts';
  import { vaiven } from '#lib/core/sesiones/pausas.ts';
  import { menosMovimiento } from '#lib/core/sesiones/reloj.svelte.ts';
  import Figura from './Figura.svelte';

  let { base, viva = true }: { base: ClaveBase; viva?: boolean } = $props();
  let segundos = $state(0);
  const b = $derived(baseDe(base));
  const moverse = $derived(viva && !b.quieto && !menosMovimiento());
  $effect(() => {
    if (!moverse) return;
    const inicio = performance.now();
    let marco = requestAnimationFrame(function paso(ahora) {
      segundos = (ahora - inicio) / 1000;
      marco = requestAnimationFrame(paso);
    });
    return () => cancelAnimationFrame(marco);
  });
</script>

<Figura
  a={deApoyos(entreApoyos(b.vuelta, b.ida, moverse ? vaiven(b, segundos) : 1), b)}
  objeto={b.objeto}
/>
