<!--
  @component
  Cocina, dentro del espacio Nutrición: filtros y despensa a la izquierda, la
  parrilla de recetas a la derecha y, al abrir una receta, su panel de lectura y
  cocina junto a la parrilla, sin desmontarla. La búsqueda es la de la barra
  superior (`busquedaGlobal.recetas`).
-->
<script lang="ts">
  import ListaPaginada from '#lib/ui/ListaPaginada.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import { onDestroy, tick } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { busquedaGlobal } from '#lib/core/busqueda.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import TarjetaReceta from '#lib/ui/escritorio/TarjetaReceta.svelte';

  const acciones = new Acciones();
  const recetas = new Recurso<ipc.RecetaCatalogo[]>();
  const ingredientes = new Recurso<ipc.IngredienteDespensa[]>();
  const detalle = new Recurso<ipc.DetalleReceta>();
  let momento = $state<string>('todos');
  let maxMinutos = $state<number>(0);
  let maxDificultad = $state<number>(0);
  let maxCosto = $state<number>(0);
  let minProteina = $state<number>(0);
  let porDespensa = $state(false);
  let categoria = $state<string>('proteinas');
  let seleccion = $state<ipc.RecetaCatalogo | null>(null);
  let pagina = $state(0);
  let claveFiltro = '';
  let escala = $state(1);
  let racionesComidas = $state(1);
  let momentoElegido = $state<string | null>(null);
  let panel = $state<HTMLElement | null>(null);
  const abierta = $derived(detalle.datos);

  const filtro = $derived<ipc.FiltroRecetas>({
    consulta: busquedaGlobal.recetas.trim() || null,
    momento: momento === 'todos' ? null : momento,
    maxMinutos: maxMinutos || null,
    minProteina: minProteina || null,
    maxKcal: null,
    maxDificultad: maxDificultad || null,
    maxCosto: maxCosto || null,
    porDespensa
  });

  $effect(() => {
    void cambios.version;
    const f = filtro;
    const clave = JSON.stringify(f);
    if (clave !== claveFiltro) {
      pagina = 0;
      recetas.reiniciar();
    }
    claveFiltro = clave;
    const espera = setTimeout(() => void recetas.cargar(() => ipc.cocinaRecetas(f), clave), 150);
    return () => {
      clearTimeout(espera);
      recetas.cancelar();
    };
  });
  $effect(() => {
    void cambios.version;
    void ingredientes.cargar(ipc.cocinaIngredientes);
    return () => ingredientes.cancelar();
  });

  async function abrir(receta: ipc.RecetaCatalogo, nueva: number) {
    if (seleccion?.id !== receta.id) {
      racionesComidas = 1;
      momentoElegido = null;
      temporizadores = {};
    }
    seleccion = receta;
    escala = nueva;
    void cargarDetalle(receta.id, nueva);
    await tick();
    panel?.focus({ preventScroll: true });
  }
  function cargarDetalle(id: string, nueva: number) {
    return detalle.cargar(() => ipc.cocinaReceta(id, nueva), `${id}:${nueva}`);
  }
  async function cerrar() {
    const id = seleccion?.id;
    detalle.cancelar();
    seleccion = null;
    await tick();
    if (id)
      document
        .querySelector<HTMLButtonElement>(`[data-receta="${CSS.escape(id)}"] button`)
        ?.focus({ preventScroll: true });
  }

  // Temporizadores del modo cocina: uno por paso, corren en paralelo.
  interface Temporizador {
    restante: number;
    corriendo: boolean;
  }
  let temporizadores = $state<Record<number, Temporizador>>({});
  let reloj: ReturnType<typeof setInterval> | undefined;
  function asegurarReloj() {
    if (reloj) return;
    reloj = setInterval(() => {
      let alguno = false;
      for (const [k, v] of Object.entries(temporizadores)) {
        if (!v.corriendo) continue;
        alguno = true;
        v.restante -= 1;
        if (v.restante <= 0) {
          v.restante = 0;
          v.corriendo = false;
          notificar.informacion(t.cocina.temporizadorListo(Number(k) + 1));
        }
      }
      if (!alguno && reloj) {
        clearInterval(reloj);
        reloj = undefined;
      }
    }, 1000);
  }
  function alternarTemporizador(indice: number, minutos: number) {
    const actual = temporizadores[indice];
    if (!actual || actual.restante === 0) {
      temporizadores[indice] = { restante: minutos * 60, corriendo: true };
    } else {
      actual.corriendo = !actual.corriendo;
    }
    asegurarReloj();
  }
  const mmss = (s: number) =>
    `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
  onDestroy(() => {
    if (reloj) clearInterval(reloj);
    recetas.cancelar();
    ingredientes.cancelar();
    detalle.cancelar();
  });

  const grupos = $derived(
    (ingredientes.datos ?? []).reduce<Record<string, ipc.IngredienteDespensa[]>>((g, i) => {
      (g[i.categoria] ??= []).push(i);
      return g;
    }, {})
  );
  const marcados = $derived((ingredientes.datos ?? []).filter((i) => i.enDespensa).length);
  const categorias = $derived(
    Object.keys(grupos).map((c) => ({
      valor: c,
      etiqueta: t.categorias[c as keyof typeof t.categorias] ?? c
    }))
  );
  const enCategoria = $derived(grupos[categoria] ?? Object.values(grupos)[0] ?? []);
  const hayFiltros = $derived(
    momento !== 'todos' || maxMinutos || minProteina || maxDificultad || maxCosto || porDespensa
  );
</script>

<div class="cocina" class:con-detalle={seleccion !== null}>
  <aside class="filtros" aria-label={t.espacios.filtros}>
    <section class="panel">
      <div class="cabecera-panel">
        <h2>{t.espacios.filtros}</h2>
        {#if hayFiltros}<Boton
            variante="texto"
            onclick={() => {
              momento = 'todos';
              maxMinutos = 0;
              minProteina = 0;
              maxDificultad = 0;
              maxCosto = 0;
              porDespensa = false;
            }}>{t.espacios.limpiarFiltros}</Boton
          >{/if}
      </div>
      <div class="chips" role="group" aria-label={textos.ui.momento}>
        {#each [{ valor: 'todos', etiqueta: t.cocina.todos }, ...Object.entries(textos.comidas).map( ([valor, etiqueta]) => ({ valor, etiqueta }) )] as o (o.valor)}<Boton
            class={momento === o.valor ? 'chip activo' : 'chip'}
            aria-pressed={momento === o.valor}
            onclick={() => (momento = o.valor)}>{o.etiqueta}</Boton
          >{/each}
      </div>
      <MenuSelector
        rotulo={t.cocina.tiempo}
        bind:valor={maxMinutos}
        opciones={[0, 10, 20, 30, 45].map((v) => ({
          valor: v,
          etiqueta: v ? t.cocina.hasta(v) : t.cocina.cualquiera
        }))}
      />
      <MenuSelector
        rotulo={t.cocina.proteina}
        bind:valor={minProteina}
        opciones={[0, 15, 25, 35].map((v) => ({
          valor: v,
          etiqueta: v ? t.cocina.alMenos(v) : t.cocina.cualquiera
        }))}
      />
      <MenuSelector
        rotulo={t.cocina.dificultad}
        bind:valor={maxDificultad}
        opciones={[
          { valor: 0, etiqueta: t.cocina.cualquiera },
          { valor: 1, etiqueta: t.cocina.facil },
          { valor: 2, etiqueta: t.cocina.media }
        ]}
      />
      <MenuSelector
        rotulo={t.cocina.presupuesto}
        bind:valor={maxCosto}
        opciones={[
          { valor: 0, etiqueta: t.cocina.cualquiera },
          { valor: 1, etiqueta: t.cocina.economica },
          { valor: 2, etiqueta: t.cocina.moderada }
        ]}
      />
    </section>
    <section class="panel nevera">
      <div class="cabecera-panel">
        <h2><Icon nombre="nevera" tamano={18} />{t.cocina.queHay}</h2>
        <span class="ayuda">{t.cocina.marcados(marcados)}</span>
      </div>
      <label class="check"
        ><input type="checkbox" bind:checked={porDespensa} />{t.espacios.ordenarPorCasa}</label
      >
      <EstadoCarga
        cargando={ingredientes.cargando && !ingredientes.datos}
        fallo={ingredientes.fallo}
        reintentar={() => void ingredientes.cargar(ipc.cocinaIngredientes)}
      />
      {#if categorias.length}
        <MenuSelector
          rotulo={t.espacios.categoria}
          valor={grupos[categoria] ? categoria : (categorias[0]?.valor ?? categoria)}
          onchange={(v) => (categoria = v)}
          opciones={categorias}
        />
        <div class="chips">
          {#each enCategoria as i (i.clave)}
            <Boton
              type="button"
              class={i.enDespensa ? 'chip activo' : 'chip'}
              aria-pressed={i.enDespensa}
              disabled={acciones.ocupado}
              onclick={() =>
                void acciones.hacer(() => ipc.cocinaDespensa(i.clave, !i.enDespensa), false)}
              >{#if i.enDespensa}<Icon nombre="comprobado" tamano={14} />{/if}{i.nombre}</Boton
            >
          {/each}
        </div>
      {/if}
    </section>
  </aside>

  <section class="parrilla" aria-label={t.cocina.recetas}>
    <EstadoCarga
      cargando={recetas.cargando && !recetas.datos}
      fallo={recetas.fallo}
      reintentar={() =>
        void recetas.cargar(() => ipc.cocinaRecetas(filtro), JSON.stringify(filtro))}
    />
    {#if recetas.datos && !recetas.fallo}
      {#if recetas.datos.length === 0}
        <EstadoVacio titulo={t.cocina.sinRecetas} />
      {:else}
        <ListaPaginada elementos={recetas.datos} limite={seleccion ? 8 : 12} bind:indice={pagina}>
          {#snippet contenido(resultados)}
            <div class="rejilla">
              {#each resultados as r (r.id)}
                <div class="celda" class:elegida={seleccion?.id === r.id}>
                  <TarjetaReceta
                    receta={r}
                    nevera={porDespensa || marcados > 0}
                    onabrir={() => void abrir(r, 1)}
                  />
                </div>
              {/each}
            </div>
          {/snippet}
        </ListaPaginada>
      {/if}
    {/if}
  </section>

  {#if seleccion}
    <section
      class="panel detalle"
      aria-label={t.espacios.panelCocina}
      tabindex="-1"
      bind:this={panel}
    >
      <header class="cabecera-detalle">
        <div>
          <h2>{seleccion.nombre}</h2>
          <p class="ayuda tabular">
            {t.cocina.resumenReceta(seleccion.minutos, seleccion.raciones * escala)} ·
            {numero(seleccion.kcal)}
            {textos.unidades.kcal} ·
            {numero(seleccion.proteina, 1)}
            {textos.unidades.g}
            {t.cocina.proteinaCorta}
            {t.cocina.porRacion}
          </p>
        </div>
        <Boton
          icono="cerrar"
          aria-label={t.espacios.cerrarPanel}
          title={t.espacios.cerrarPanel}
          onclick={() => void cerrar()}
        />
      </header>
      <div class="raciones">
        <span class="rotulo">{textos.ui.racionesPreparadas}</span>
        <Segmentado
          etiqueta={textos.ui.racionesPreparadas}
          valor={escala}
          deshabilitado={acciones.ocupado}
          opciones={[1, 2, 4].map((v) => ({
            valor: v,
            etiqueta: numero(v * (seleccion?.raciones ?? 1))
          }))}
          onchange={(v) => seleccion && void abrir(seleccion, v)}
        />
      </div>
      <EstadoCarga
        cargando={detalle.cargando}
        fallo={detalle.fallo}
        reintentar={() => seleccion && void cargarDetalle(seleccion.id, escala)}
      />
      {#if abierta}
        {@const r = abierta.receta}
        <h3>{t.cocina.ingredientes}</h3>
        <div class="ingredientes">
          {#each abierta.ingredientes as i (i.clave)}
            <div class="ingrediente">
              <span class="marca" class:hay={i.enDespensa}
                ><Icon nombre={i.enDespensa ? 'comprobado' : 'compra'} tamano={14} /></span
              >
              <span class="nombre">{i.nombre}</span>
              <strong class="tabular">{numero(i.gramos)} {textos.unidades.g}</strong>
            </div>
          {/each}
        </div>
        <h3>{t.espacios.pasos}</h3>
        <ol class="pasos">
          {#each abierta.pasos as paso, indice (indice)}
            {@const tm = temporizadores[indice]}
            <li class="paso">
              <span class="numero tabular">{indice + 1}</span>
              <p>{paso.texto}</p>
              {#if paso.minutos > 0}
                <Boton
                  type="button"
                  class={tm?.corriendo ? 'temporizador corriendo' : 'temporizador'}
                  aria-label={t.cocina.temporizador(indice + 1)}
                  onclick={() => alternarTemporizador(indice, paso.minutos)}
                  ><Icon nombre="temporizador" tamano={16} /><span class="tabular"
                    >{tm ? mmss(tm.restante) : mmss(paso.minutos * 60)}</span
                  ></Boton
                >
              {/if}
            </li>
          {/each}
        </ol>
        <div class="registrar">
          <h3>{t.cocina.comiEsto}</h3>
          <div class="acciones">
            <MenuSelector
              rotulo={textos.ui.racionesConsumidas}
              valor={racionesComidas}
              opciones={[0.5, 1, 1.5, 2].map((v) => ({ valor: v, etiqueta: `${numero(v, 1)}` }))}
              onchange={(v) => (racionesComidas = v)}
            />
            <MenuSelector
              rotulo={textos.ui.momento}
              valor={momentoElegido ?? r.momento}
              onchange={(valor) => (momentoElegido = valor)}
              opciones={Object.entries(textos.comidas).map(([valor, etiqueta]) => ({
                valor,
                etiqueta
              }))}
            />
            <Boton
              type="button"
              variante="primario"
              icono="mas"
              disabled={acciones.ocupado}
              onclick={() =>
                void acciones.hacer(() =>
                  ipc.cocinaRegistrar(r.id, racionesComidas, momentoElegido ?? r.momento)
                )}>{t.cocina.registrar}</Boton
            >
          </div>
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .cocina {
    align-items: start;
    display: grid;
    grid-template-columns: minmax(15.5rem, 17.5rem) minmax(0, 1fr);
    gap: var(--sc-espacio-4);
  }
  .cocina.con-detalle {
    grid-template-columns: minmax(0, 1fr) minmax(22rem, 1.15fr);
  }
  .cocina.con-detalle .filtros {
    display: none;
  }
  .filtros {
    align-self: start;
    position: sticky;
    top: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    min-width: 0;
  }
  .filtros :global(.panel),
  .detalle {
    align-self: start;
    margin-bottom: 0;
  }
  .filtros section {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
    min-width: 0;
  }
  .cabecera-panel {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-2);
  }
  .cabecera-panel h2 {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin: 0;
    font-size: var(--sc-texto-md);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .chips :global(.chip) {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    max-width: 100%;
    min-height: 2rem;
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
    border: none;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container);
    font-weight: 500;
    font-size: var(--sc-texto-sm);
    white-space: normal;
    text-align: left;
  }
  .chips :global(.chip.activo),
  .chips :global(.chip.activo:hover:not(:disabled)) {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .rejilla {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-3);
  }
  .celda {
    display: flex;
    flex-direction: column;
    min-width: 0;
    height: 100%;
  }
  .celda > :global(*) {
    flex: 1 1 auto;
    height: 100%;
  }
  .celda.elegida {
    border-radius: var(--nb-radio-tarjeta);
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
  .detalle {
    position: sticky;
    top: 0;
    max-height: calc(100vh - 7.5rem);
    overflow-y: auto;
  }
  .cabecera-detalle {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .cabecera-detalle h2 {
    margin: 0 0 var(--sc-espacio-1);
  }
  .raciones {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
    margin: var(--sc-espacio-3) 0;
  }
  .rotulo {
    font-size: var(--sc-texto-sm);
    color: var(--m3c-on-surface-variant);
  }
  .detalle h3 {
    margin: var(--sc-espacio-3) 0 var(--sc-espacio-1);
    font-size: var(--sc-texto-md);
  }
  .ingredientes {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    display: grid;
    gap: 0 var(--sc-espacio-4);
  }
  .ingrediente {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-1) 0;
    font-size: var(--sc-texto-sm);
  }
  .ingrediente .nombre {
    flex: 1;
    min-width: 0;
  }
  .marca {
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
  }
  .marca.hay {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .pasos {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .paso {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  .paso p {
    margin: 0;
    line-height: 1.5;
  }
  .numero {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    font-weight: 700;
  }
  .paso :global(.temporizador) {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    min-width: 5.5rem;
    justify-content: center;
  }
  .paso :global(.temporizador.corriendo) {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .registrar {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-2);
    padding-top: var(--sc-espacio-3);
    border-top: 1px solid var(--m3c-outline-variant);
  }
  .registrar h3 {
    margin: 0;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .cocina,
  :global(.carcasa:not([data-ancho='amplio'])) .cocina.con-detalle {
    grid-template-columns: 1fr;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .filtros,
  :global(.carcasa:not([data-ancho='amplio'])) .detalle {
    position: static;
    max-height: none;
  }
  .parrilla {
    container: recetas / inline-size;
  }
  :global(.carcasa[data-ancho='medio']) .filtros {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-items: start;
  }
  @container recetas (min-width: 28rem) {
    .rejilla {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @container recetas (min-width: 40rem) {
    .rejilla {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
  @container recetas (min-width: 58rem) {
    .rejilla {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
</style>
