<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import { busquedaGlobal } from '#lib/core/busqueda.svelte.ts';
  import ListaPaginada from '#lib/ui/ListaPaginada.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import TarjetasRutina from '#lib/ui/escritorio/TarjetasRutina.svelte';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import MapaCorporal from '#lib/ui/escritorio/MapaCorporal.svelte';

  const acciones = new Acciones();
  const guardadas = new Recurso<ipc.Rutina[]>();
  let editor = $state(false);
  let sesion = $state(0);
  let pagina = $state(0);
  let reintento = $state(0);
  const catalogo = new Recurso<ipc.Ejercicio[]>();
  const consulta = $derived(busquedaGlobal.ejercicios);
  let zona = $state<ipc.Zona | null>(null);
  let soloCasa = $state(true);
  let dia = $state(1);
  let editando = $state<number | null>(null);
  let nombre = $state('');
  let lugar = $state<'casa' | 'gimnasio'>('casa');
  let bloques = $state<ipc.Bloque[]>([]);
  /** Lo último abierto o guardado: dice si salir perdería algo. */
  let guardado = $state('');
  const huella = () => JSON.stringify([nombre, lugar, bloques]);
  const conCambios = $derived(huella() !== guardado);
  const guardable = $derived(nombre.trim() !== '' && bloques.length > 0);
  let saliendo = $state(false);
  let nombres = $state<Record<string, string>>({});
  /** Los que se sostienen: su cifra son segundos. */
  let porTiempo = $state<Record<string, boolean>>({});
  const lecturaAnalisis = new Recurso<ipc.Analisis>();
  const analisis = $derived(lecturaAnalisis.datos);
  let pendiente = $state(false);
  let reintentoAnalisis = $state(0);

  $effect(() => {
    if (editor) return;
    void cambios.version;
    void guardadas.cargar(ipc.rutinas);
    return () => guardadas.cancelar();
  });
  $effect(() => {
    if (!editor) return;
    void reintento;
    pagina = 0;
    const filtro: ipc.FiltroEjercicios = {
      consulta: consulta.trim() || null,
      zona,
      nivel: null,
      soloCasa
    };
    // Escribir no consulta por cada tecla: se espera una pausa breve, como en Comida.
    const espera = setTimeout(
      () => void catalogo.cargar(() => ipc.ejercicios(filtro), JSON.stringify(filtro)),
      filtro.consulta ? 170 : 0
    );
    return () => {
      clearTimeout(espera);
      catalogo.cancelar();
    };
  });
  $effect(() => {
    const activa = sesion;
    const copia = $state.snapshot(bloques);
    void reintentoAnalisis;
    const hayBloques = editor && copia.length > 0;
    pendiente = hayBloques;
    if (!hayBloques) {
      lecturaAnalisis.reiniciar();
      return;
    }
    const espera = setTimeout(() => {
      pendiente = false;
      void lecturaAnalisis.cargar(() => ipc.rutinaAnalizar(copia), activa);
    }, 150);
    return () => {
      clearTimeout(espera);
      lecturaAnalisis.cancelar();
    };
  });
  onDestroy(() => {
    guardadas.cancelar();
    catalogo.cancelar();
    lecturaAnalisis.cancelar();
  });

  function anadir(e: ipc.Ejercicio) {
    if (bloques.length >= 60) return;
    nombres[e.id] = e.nombre;
    porTiempo[e.id] = e.porTiempo;
    bloques.push({
      ejercicio: e.id,
      dia,
      series: 3,
      repeticiones: e.porTiempo ? 30 : 10,
      descansoS: 60
    });
  }
  /** Las cifras que se ofrecen y la que ya tenía, aunque venga de otra versión. */
  const cantidades = (b: ipc.Bloque) =>
    [
      ...new Set([
        ...(porTiempo[b.ejercicio] ? [15, 20, 30, 45, 60, 90] : [1, 5, 8, 10, 12, 15, 20, 30]),
        b.repeticiones
      ])
    ].sort((x, y) => x - y);
  function prepararEditor() {
    sesion += 1;
    lecturaAnalisis.reiniciar();
    editor = true;
    dia = 1;
    zona = null;
  }
  async function guardar() {
    const antes = huella();
    editando = await ipc.rutinaGuardar(editando, nombre, lugar, $state.snapshot(bloques));
    guardado = antes;
    return editando;
  }
  /** Enviar o exportar toma lo guardado: con cambios a la vista, primero se guardan. */
  const alDia = async (id: number) => (conCambios ? guardar() : id);
  function volver() {
    if (conCambios) saliendo = true;
    else cerrarEditor();
  }
  function cerrarEditor() {
    saliendo = false;
    sesion += 1;
    lecturaAnalisis.reiniciar();
    editor = false;
  }
  function editar(r: ipc.Rutina) {
    prepararEditor();
    editando = r.id;
    nombre = r.nombre;
    lugar = r.lugar === 'gimnasio' ? 'gimnasio' : 'casa';
    soloCasa = lugar === 'casa';
    dia = r.bloques[0]?.bloque.dia ?? 1;
    bloques = r.bloques.map((b) => ({ ...b.bloque }));
    for (const b of r.bloques) {
      nombres[b.bloque.ejercicio] = b.nombre;
      porTiempo[b.bloque.ejercicio] = b.porTiempo;
    }
    guardado = huella();
  }
  function nueva() {
    prepararEditor();
    lugar = 'casa';
    soloCasa = true;
    editando = null;
    nombre = '';
    bloques = [];
    guardado = huella();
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

{#if saliendo}<DialogoConfirmar
    abierto={true}
    titulo={t.rutinas.salir}
    mensaje={t.rutinas.salirAviso}
    textoConfirmar={t.rutinas.salirConfirmar}
    destructivo
    onconfirmar={cerrarEditor}
    oncerrar={() => (saliendo = false)}
  />{/if}
{#if editor}
  <div class="ancho-estudio">
    <div class="estudio">
      <section class="panel constructor" aria-label={t.rutinas.nueva}>
        <!-- Volver vive dentro del constructor: una fila suelta sobre el estudio dejaba un hueco
           ancho sin contenido encima de las tres columnas. -->
        <Boton
          icono="izquierda"
          class="volver"
          etiqueta={t.rutinas.guardadas}
          disabled={acciones.ocupado}
          onclick={volver}
        />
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
        <div class="dias" role="group" aria-label={textos.ui.diaActivo}>
          {#each diasSemana as d (d.valor)}
            {@const cuantos = bloques.filter((b) => b.dia === d.valor).length}
            <Boton
              class={dia === d.valor ? 'dia activo' : 'dia'}
              aria-pressed={dia === d.valor}
              onclick={() => (dia = d.valor)}
              >{d.etiqueta}{#if cuantos}<span class="cuenta tabular">{cuantos}</span>{/if}</Boton
            >
          {/each}
        </div>
        {#each bloques.filter((b) => b.dia === dia) as b (b)}
          <div class="bloque">
            <div class="bloque-cabecera">
              <strong>{nombres[b.ejercicio] ?? b.ejercicio}</strong>
              <Boton
                icono="cerrar"
                aria-label={textos.comun.quitar}
                title={textos.comun.quitar}
                onclick={() => (bloques = bloques.filter((x) => x !== b))}
              />
            </div>
            <div class="parametros">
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
                ariaLabel={porTiempo[b.ejercicio] ? t.rutinas.segundos : t.rutinas.repeticiones}
                bind:valor={b.repeticiones}
                opciones={cantidades(b).map((v) => ({
                  valor: v,
                  etiqueta: porTiempo[b.ejercicio]
                    ? t.rutinas.nSegundos(v)
                    : t.rutinas.nRepeticiones(v)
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
            </div>
          </div>
        {:else}
          <EstadoVacio titulo={t.rutinas.vacia} texto={t.espacios.rutinaVaciaSub} icono="pesa" />
        {/each}
        {#if analisis}
          <p class="ayuda">{t.rutinas.minutos(analisis.minutosPorDia[dia - 1] ?? 0)}</p>
        {/if}
        <div class="acciones">
          <Boton
            type="button"
            variante="primario"
            disabled={acciones.ocupado || !guardable}
            onclick={() => void acciones.hacer(async () => void (await guardar()))}
            >{t.rutinas.guardar}</Boton
          >
          {#if editando !== null}
            {@const id = editando}
            <Boton
              type="button"
              icono="telefono"
              disabled={acciones.ocupado || !guardable}
              onclick={() =>
                void acciones.hacer(async () => {
                  await ipc.rutinaAlMovil(await alDia(id));
                  notificar.exito(t.rutinas.enviada);
                }, false)}>{t.rutinas.alMovil}</Boton
            >
            <Boton
              type="button"
              icono="exportar"
              disabled={acciones.ocupado || !guardable}
              onclick={() =>
                void acciones.hacer(async () => {
                  if (await ipc.rutinaExportar(await alDia(id), t.rutinas.guardarArchivo))
                    notificar.exito(t.rutinas.archivoGuardado);
                }, false)}>{t.rutinas.exportar}</Boton
            >
          {/if}
        </div>
      </section>

      <section class="panel catalogo" aria-labelledby="titulo-catalogo">
        <div class="cabecera-panel">
          <h2 id="titulo-catalogo">
            {zona ? t.rutinas.ejerciciosDe(nombresZona[zona]) : t.rutinas.ejercicios}
          </h2>
          {#if zona}<Boton class="chip activo" icono="cerrar" onclick={() => (zona = null)}
              >{nombresZona[zona]}</Boton
            >{/if}
        </div>
        <p class="ayuda">
          {consulta.trim() ? t.espacios.resultadosDe(consulta.trim()) : t.espacios.buscaArriba}
        </p>
        <EstadoCarga
          cargando={catalogo.cargando && !catalogo.datos}
          fallo={catalogo.fallo}
          reintentar={() => (reintento += 1)}
        />
        <ListaPaginada elementos={catalogo.datos ?? []} limite={10} bind:indice={pagina}>
          {#snippet contenido(resultados)}
            <div class="ejercicios">
              {#each resultados as e (e.id)}
                <Boton
                  type="button"
                  class="ejercicio"
                  disabled={bloques.length >= 60}
                  aria-label={t.espacios.anadirEjercicio(e.nombre)}
                  onclick={() => anadir(e)}
                >
                  <span class="nombre">{e.nombre}</span>
                  <small
                    >{e.zonas.map((z) => nombresZona[z]).join(' · ')} · {t.niveles[
                      e.nivel as keyof typeof t.niveles
                    ] ?? e.nivel}</small
                  >
                  <span class="mas"><Icon nombre="mas" tamano={16} /></span>
                </Boton>
              {/each}
            </div>
          {/snippet}
        </ListaPaginada>
        <p class="ayuda">{t.rutinas.fuente}</p>
      </section>

      <aside class="panel equilibrio" aria-labelledby="titulo-equilibrio">
        <h2 id="titulo-equilibrio">{t.rutinas.equilibrio}</h2>
        <p class="ayuda">{t.espacios.tocaMusculo}</p>
        <MapaCorporal
          etiqueta={t.rutinas.mapa}
          nombres={nombresZona}
          {intensidad}
          seleccion={zona}
          onelegir={(z) => (zona = zona === z ? null : z)}
        />
        {#if pendiente || lecturaAnalisis.cargando}<p class="ayuda" role="status">
            {textos.ui.actualizandoAnalisis}
          </p>{/if}
        <EstadoCarga
          cargando={false}
          fallo={lecturaAnalisis.fallo}
          reintentar={() => (reintentoAnalisis += 1)}
        />
        {#if analisis}
          {@const total = Math.max(1, analisis.empuje + analisis.tiron)}
          <div class="balanza" aria-label={t.rutinas.empujeTiron(analisis.empuje, analisis.tiron)}>
            <div class="balanza-pista">
              <span class="empuje" style:width={`${(analisis.empuje / total) * 100}%`}></span>
            </div>
            <div class="balanza-leyenda tabular">
              <span>{t.espacios.empuje} · {analisis.empuje}</span>
              <span>{t.espacios.tiron} · {analisis.tiron}</span>
            </div>
          </div>
          {#each analisis.avisos as a (a)}
            <p class="aviso">
              <Icon nombre="informacion" tamano={16} />{t.avisosRutina[
                a as keyof typeof t.avisosRutina
              ]}
            </p>
          {/each}
        {:else}
          <p class="ayuda">{t.rutinas.vaciaSub}</p>
        {/if}
      </aside>
    </div>
  </div>
{:else}
  <section class="panel">
    <div class="cabecera-panel">
      <h2>{t.rutinas.guardadas}</h2>
      <Boton variante="primario" icono="mas" etiqueta={t.rutinas.nueva} onclick={nueva} />
    </div>
    <EstadoCarga
      cargando={guardadas.cargando && !guardadas.datos}
      fallo={guardadas.fallo}
      reintentar={() => void guardadas.cargar(ipc.rutinas)}
    />
    {#if guardadas.datos}
      <TarjetasRutina
        rutinas={guardadas.datos}
        oneditar={editar}
        onanadir={(nombreLista, lista) =>
          acciones.hacer(async () => {
            await ipc.rutinaGuardar(null, nombreLista, 'casa', [...lista]);
            notificar.exito(x.plantillas.anadida(nombreLista));
          }, false)}
        ocupado={acciones.ocupado}
      />
    {/if}
  </section>
{/if}

<style>
  .constructor :global(.volver) {
    align-self: flex-start;
  }
  .estudio {
    align-items: start;
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--sc-espacio-4);
  }
  .estudio > :global(.panel) {
    margin-bottom: 0;
    min-width: 0;
  }
  .constructor {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  .lugar {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .rotulo {
    font-size: var(--sc-texto-sm);
  }
  .dias {
    padding-top: var(--sc-espacio-2);
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 0.25rem;
  }
  .dias :global(.dia) {
    min-width: 0;
    overflow-wrap: anywhere;
    white-space: normal;
    position: relative;
    min-height: 2.25rem;
    padding: 0;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--sc-radio-md);
    background: transparent;
    font-size: var(--sc-texto-xs);
    font-weight: 600;
  }
  /* El día elegido usa el acento: con el fondo tonal se confundía con la tarjeta. */
  .dias :global(.dia.activo) {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .dias :global(.dia.activo .cuenta) {
    background: var(--m3c-on-primary);
    color: var(--m3c-primary);
  }
  .cuenta {
    position: absolute;
    top: -0.35rem;
    right: -0.2rem;
    min-width: 1rem;
    padding: 0 0.2rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font-size: var(--sc-texto-xs);
    line-height: 1rem;
  }
  .bloque {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
    overflow-wrap: anywhere;
  }
  .bloque-cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-2);
  }
  .bloque-cabecera :global(button) {
    min-height: 1.75rem;
    width: 1.75rem;
    padding: 0;
    display: grid;
    place-items: center;
    border: none;
    background: transparent;
  }
  .parametros {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-1);
  }
  .equilibrio {
    position: static;
    align-self: start;
    top: 0;
  }
  .equilibrio h2 {
    margin-top: 0;
  }
  .balanza {
    margin-top: var(--sc-espacio-3);
  }
  .balanza-pista {
    height: 0.5rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-info);
    overflow: hidden;
  }
  .empuje {
    display: block;
    height: 100%;
    background: var(--sc-ok);
  }
  .balanza-leyenda {
    display: flex;
    justify-content: space-between;
    margin-top: var(--sc-espacio-1);
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
  .aviso {
    display: flex;
    gap: var(--sc-espacio-2);
    align-items: flex-start;
    margin: var(--sc-espacio-2) 0 0;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: color-mix(in srgb, var(--sc-aviso) 14%, transparent);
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
    margin-block-end: var(--sc-espacio-3);
  }
  .cabecera-panel h2 {
    margin: 0;
  }
  .cabecera-panel :global(.chip) {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    min-height: 2rem;
    border: none;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .ejercicios {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr));
    display: grid;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-2);
  }
  .ejercicios :global(.ejercicio) {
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
  .ejercicios small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }
  .mas {
    position: absolute;
    right: var(--sc-espacio-3);
    top: 50%;
    translate: 0 -50%;
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .ancho-estudio {
    container: estudio / inline-size;
  }
  @container estudio (min-width: 40rem) {
    .estudio {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .equilibrio {
      grid-column: 1 / -1;
    }
  }
  /* Tres columnas solo cuando la central tiene sitio para los siete días sin
     apretarlos; entre 40 y 70rem se queda en dos columnas. */
  @container estudio (min-width: 70rem) {
    .estudio {
      grid-template-columns: minmax(15rem, 1fr) minmax(24rem, 1.4fr) minmax(14rem, 0.9fr);
    }
    .equilibrio {
      grid-column: auto;
      position: sticky;
    }
  }
</style>
