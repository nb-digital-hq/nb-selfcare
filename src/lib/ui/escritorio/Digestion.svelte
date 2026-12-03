<!--
  @component
  El registro digestivo con la escala visual de 1 a 7: siete formas sencillas,
  de «muy duro» a «líquido», con el ideal en el centro. Sin jerga.
-->
<script lang="ts">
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
  let tipo = $state(4);
  let molestia = $state(1);
  let nota = $state('');
  $effect(() => {
    void cambios.version;
    void lista.cargar(ipc.digestiones);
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
  <div class="escala" role="radiogroup" aria-label={t.digestion.escala}>
    {#each FORMAS as forma, i (i)}
      <button
        type="button"
        role="radio"
        aria-checked={tipo === i + 1}
        class:activo={tipo === i + 1}
        onclick={() => (tipo = i + 1)}
      >
        <svg
          viewBox="0 0 24 24"
          width="32"
          height="32"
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
      </button>
    {/each}
  </div>
  <div class="campos">
    <div>
      <span class="rotulo">{t.digestion.molestia}</span>
      <Segmentado
        etiqueta={t.digestion.molestia}
        valor={molestia}
        opciones={[1, 2, 3, 4, 5].map((v) => ({ valor: v, etiqueta: String(v) }))}
        onchange={(v) => (molestia = v)}
      />
    </div>
    <label>{textos.ui.nota}<input bind:value={nota} maxlength="200" /></label>
  </div>
  <button
    type="button"
    class="primario"
    disabled={acciones.ocupado}
    onclick={() =>
      void acciones.hacer(async () => {
        await ipc.digestionAnotar(tipo, molestia, nota.trim() || null);
        nota = '';
      })}>{textos.comun.registrar}</button
  >
  <EstadoCarga
    cargando={lista.cargando && !lista.datos}
    fallo={lista.fallo}
    reintentar={() => void lista.cargar(ipc.digestiones)}
  />
  {#each (lista.datos ?? []).slice(0, 10) as d (d.id)}
    <div class="fila">
      <span class="tabular"
        >{d.dia} · {d.hora} · {t.digestion.tipos[d.tipo - 1]} · {t.digestion.molestiaN(
          d.molestia
        )}</span
      >
      <BotonEliminar eliminar={() => ipc.digestionBorrar(d.id)} />
    </div>
  {/each}
</section>

<style>
  .escala {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-4) 0;
  }
  .escala button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-3) var(--sc-espacio-1);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    font-weight: 500;
  }
  .escala button.activo {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .escala small {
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
