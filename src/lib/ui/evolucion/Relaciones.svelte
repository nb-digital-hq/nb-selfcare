<!--
  @component
  Cosas que suelen ir juntas en los últimos 30 días. Vive en Patrones, al lado de los
  hallazgos, y no repite lo que uno de ellos ya cuenta con palabras.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { textosExtra } from '#lib/i18n/sincronizacion.ts';
  import EstadoCarga from '../EstadoCarga.svelte';

  let { hallazgos }: { hallazgos: readonly string[] } = $props();
  const e = $derived(textosExtra().evolucion);
  const datos = new Recurso<ipc.Evolucion>();
  const cargar = () => datos.cargar(() => ipc.evolucion(30));
  $effect(() => {
    void cambios.version;
    void cargar();
  });
  onDestroy(() => datos.cancelar());

  /** El par que cuenta cada hallazgo, con el nombre de sus medidas. */
  const PARES: Readonly<Record<string, readonly [ipc.Medida, ipc.Medida]>> = {
    cafeTardeSueno: ['cafeinaMg', 'suenoH'],
    entrenoAnimo: ['entrenoMin', 'animo'],
    aguaEnergia: ['aguaMl', 'energia'],
    suenoEnergia: ['suenoH', 'energia']
  };
  const contado = (r: ipc.Relacion) =>
    hallazgos.some((h) => PARES[h]?.includes(r.causaPosible) && PARES[h]?.includes(r.efecto));
  const relaciones = $derived((datos.datos?.relaciones ?? []).filter((r) => !contado(r)));
  const nombre = (m: ipc.Medida) => e[m];
  function frase(r: ipc.Relacion) {
    const base = r.coeficiente > 0 ? e.juntos : e.opuestos;
    return (
      base.replace('{A}', nombre(r.causaPosible)).replace('{b}', nombre(r.efecto).toLowerCase()) +
      (r.diaAnterior ? ` ${e.diaSiguiente}` : '')
    );
  }
</script>

<section class="panel">
  <h2>{e.relaciones}</h2>
  <p class="ayuda">{e.relacionesAyuda}</p>
  <EstadoCarga
    cargando={datos.cargando && !datos.datos}
    fallo={datos.fallo}
    reintentar={() => void cargar()}
  />
  {#if datos.datos}
    {#if relaciones.length === 0}<p class="ayuda">{e.sinRelaciones}</p>{/if}
    <ul class="relaciones">
      {#each relaciones as r (`${r.causaPosible}-${r.efecto}-${r.diaAnterior}`)}
        <li>
          <span>{frase(r)}</span><small
            >{Math.abs(r.coeficiente) >= 0.6 ? e.relacionClara : e.relacionAVeces} · {e.muestra.replace(
              '{n}',
              String(r.muestra)
            )}</small
          >
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .relaciones {
    list-style: none;
    padding: 0;
    margin: var(--sc-espacio-3) 0 0;
    display: grid;
    gap: var(--sc-espacio-2);
  }
  .relaciones li {
    flex-wrap: wrap;
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  .relaciones small {
    color: var(--m3c-on-surface-variant);
    white-space: nowrap;
  }
</style>
