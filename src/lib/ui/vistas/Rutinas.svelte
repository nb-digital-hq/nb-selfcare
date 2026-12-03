<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import MapaCorporal from '#lib/ui/escritorio/MapaCorporal.svelte';

  const acciones = new Acciones();
  const guardadas = new Recurso<ipc.Rutina[]>();
  // El catálogo crece con «Ver más» en lugar de una lista con su propia barra.
  let limite = $state(24);
  const catalogo = new Recurso<ipc.Ejercicio[]>();
  let consulta = $state('');
  let zona = $state<ipc.Zona | null>(null);
  let soloCasa = $state(true);
  let dia = $state(1);
  let editando = $state<number | null>(null);
  let nombre = $state('');
  let lugar = $state<'casa' | 'gimnasio'>('casa');
  let bloques = $state<ipc.Bloque[]>([]);
  let nombres = $state<Record<string, string>>({});
  let analisis = $state<ipc.Analisis | null>(null);

  $effect(() => {
    void cambios.version;
    void guardadas.cargar(ipc.rutinas);
  });
  $effect(() => {
    const filtro: ipc.FiltroEjercicios = {
      consulta: consulta.trim() || null,
      zona,
      nivel: null,
      soloCasa
    };
    const espera = setTimeout(() => void catalogo.cargar(() => ipc.ejercicios(filtro)), 150);
    return () => clearTimeout(espera);
  });
  $effect(() => {
    const copia = $state.snapshot(bloques);
    void ipc
      .rutinaAnalizar(copia)
      .then((a) => (analisis = a))
      .catch(() => (analisis = null));
  });
  onDestroy(() => {
    guardadas.cancelar();
    catalogo.cancelar();
  });

  function anadir(e: ipc.Ejercicio) {
    if (bloques.length >= 60) return;
    nombres[e.id] = e.nombre;
    bloques.push({
      ejercicio: e.id,
      dia,
      series: 3,
      repeticiones: e.categoria === 'stretching' ? 1 : 10,
      descansoS: 60
    });
  }
  function editar(r: ipc.Rutina) {
    editando = r.id;
    nombre = r.nombre;
    lugar = r.lugar === 'gimnasio' ? 'gimnasio' : 'casa';
    bloques = r.bloques.map((b) => ({ ...b.bloque }));
    for (const b of r.bloques) nombres[b.bloque.ejercicio] = b.nombre;
  }
  function nueva() {
    editando = null;
    nombre = '';
    bloques = [];
  }
  const nombresZona = $derived(t.zonas as Record<ipc.Zona, string>);
  const intensidad = $derived.by(() => {
    const series = analisis?.seriesPorZona ?? [];
    const maximo = Math.max(1, ...series.map((s) => s.series));
    return Object.fromEntries(series.map((s) => [s.zona, s.series / maximo])) as Partial<
      Record<ipc.Zona, number>
    >;
  });
  const diasSemana = $derived(
    [1, 2, 3, 4, 5, 6, 7].map((d) => ({
      valor: d,
      etiqueta: textos.dias[String(d - 1) as keyof typeof textos.dias]
    }))
  );
</script>

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.rutinas}</h1>
  </div>
  <button type="button" onclick={nueva}><Icon nombre="mas" tamano={18} />{t.rutinas.nueva}</button>
</div>

