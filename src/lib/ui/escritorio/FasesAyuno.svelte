<!--
  @component
  Las fases del ayuno en una línea de tiempo sencilla, la guía suave para
  romperlo y el editor del protocolo semanal (el mismo que el del teléfono, que
  viaja con la sincronización).
-->
<script lang="ts">
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  let { horas }: { horas: number } = $props();
  const FASES = [0, 4, 12, 18, 24] as const;
  const acciones = new Acciones();
  const protocolo = new Recurso<ipc.Protocolo>();
  let borrador = $state<ipc.Protocolo | null>(null);
  async function cargar() {
    await protocolo.cargar(ipc.protocolo);
    if (protocolo.datos && !protocolo.fallo) borrador = structuredClone(protocolo.datos);
  }
  $effect(() => {
    void cambios.version;
    void cargar();
    return () => protocolo.cancelar();
  });
  const actual = $derived(FASES.findLastIndex((h) => horas >= h));
  const dias = $derived(
    [1, 2, 3, 4, 5, 6, 7].map((d) => ({
      d,
      etiqueta: textos.dias[String(d - 1) as keyof typeof textos.dias]
    }))
  );
  function alternar(lista: number[], d: number): number[] {
    return lista.includes(d) ? lista.filter((x) => x !== d) : [...lista, d].sort();
  }
  function guardar(p: ipc.Protocolo) {
    borrador = p;
    void acciones.hacer(() => ipc.protocoloGuardar($state.snapshot(p)), false);
  }
</script>

<section class="panel panel-fases">
  <h2>{t.ayuno.fases}</h2>
  <ol class="fases">
    {#each FASES as h, i (h)}
      <li class:actual={i === actual} class:pasada={i < actual}>
        <span class="hora tabular">{h} {textos.unidades.h}</span>
        <strong>{t.ayuno.nombresFase[i]}</strong>
        <small>{t.ayuno.textosFase[i]}</small>
      </li>
    {/each}
  </ol>
  <p class="ayuda">{textos.comun.estimacion}</p>
</section>

<section class="panel panel-fases">
  <h2>{t.ayuno.romper}</h2>
  <ul class="guia">
    {#each t.ayuno.pasosRomper as p (p)}<li>{p}</li>{/each}
  </ul>
  {#if horas >= 18}<p class="ayuda">{t.ayuno.romperLargo}</p>{/if}
</section>

<EstadoCarga
  cargando={protocolo.cargando}
  fallo={protocolo.fallo}
  reintentar={() => void cargar()}
/>
{#if borrador && !protocolo.fallo}
  {@const p = borrador}
  <section class="panel panel-fases">
    <h2>{t.ayuno.protocolo}</h2>
    <p class="ayuda">{t.ayuno.protocoloSub}</p>
    <div class="filas-protocolo">
      <span class="rotulo">{t.ayuno.diasAyuno}</span>
      <div class="dias">
        {#each dias as { d, etiqueta } (d)}
          <Boton
            type="button"
            class={p.diasAyuno.includes(d) ? 'activo' : ''}
            aria-pressed={p.diasAyuno.includes(d)}
            disabled={acciones.ocupado}
            onclick={() => guardar({ ...p, diasAyuno: alternar(p.diasAyuno, d) })}>{etiqueta}</Boton
          >
        {/each}
      </div>
      <span class="rotulo">{t.ayuno.horas}</span>
      <Segmentado
        etiqueta={t.ayuno.horas}
        valor={p.horasAyuno}
        opciones={[12, 14, 16, 18, 20].map((v) => ({
          valor: v,
          etiqueta: `${v} ${textos.unidades.h}`
        }))}
        deshabilitado={acciones.ocupado}
        onchange={(v) => guardar({ ...p, horasAyuno: v })}
      />
      <span class="rotulo">{t.ayuno.diasEntreno}</span>
      <div class="dias">
        {#each dias as { d, etiqueta } (d)}
          <Boton
            type="button"
            class={p.diasEntreno.includes(d) ? 'activo' : ''}
            aria-pressed={p.diasEntreno.includes(d)}
            disabled={acciones.ocupado}
            onclick={() => guardar({ ...p, diasEntreno: alternar(p.diasEntreno, d) })}
            >{etiqueta}</Boton
          >
        {/each}
      </div>
      <span class="rotulo">{t.ayuno.franja}</span>
      <MenuSelector
        valor={p.franjaEntreno}
        controlado
        ariaLabel={t.ayuno.franja}
        opciones={(['morning', 'afternoon', 'evening'] as const).map((f) => ({
          valor: f,
          etiqueta: t.ayuno.franjas[f]
        }))}
        onchange={(v) => guardar({ ...p, franjaEntreno: v })}
      />
    </div>
  </section>
{/if}

<style>
  .fases {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--sc-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .fases li {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-3);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }
  .fases li.pasada {
    background: color-mix(in srgb, var(--m3c-primary) 10%, var(--m3c-surface-container-high));
  }
  .fases li.actual {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .fases small,
  .hora {
    font-size: var(--sc-texto-xs);
    line-height: 1.4;
  }
  .guia {
    margin: 0;
    padding-left: 1.25rem;
    line-height: 1.7;
  }
  .filas-protocolo {
    grid-template-columns: minmax(8rem, 11rem) minmax(0, 1fr);
    display: grid;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .rotulo {
    font-size: var(--sc-texto-sm);
    color: var(--m3c-on-surface-variant);
  }
  .dias {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-1);
  }
  .dias :global(button) {
    min-width: 3rem;
    background: var(--m3c-surface-container);
  }
  .dias :global(button.activo) {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .panel-fases:has(.fases) {
    container: fases / inline-size;
  }
  :global(.carcasa[data-ancho='compacto']) .filas-protocolo {
    grid-template-columns: minmax(0, 1fr);
  }
  @container fases (min-width: 32rem) {
    .fases {
      grid-template-columns: repeat(6, minmax(0, 1fr));
    }
    .fases li {
      grid-column: span 2;
    }
    .fases li:nth-child(n + 4) {
      grid-column: span 3;
    }
  }
  @container fases (min-width: 52rem) {
    .fases {
      grid-template-columns: repeat(5, minmax(0, 1fr));
    }
    .fases li:nth-child(n) {
      grid-column: auto;
    }
  }
</style>
