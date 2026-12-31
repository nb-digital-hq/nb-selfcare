<!-- @component El suelo pélvico: un círculo que crece al apretar y se encoge al soltar. -->
<script lang="ts">
  import { pasosDePelvico, pasosDeRelajar, pulso } from '#lib/core/sesiones/pelvico.ts';
  import { menosMovimiento } from '#lib/core/sesiones/reloj.svelte.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import SesionConTiempo from './SesionConTiempo.svelte';
  /** `nivel` nulo: solo relajar. */
  let { nivel, oncerrar }: { nivel: number | null; oncerrar: () => void } = $props();
  const quieta = menosMovimiento();
  const pasos = $derived(nivel === null ? pasosDeRelajar() : pasosDePelvico(nivel));
</script>

<SesionConTiempo
  titulo={nivel === null ? t.pelvico.soloRelajar : t.pelvico.nivel(nivel)}
  tipo="pelvic_floor"
  variante={nivel === null ? 'relax' : `level_${nivel}`}
  {pasos}
  rotulo={(i) => t.pelvico.indicaciones[i]}
  pista={t.pelvico.pista}
  {oncerrar}
>
  {#snippet escena(m)}
    {@const i = m.paso.indicacion}
    <div
      class="circulo"
      class:esfuerzo={i === 'squeeze' || i === 'quickSqueeze'}
      style:transform={`scale(${pulso(i, quieta ? 1 : m.avancePaso)})`}
    ></div>
  {/snippet}
</SesionConTiempo>

<style>
  .circulo {
    width: min(38vh, 80%);
    aspect-ratio: 1;
    border: 3px solid var(--m3c-primary);
    border-radius: 50%;
    background: color-mix(in srgb, var(--m3c-primary) 14%, transparent);
  }
  .esfuerzo {
    background: color-mix(in srgb, var(--m3c-primary) 38%, transparent);
  }
</style>
