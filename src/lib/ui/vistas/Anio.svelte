<!--
  @component
  Tu año de cuidado: un mosaico con los días en los que hubo algo. Lo que no está no se
  señala: ni porcentajes, ni huecos marcados, ni comparaciones con otro año.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { CLASES, type ClaseDelAnio, columnasDeMes, nivelDe, rejilla } from '#lib/core/anio.ts';
  import { imagenDelAnio } from '#lib/core/anio-imagen.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { diaLegible, diaLocal, numero } from '#lib/core/dia.ts';
  import { type Anio, anio as leerAnio, anioGuardarImagen } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { localeActual, textos } from '#lib/i18n/index.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';

  const recurso = new Recurso<Anio>();
  const acciones = new Acciones();
  let cual = $state(new Date().getFullYear());
  let filtro = $state<ClaseDelAnio | null>(null);
  let cursor = $state<number | null>(null);

  $effect(() => {
    void cambios.version;
    const pedido = cual;
    void recurso.cargar(() => leerAnio(pedido), pedido);
  });
  onDestroy(() => recurso.cancelar());

  const a = $derived(recurso.datos);
  const casillas = $derived(a ? rejilla(a) : []);
  const hoy = $derived.by(() => {
    void cambios.version;
    return diaLocal();
  });
  const meses = $derived(
    Array.from({ length: 12 }, (_, m) =>
      new Intl.DateTimeFormat(localeActual(), { month: 'short' }).format(new Date(2024, m, 1))
    )
  );
  const inicios = $derived(columnasDeMes(casillas));
  const totales = $derived(
    CLASES.flatMap((clase) => {
      const x = a?.totales.find((y) => y.clase === clase);
      return x
        ? [{ clase, nombre: t.anio.clases[clase], valor: valor(clase, x.total), dias: x.dias }]
        : [];
    })
  );
  const elegida = $derived(cursor === null ? null : (casillas[cursor] ?? null));
  const hayAntes = $derived(a !== null && cual > a.primero);
  const hayDespues = $derived(a !== null && cual < a.ultimo);

  function valor(clase: ClaseDelAnio, total: number): string {
    if (clase === 'agua') return t.anio.totales.litros(numero(total / 1000, 1));
    if (clase === 'sueno') return t.anio.totales.horas(numero(total / 60));
    if (clase === 'movimiento' || clase === 'calma') {
      return total >= 3600
        ? t.anio.totales.horas(numero(total / 3600, 1))
        : t.anio.totales.minutos(numero(Math.max(1, total / 60)));
    }
    return t.anio.totales.veces(total, numero(total));
  }
  const detalle = (k: { dia: string; clases: readonly ClaseDelAnio[] }) =>
    `${diaLegible(k.dia)} · ${k.clases.length ? k.clases.map((c) => t.anio.clases[c]).join(', ') : t.anio.sinNada}`;

  function teclas(e: KeyboardEvent) {
    const salto = { ArrowLeft: -7, ArrowRight: 7, ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (salto === undefined) return;
    e.preventDefault();
    const desde = cursor ?? Math.max(0, casillas.findIndex((k) => k.dia === hoy) - salto);
    cursor = Math.max(0, Math.min(casillas.length - 1, desde + salto));
  }
  const guardar = () =>
    acciones.hacer(async () => {
      if (!a) return;
      const png = await imagenDelAnio({
        anio: a.anio,
        titulo: t.anio.titulo,
        resumen: t.anio.diasConAlgo(a.dias.length),
        meses,
        casillas,
        totales: totales.map((x) => ({
          nombre: x.nombre,
          valor: x.valor,
          detalle: t.anio.dias(x.dias)
        }))
      });
      if (await anioGuardarImagen(a.anio, t.anio.guardarImagen, png))
        notificar.exito(t.anio.guardada);
    }, false);
</script>

<div class="cabecera-vista">
  <div>
    <h1>{t.anio.titulo}</h1>
    <p class="subtitulo">{t.anio.sub}</p>
  </div>
  <div class="acciones">
    <Boton
      icono="izquierda"
      aria-label={t.anio.anterior}
      title={t.anio.anterior}
      disabled={!hayAntes}
      onclick={() => {
        cual -= 1;
        cursor = null;
      }}
    />
    <strong class="tabular anio" aria-live="polite">{cual}</strong>
    <Boton
      icono="derecha"
      aria-label={t.anio.siguiente}
      title={t.anio.siguiente}
      disabled={!hayDespues}
      onclick={() => {
        cual += 1;
        cursor = null;
      }}
    />
    <Boton
      variante="primario"
      icono="foto"
      disabled={!a?.dias.length || acciones.ocupado}
      onclick={() => void guardar()}>{t.anio.guardarImagen}</Boton
    >
  </div>
</div>

<EstadoCarga
  cargando={recurso.cargando && !a}
  fallo={recurso.fallo}
  reintentar={() => void recurso.cargar(() => leerAnio(cual), cual)}
/>
{#if a && !a.dias.length}
  <section class="panel">
    <EstadoVacio titulo={t.anio.vacioTitulo} texto={t.anio.vacio} icono="plan" />
  </section>
{:else if a}
  <section class="panel" aria-labelledby="titulo-mosaico">
    <h2 id="titulo-mosaico">{t.anio.diasConAlgo(a.dias.length)}</h2>
    <div class="filtros" role="group" aria-label={textos.ui.filtrosActivos}>
      <Boton
        class={filtro === null ? 'chip activo' : 'chip'}
        aria-pressed={filtro === null}
        onclick={() => (filtro = null)}>{t.anio.todo}</Boton
      >
      {#each totales as x (x.clase)}
        <Boton
          class={filtro === x.clase ? 'chip activo' : 'chip'}
          aria-pressed={filtro === x.clase}
          onclick={() => (filtro = filtro === x.clase ? null : x.clase)}>{x.nombre}</Boton
        >
      {/each}
    </div>
    <div class="mosaico" style:--columnas={(casillas.at(-1)?.columna ?? 52) + 1}>
      {#each inicios as col, m (m)}
        <span class="mes" aria-hidden="true" style:grid-column={(m === 0 ? 0 : col + 1) + 1}
          >{meses[m]}</span
        >
      {/each}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div
        class="dias"
        role="listbox"
        tabindex="0"
        aria-label={t.anio.titulo}
        aria-activedescendant={elegida ? `dia-${elegida.dia}` : undefined}
        onkeydown={teclas}
        onpointerleave={() => (cursor = null)}
      >
        {#each casillas as k, i (k.dia)}
          <span
            id={`dia-${k.dia}`}
            role="option"
            tabindex="-1"
            aria-selected={cursor === i}
            aria-label={detalle(k)}
            class="casilla n{nivelDe(k.clases, filtro)}"
            class:futuro={k.dia > hoy}
            class:hoy={k.dia === hoy}
            style:grid-column={k.columna + 1}
            style:grid-row={k.fila + 1}
            onpointerenter={() => (cursor = i)}
          ></span>
        {/each}
      </div>
    </div>
    <div class="pie">
      <span class="ayuda" aria-hidden="true">{elegida ? detalle(elegida) : t.anio.privada}</span>
      {#if !filtro}<span class="leyenda" aria-hidden="true"
          >{t.anio.menos}{#each [1, 2, 3, 4] as n (n)}<i class="casilla n{n}"></i>{/each}{t.anio
            .mas}</span
        >{/if}
    </div>
  </section>
  <dl class="totales">
    {#each totales as x (x.clase)}
      <div class="panel">
        <dt>{x.nombre}</dt>
        <dd class="tabular">{x.valor}</dd>
        <dd class="detalle">{t.anio.dias(x.dias)}</dd>
      </div>
    {/each}
  </dl>
{/if}

<style>
  .anio {
    min-width: 3.5rem;
    text-align: center;
    font-size: var(--sc-texto-lg);
  }
  .filtros {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-4);
  }
  .filtros :global(.chip) {
    min-height: 2rem;
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
    border: none;
    background: var(--m3c-surface-container);
    font-size: var(--sc-texto-sm);
    font-weight: 500;
  }
  .filtros :global(.chip.activo),
  .filtros :global(.chip.activo:hover:not(:disabled)) {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .mosaico {
    display: grid;
    grid-template-columns: repeat(var(--columnas), minmax(0, 1fr));
    row-gap: var(--sc-espacio-2);
  }
  .mes {
    grid-row: 1;
    overflow: visible;
    width: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    white-space: nowrap;
  }
  .dias {
    display: grid;
    grid-row: 2;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    outline-offset: var(--sc-espacio-2);
  }
  .casilla {
    display: block;
    aspect-ratio: 1;
    margin: 9%;
    border-radius: 28%;
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
  }
  .n1 {
    background: color-mix(in srgb, var(--m3c-primary) 42%, var(--m3c-surface-container-highest));
  }
  .n2 {
    background: color-mix(in srgb, var(--m3c-primary) 62%, var(--m3c-surface-container-highest));
  }
  .n3 {
    background: color-mix(in srgb, var(--m3c-primary) 82%, var(--m3c-surface-container-highest));
  }
  .n4 {
    background: var(--m3c-primary);
  }
  .futuro {
    opacity: 0.35;
  }
  .hoy,
  .casilla[aria-selected='true'] {
    outline: 2px solid var(--m3c-on-surface);
    outline-offset: 1px;
  }
  .hoy:not([aria-selected='true']) {
    outline-color: var(--m3c-outline);
  }
  .pie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    min-height: 1.75rem;
    margin-top: var(--sc-espacio-3);
  }
  .leyenda {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .leyenda .casilla {
    width: 0.8rem;
    margin: 0;
  }
  .totales {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(8.5rem, 1fr));
    gap: var(--sc-espacio-3);
    margin: 0;
  }
  .totales .panel {
    margin: 0;
    padding: var(--sc-espacio-4);
  }
  dt {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  dd {
    margin: var(--sc-espacio-1) 0 0;
    font-size: var(--sc-texto-lg);
    font-weight: 650;
  }
  .detalle {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
    font-weight: 400;
  }
</style>
