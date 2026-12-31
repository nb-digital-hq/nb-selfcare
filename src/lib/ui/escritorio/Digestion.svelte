<!--
  @component
  El registro digestivo con la escala visual de 1 a 7: siete formas sencillas,
  de «muy duro» a «líquido», con el ideal en el centro. Sin jerga.
-->
<script lang="ts">
  import { diaLegible } from '#lib/core/dia.ts';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';

  const acciones = new Acciones();
  const lista = new Recurso<ipc.Digestion[]>();
  let ultimo = $state<number | null>(null);
  let molestia = $state(1);
  let nota = $state('');
  $effect(() => {
    void cambios.version;
    void lista.cargar(ipc.digestiones);
    return () => lista.cancelar();
  });
  // Formas propias: de bolitas sueltas (1) a líquido (7).
  const FORMAS = [
    '<circle cx="6" cy="12" r="2"/><circle cx="12" cy="10" r="2"/><circle cx="18" cy="13" r="2"/>',
    '<path d="M4 12c0-2 2-3 4-2s4-1 6 0 6 0 6 2-2 3-4 2-4 1-6 0-6 0-6-2z"/>',
    '<path d="M4 12c2-3 14-3 16 0-2 3-14 3-16 0z"/><path d="M8 11v2M12 10.5v3M16 11v2"/>',
    '<path d="M4 12c2-2.5 14-2.5 16 0-2 2.5-14 2.5-16 0z"/>',
    '<path d="M5 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0M10 14a2 2 0 1 0 4 0 2 2 0 1 0-4 0M15 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0"/>',
    '<path d="M4 13c2-3 4 1 6-1s3-3 5-1 3 2 5 0"/>',
    '<path d="M4 14c3-2 5 2 8 0s5 2 8 0M4 10c3-2 5 2 8 0s5 2 8 0"/>'
  ];
</script>

<section class="panel">
  <h2>{t.digestion.titulo}</h2>
  <p class="ayuda">{t.digestion.sub}</p>
  <!-- Registro de un toque: cada forma anota al momento con la molestia y la nota de abajo. -->
  <p class="ayuda">{t.espacios.tocaParaRegistrar}</p>
  <div class="escala" role="group" aria-label={t.digestion.escala}>
    {#each FORMAS as forma, i (i)}
      <Boton
        type="button"
        class={ultimo === i + 1 ? 'activo' : ''}
        aria-label={`${i + 1} · ${t.digestion.tipos[i]}`}
        disabled={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            await ipc.digestionAnotar(i + 1, molestia, nota.trim() || null);
            ultimo = i + 1;
            nota = '';
          })}
      >
        <svg
          viewBox="0 0 24 24"
          width="30"
          height="30"
          fill="none"
          stroke="currentColor"
          stroke-width="1.5"
          stroke-linecap="round"
          aria-hidden="true"
        >
          <!-- eslint-disable-next-line svelte/no-at-html-tags -->
          {@html forma}
        </svg>
        <span class="numero tabular">{i + 1}</span>
        <small>{t.digestion.tipos[i]}</small>
      </Boton>
    {/each}
  </div>
  <div class="opciones">
    <div>
      <span class="rotulo">{t.digestion.molestia}</span>
      <Segmentado
        etiqueta={t.digestion.molestia}
        valor={molestia}
        opciones={[1, 2, 3, 4, 5].map((v) => ({ valor: v, etiqueta: String(v) }))}
        onchange={(v) => (molestia = v)}
      />
    </div>
    <label>{t.digestion.nota}<input bind:value={nota} maxlength="200" /></label>
  </div>
  <EstadoCarga
    cargando={lista.cargando && !lista.datos}
    fallo={lista.fallo}
    reintentar={() => void lista.cargar(ipc.digestiones)}
  />
  {#if lista.datos && !lista.fallo}{#each (lista.datos ?? []).slice(0, 5) as d (d.id)}
      <div class="fila">
        <span class="tabular"
          >{diaLegible(d.dia)} · {d.hora} · {t.digestion.tipos[d.tipo - 1]} · {t.digestion.molestiaN(
            d.molestia
          )}</span
        >
        <BotonEliminar eliminar={() => ipc.digestionBorrar(d.id)} />
      </div>
    {:else}<EstadoVacio titulo={textos.comun.vacio} />{/each}{/if}
</section>

<style>
  /* Siete tipos en fila solo si cada uno tiene al menos ~4.5rem; si no, bajan en
     dos filas sin apretar los dibujos ni partir las palabras. */
  .escala {
    grid-template-columns: repeat(auto-fit, minmax(4.5rem, 1fr));
    display: grid;
    gap: var(--sc-espacio-1);
    margin: var(--sc-espacio-3) 0;
  }
  .opciones {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-3);
  }
  .opciones label {
    flex: 1 1 10rem;
  }
  .escala :global(button) {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sc-espacio-1);
    min-width: 0;
    white-space: normal;
    padding: var(--sc-espacio-2) 0.125rem;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    font-weight: 500;
  }
  .escala :global(button.activo) {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .escala svg {
    max-width: 100%;
  }
  .escala small {
    overflow-wrap: anywhere;
    font-size: var(--sc-texto-xs);
    text-align: center;
    line-height: 1.25;
  }
  .numero {
    font-weight: 700;
  }
  .rotulo {
    display: block;
    font-size: var(--sc-texto-sm);
    margin-bottom: var(--sc-espacio-2);
  }
</style>