<div class="rutinas">
  <div class="columna">
    <section class="panel constructor">
      <div class="campos">
        <label
          >{t.rutinas.nombre}<input
            bind:value={nombre}
            maxlength="60"
            placeholder={t.rutinas.nombreEjemplo}
          /></label
        >
        <div class="lugar">
          <span class="rotulo">{t.rutinas.lugar}</span>
          <Segmentado
            etiqueta={t.rutinas.lugar}
            valor={lugar}
            opciones={[
              { valor: 'casa', etiqueta: t.rutinas.casa },
              { valor: 'gimnasio', etiqueta: t.rutinas.gimnasio }
            ]}
            onchange={(v) => {
              lugar = v;
              soloCasa = v === 'casa';
            }}
          />
        </div>
      </div>
      <div class="lugar">
        <span class="rotulo">{t.rutinas.anadirAl}</span>
        <Segmentado
          etiqueta={t.rutinas.anadirAl}
          valor={dia}
          opciones={diasSemana}
          onchange={(v) => (dia = v)}
        />
      </div>
      {#if bloques.length === 0}
        <EstadoVacio titulo={t.rutinas.vacia} texto={t.rutinas.vaciaSub} icono="pesa" />
      {:else}
        {#each diasSemana as d (d.valor)}
          {@const delDia = bloques.filter((b) => b.dia === d.valor)}
          {#if delDia.length}
            <h3>
              {d.etiqueta}<small class="tabular"
                >{t.rutinas.minutos(analisis?.minutosPorDia[d.valor - 1] ?? 0)}</small
              >
            </h3>
            {#each delDia as b (b)}
              <div class="bloque">
                <span class="nombre">{nombres[b.ejercicio] ?? b.ejercicio}</span>
                <MenuSelector
                  compacto
                  ariaLabel={t.rutinas.series}
                  bind:valor={b.series}
                  opciones={[1, 2, 3, 4, 5].map((v) => ({
                    valor: v,
                    etiqueta: t.rutinas.nSeries(v)
                  }))}
                />
                <MenuSelector
                  compacto
                  ariaLabel={t.rutinas.repeticiones}
                  bind:valor={b.repeticiones}
                  opciones={[1, 5, 8, 10, 12, 15, 20, 30].map((v) => ({
                    valor: v,
                    etiqueta: t.rutinas.nRepeticiones(v)
                  }))}
                />
                <MenuSelector
                  compacto
                  ariaLabel={t.rutinas.descanso}
                  bind:valor={b.descansoS}
                  opciones={[0, 30, 45, 60, 90, 120].map((v) => ({
                    valor: v,
                    etiqueta: t.rutinas.nDescanso(v)
                  }))}
                />
                <button
                  type="button"
                  class="quitar"
                  aria-label={textos.comun.quitar}
                  title={textos.comun.quitar}
                  onclick={() => (bloques = bloques.filter((x) => x !== b))}
                  ><Icon nombre="cerrar" tamano={16} /></button
                >
              </div>
            {/each}
          {/if}
        {/each}
      {/if}
      <div class="acciones">
        <button
          type="button"
          class="primario"
          disabled={acciones.ocupado || !nombre.trim() || bloques.length === 0}
          onclick={() =>
            void acciones.hacer(async () => {
              editando = await ipc.rutinaGuardar(editando, nombre, lugar, $state.snapshot(bloques));
            })}>{t.rutinas.guardar}</button
        >
        {#if editando !== null}
          {@const id = editando}
          <button
            type="button"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(async () => {
                await ipc.rutinaAlMovil(id);
                notificar.exito(t.rutinas.enviada);
              }, false)}><Icon nombre="telefono" tamano={18} />{t.rutinas.alMovil}</button
          >
          <button
            type="button"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(async () => {
                if (await ipc.rutinaExportar(id, t.rutinas.guardarArchivo))
                  notificar.exito(t.rutinas.archivoGuardado);
              }, false)}><Icon nombre="exportar" tamano={18} />{t.rutinas.exportar}</button
          >
        {/if}
      </div>
    </section>

    <section class="panel">
      <div class="cabecera-panel">
        <h2>{zona ? t.rutinas.ejerciciosDe(nombresZona[zona]) : t.rutinas.ejercicios}</h2>
        <label class="buscar"
          ><Icon nombre="buscar" tamano={18} /><input
            type="search"
            bind:value={consulta}
            maxlength="80"
            placeholder={t.rutinas.buscar}
            aria-label={t.rutinas.buscar}
          /></label
        >
      </div>
      <EstadoCarga
        cargando={catalogo.cargando && !catalogo.datos}
        fallo={catalogo.fallo}
        reintentar={() => (consulta = consulta.trim())}
      />
      <div class="ejercicios">
        {#each (catalogo.datos ?? []).slice(0, limite) as e (e.id)}
          <button type="button" class="ejercicio" onclick={() => anadir(e)}>
            <span class="nombre">{e.nombre}</span>
            <small
              >{e.zonas.map((z) => nombresZona[z]).join(' · ')} · {t.niveles[
                e.nivel as keyof typeof t.niveles
              ] ?? e.nivel}</small
            >
            <span class="mas"><Icon nombre="mas" tamano={16} /></span>
          </button>
        {/each}
      </div>
      {#if (catalogo.datos?.length ?? 0) > limite}
        <div class="pie-seccion">
          <button type="button" class="contorno" onclick={() => (limite += 24)}
            >{t.rutinas.verMas}</button
          >
        </div>
      {/if}
      <p class="ayuda">{t.rutinas.fuente}</p>
    </section>
  </div>

  <aside class="panel equilibrio" aria-label={t.rutinas.equilibrio}>
    <h2>{t.rutinas.equilibrio}</h2>
    <MapaCorporal
      etiqueta={t.rutinas.mapa}
      nombres={nombresZona}
      {intensidad}
      seleccion={zona}
      onelegir={(z) => (zona = zona === z ? null : z)}
    />
    {#if analisis}
      <p class="ayuda tabular">{t.rutinas.empujeTiron(analisis.empuje, analisis.tiron)}</p>
      {#each analisis.avisos as a (a)}
        <p class="aviso">
          <Icon nombre="informacion" tamano={16} />{t.avisosRutina[
            a as keyof typeof t.avisosRutina
          ]}
        </p>
      {/each}
    {/if}
  </aside>
</div>

<section class="panel">
  <h2>{t.rutinas.guardadas}</h2>
  <EstadoCarga
    cargando={guardadas.cargando && !guardadas.datos}
    fallo={guardadas.fallo}
    reintentar={() => void guardadas.cargar(ipc.rutinas)}
  />
  {#each guardadas.datos ?? [] as r (r.id)}
    <div class="fila">
      <button type="button" class="enlace-rutina" onclick={() => editar(r)}>
        <strong>{r.nombre}</strong>
        <small class="tabular"
          >{t.rutinas.resumen(
            r.bloques.length,
            r.analisis.minutosPorDia.filter((m) => m > 0).length
          )}</small
        >
      </button>
      <BotonEliminar eliminar={() => ipc.rutinaBorrar(r.id)} />
    </div>
  {:else}
    <p class="ayuda">{t.rutinas.ningunaGuardada}</p>
  {/each}
</section>

<style>
  /* Constructor y catálogo en la columna principal; el equilibrio acompaña fijo a
     la derecha, sin dejar huecos bajo el constructor. */
  .columna {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    min-width: 0;
  }
  .columna :global(.panel) {
    margin-bottom: 0;
  }
  .equilibrio {
    position: sticky;
    top: 0;
  }
  .rutinas {
    display: grid;
    grid-template-columns: minmax(0, 1.8fr) minmax(16rem, 1fr);
    align-items: start;
    gap: var(--sc-espacio-5);
    align-items: start;
  }
  .lugar {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-4);
  }
  .rotulo {
    font-size: var(--sc-texto-sm);
  }
  h3 {
    display: flex;
    justify-content: space-between;
    margin: var(--sc-espacio-4) 0 var(--sc-espacio-2);
  }
  h3 small {
    color: var(--m3c-on-surface-variant);
    font-weight: 500;
  }
  .bloque {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto auto;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-2) 0;
  }
  .bloque .nombre {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .quitar {
    width: 2.25rem;
    min-height: 2.25rem;
    padding: 0;
    display: grid;
    place-items: center;
    background: transparent;
  }
  .equilibrio {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .aviso {
    display: flex;
    gap: var(--sc-espacio-2);
    align-items: flex-start;
    align-self: stretch;
    margin: var(--sc-espacio-2) 0 0;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: color-mix(in srgb, var(--sc-advertencia, var(--m3c-tertiary)) 14%, transparent);
    font-size: var(--sc-texto-sm);
  }
  .aviso :global(svg) {
    flex-shrink: 0;
    margin-top: 0.125rem;
  }
  .cabecera-panel {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    flex-wrap: wrap;
    margin-bottom: var(--sc-espacio-3);
  }
  .cabecera-panel h2 {
    margin: 0;
  }
  .buscar {
    flex-direction: row;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-height: 2.5rem;
    padding: 0 var(--sc-espacio-3);
    border-radius: var(--nb-radio-busqueda);
    background: var(--m3c-surface-container-high);
  }
  .buscar input {
    border: 0;
    background: transparent;
    padding: 0;
  }
  .ejercicios {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr));
    gap: var(--sc-espacio-2);
  }
  .ejercicio {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.125rem;
    padding: var(--sc-espacio-3) 2.5rem var(--sc-espacio-3) var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
    text-align: left;
  }
  .ejercicio small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }
  .mas {
    position: absolute;
    right: var(--sc-espacio-3);
    top: 50%;
    translate: 0 -50%;
    color: var(--m3c-primary);
  }
  .enlace-rutina {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    background: transparent;
    text-align: left;
  }
  .enlace-rutina small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .rutinas {
    grid-template-columns: 1fr;
  }
</style>
