<!--
  @component
  Plan y compra, dentro del espacio Nutrición: la semana en siete columnas y, debajo,
  la lista de la compra como tabla por categoría con el precio por kilo en la propia
  fila y el total estimado vivo al lado.
-->
<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import ListaPaginada from '#lib/ui/ListaPaginada.svelte';
  import { onDestroy, untrack } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { diaLocal, numero } from '#lib/core/dia.ts';
  import { numeroEscrito } from '#lib/core/numero-escrito.ts';
  import { mensajeError } from '#lib/i18n/errores.ts';
  import { aScError } from '#lib/core/ipc/index.ts';
  import { textos, idioma } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';

  const MOMENTOS = ['breakfast', 'lunch', 'dinner', 'snack'] as const;
  const acciones = new Acciones();
  const plan = new Recurso<ipc.DiaPlan[]>();
  const lista = new Recurso<ipc.ListaCompra>();
  const catalogo = new Recurso<ipc.RecetaCatalogo[]>();
  let referencia = $state(diaLocal());
  let hueco = $state<{ dia: string; momento: string } | null>(null);
  let raciones = $state(1);
  let precios = $state<Record<string, string>>({});
  /** Los precios son opcionales: sin ninguno, la lista no enseña columnas vacías. */
  let anotando = $state(false);

  let consulta = $state('');
  let pagina = $state(0);
  let reintento = $state(0);
  $effect(() => {
    void cambios.version;
    const fecha = referencia;
    untrack(() => {
      void plan.cargar(() => ipc.planSemana(fecha), fecha);
      void lista.cargar(() => ipc.compraLista(fecha), fecha);
    });
    return () => {
      plan.cancelar();
      lista.cancelar();
    };
  });
  $effect(() => {
    void referencia;
    precios = {};
    hueco = null;
  });
  $effect(() => {
    const destino = hueco;
    const busqueda = consulta.trim();
    void reintento;
    void cambios.version;
    if (!destino) return;
    pagina = 0;
    const clave = JSON.stringify([destino.momento, busqueda]);
    void catalogo.cargar(
      () =>
        ipc.cocinaRecetas({
          consulta: busqueda || null,
          momento: destino.momento,
          maxMinutos: null,
          minProteina: null,
          maxKcal: null,
          maxDificultad: null,
          maxCosto: null,
          porDespensa: true
        }),
      clave
    );
    return () => catalogo.cancelar();
  });
  onDestroy(() => {
    plan.cancelar();
    lista.cancelar();
    catalogo.cancelar();
  });

  function moverSemana(dias: number) {
    const d = new Date(`${referencia}T12:00:00`);
    d.setDate(d.getDate() + dias);
    referencia = diaLocal(d);
  }
  const fechaCorta = (dia: string) =>
    new Intl.DateTimeFormat(idioma(), { weekday: 'short', day: 'numeric' }).format(
      new Date(`${dia}T12:00:00`)
    );
  /** Sin esperar a la anterior: en la tienda se marcan varias seguidas. */
  async function marcar(p: ipc.ListaCompra['productos'][number], casilla: HTMLInputElement) {
    const puesta = casilla.checked;
    try {
      await ipc.compraMarcar(lista.datos?.semana ?? '', p.clave, puesta);
    } catch (causa) {
      casilla.checked = !puesta;
      notificar.error(mensajeError(aScError(causa).code));
    }
  }
  function elegir(dia: string, momento: string) {
    hueco = { dia, momento };
    raciones = 1;
    consulta = '';
  }
  const totalSemana = $derived((plan.datos ?? []).reduce((s, d) => s + d.kcal, 0));
  const porComprar = $derived((lista.datos?.productos ?? []).filter((p) => !p.enDespensa));
  const productos = $derived(
    [...(lista.datos?.productos ?? [])].sort(
      (a, b) => Number(a.comprado || a.enDespensa) - Number(b.comprado || b.enDespensa)
    )
  );
  const hayPrecios = $derived((lista.datos?.productos ?? []).some((p) => p.precioKg !== null));
  const conPrecios = $derived(anotando || hayPrecios);
  const cuanto = (p: ipc.ListaCompra['productos'][number]) =>
    p.unidades !== null
      ? t.semana.unidades(p.unidades)
      : `${numero(p.gramos)} ${p.liquido ? textos.unidades.ml : textos.unidades.g}`;
  const pendientes = $derived(porComprar.filter((p) => !p.comprado).length);
  /** Productos agrupados por categoría, en el orden en que llegan las categorías. */
  const grupos = $derived(
    productos.reduce<Record<string, ipc.ListaCompra['productos']>>((g, p) => {
      (g[p.categoria] ??= []).push(p);
      return g;
    }, {})
  );
  /** Reparte las categorías por altura estimada en dos columnas equilibradas en escritorio. */
  const columnasCompra = $derived.by(() => {
    const izquierda: [string, ipc.ListaCompra['productos']][] = [];
    const derecha: [string, ipc.ListaCompra['productos']][] = [];
    let altoIzq = 0;
    let altoDer = 0;
    const entradas = Object.entries(grupos).sort((a, b) => b[1].length - a[1].length);
    for (const entrada of entradas) {
      const peso = entrada[1].length + 3;
      if (altoIzq <= altoDer) {
        izquierda.push(entrada);
        altoIzq += peso;
      } else {
        derecha.push(entrada);
        altoDer += peso;
      }
    }
    return derecha.length > 0 ? [izquierda, derecha] : [izquierda];
  });
  /** El mismo tope que comprueba el motor: hay monedas en que un kilo pasa de cien mil. */
  const PRECIO_MAXIMO = 1_000_000;
  function guardarPrecio(clave: string, texto: string) {
    const valor = numeroEscrito(texto);
    if (valor !== null && !(valor >= 0 && valor <= PRECIO_MAXIMO)) {
      notificar.error(mensajeError('INVALID_INPUT'));
      return;
    }
    void acciones.hacer(async () => {
      await ipc.compraPrecio(clave, valor);
      // Guardado: el campo vuelve a mostrar el precio que quedó, con su formato.
      delete precios[clave];
    }, false);
  }
  const moneda = (v: number) =>
    new Intl.NumberFormat(idioma(), { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(
      // Sin precios, la suma vacía puede llegar como -0: se muestra 0.
      v || 0
    );
</script>

<div class="barra-semana">
  <div class="navegar-semana">
    <Boton
      type="button"
      icono="izquierda"
      aria-label={t.semana.anterior}
      title={t.semana.anterior}
      onclick={() => moverSemana(-7)}
    />
    <input
      type="date"
      aria-label={textos.ui.fecha}
      value={referencia}
      onchange={(e) => {
        if (e.currentTarget.value) referencia = e.currentTarget.value;
      }}
    />
    <Boton
      type="button"
      icono="derecha"
      aria-label={t.semana.siguiente}
      title={t.semana.siguiente}
      onclick={() => moverSemana(7)}
    />
    <Boton type="button" onclick={() => (referencia = diaLocal())}>{t.semana.estaSemana}</Boton>
  </div>
  {#if plan.datos}<span class="ayuda tabular">{t.semana.totalSemana(numero(totalSemana))}</span
    >{/if}
  <Boton
    type="button"
    variante="primario"
    icono="mas"
    disabled={acciones.ocupado}
    onclick={() =>
      void acciones.hacer(async () => {
        const n = await ipc.planRellenar(referencia);
        notificar.exito(t.semana.rellenado(n));
      }, false)}>{t.semana.rellenar}</Boton
  >
</div>

<section class="panel plan" aria-labelledby="titulo-plan">
  <h2 id="titulo-plan">{t.semana.plan}</h2>
  <EstadoCarga
    cargando={plan.cargando && !plan.datos}
    fallo={plan.fallo}
    reintentar={() => void plan.cargar(() => ipc.planSemana(referencia), referencia)}
  />
  {#if plan.datos}
    <div class="semana">
      {#each plan.datos as d (d.dia)}
        <section class="dia" class:hoy={d.dia === diaLocal()} aria-label={fechaCorta(d.dia)}>
          <header>
            <strong>{fechaCorta(d.dia)}</strong><span class="tabular"
              >{numero(d.kcal)} {textos.unidades.kcal}</span
            >
          </header>
          {#each MOMENTOS as m (m)}
            {@const c = d.comidas.find((x) => x.momento === m)}
            {#if c}
              <div class="comida">
                <small>{textos.comidas[m]}</small>
                <span>{c.nombre}</span>
                <Boton
                  type="button"
                  class="quitar"
                  aria-label={t.semana.quitar(c.nombre)}
                  title={t.semana.quitar(c.nombre)}
                  disabled={acciones.ocupado}
                  onclick={() => void acciones.hacer(() => ipc.planQuitar(d.dia, m), false)}
                  ><Icon nombre="cerrar" tamano={14} /></Boton
                >
              </div>
            {:else}
              <Boton type="button" class="hueco" onclick={() => elegir(d.dia, m)}
                ><Icon nombre="mas" tamano={14} /><span class="hueco-texto"
                  >{textos.comidas[m]}</span
                ></Boton
              >
            {/if}
          {/each}
        </section>
      {/each}
    </div>
  {/if}
</section>

<div class="compra">
  {#if lista.datos && lista.datos.productos.length > 0 && hayPrecios}
    <aside class="panel totales" aria-label={t.semana.costoEstimado}>
      <div class="totales-cabecera">
        <div>
          <h2>{t.semana.costoEstimado}</h2>
          <strong class="total tabular">{moneda(lista.datos.total)}</strong>
        </div>
      </div>
      {#if lista.datos.porCategoria.length > 0}
        <div class="totales-categorias">
          {#each lista.datos.porCategoria as c (c.categoria)}
            <div class="fila">
              <span>{t.categorias[c.categoria]}</span><strong class="tabular"
                >{moneda(c.costo)}</strong
              >
            </div>
          {/each}
        </div>
      {/if}
      <p class="ayuda totales-pie">
        {[
          lista.datos.sinPrecio > 0 ? t.semana.sinPrecio(lista.datos.sinPrecio) : '',
          lista.datos.deCapital > 0
            ? t.semana.deCapital(lista.datos.deCapital, lista.datos.monedaCapital ?? '')
            : '',
          t.semana.capital
        ]
          .filter(Boolean)
          .join(' ')}
      </p>
    </aside>
  {/if}
  <section class="panel" aria-labelledby="titulo-compra">
    <div class="cabecera-compra">
      <h2 id="titulo-compra">{t.semana.compra}</h2>
      {#if lista.datos?.productos.length}
        <span class="ayuda">{t.semana.porComprar(pendientes)}</span>
        <div class="acciones-compra">
          {#if !hayPrecios}
            <Boton type="button" aria-pressed={anotando} onclick={() => (anotando = !anotando)}
              >{anotando ? t.semana.ocultarPrecios : t.semana.anotarPrecios}</Boton
            >
          {/if}
          <Boton
            type="button"
            icono="telefono"
            disabled={acciones.ocupado || porComprar.length === 0}
            onclick={() =>
              void acciones.hacer(async () => {
                const hecho = await ipc.compraExportar(referencia, {
                  titulo: t.semana.tituloLista(lista.datos?.semana ?? ''),
                  dialogo: t.semana.guardarLista,
                  categorias: { ...t.categorias }
                });
                if (hecho) notificar.exito(t.semana.listaGuardada);
              }, false)}>{t.semana.alMovil}</Boton
          >
        </div>
      {/if}
    </div>
    <EstadoCarga
      cargando={lista.cargando && !lista.datos}
      fallo={lista.fallo}
      reintentar={() => void lista.cargar(() => ipc.compraLista(referencia), referencia)}
    />
    {#if lista.datos}
      {#if lista.datos.productos.length === 0}
        <EstadoVacio titulo={t.semana.listaVacia} texto={t.semana.listaVaciaSub} icono="compra" />
      {:else}
        <div class="grupos-compra" class:una-columna={columnasCompra.length === 1}>
          {#each columnasCompra as columna, idx (idx)}
            <div class="col-compra">
              {#each columna as [categoria, filas] (categoria)}
                <section class="grupo-compra">
                  <h3>{t.categorias[categoria as keyof typeof t.categorias] ?? categoria}</h3>
                  <div class="tabla-contenedor">
                    <table class="tabla tabla-compra">
                      <thead>
                        <tr>
                          <th scope="col">{t.espacios.producto}</th>
                          <th scope="col" class="numerica">{t.espacios.cantidad}</th>
                          {#if conPrecios}
                            <th scope="col" class="numerica">{t.semana.precio}</th>
                            <th scope="col" class="numerica">{t.espacios.coste}</th>
                          {/if}
                        </tr>
                      </thead>
                      <tbody>
                        {#each filas as p (p.clave)}
                          <tr class:en-casa={p.enDespensa} class:comprado={p.comprado}>
                            <td>
                              <label class="check"
                                ><input
                                  type="checkbox"
                                  checked={p.comprado || p.enDespensa}
                                  disabled={p.enDespensa}
                                  onchange={(e) => void marcar(p, e.currentTarget)}
                                /><span>{p.nombre}</span></label
                              >
                            </td>
                            <td class="numerica tabular"
                              >{p.enDespensa ? t.semana.enCasa : cuanto(p)}</td
                            >
                            {#if conPrecios}
                              <td class="numerica">
                                <!-- Un precio de NB Capital se ve como sugerencia: escribir uno lo sustituye. -->
                                <input
                                  class="precio tabular"
                                  class:de-capital={p.origenPrecio === 'capital'}
                                  inputmode="decimal"
                                  aria-label={p.origenPrecio === 'capital'
                                    ? t.semana.precioCapital(p.nombre)
                                    : t.semana.precioKg(p.nombre)}
                                  title={p.origenPrecio === 'capital'
                                    ? t.semana.deNbCapital
                                    : undefined}
                                  placeholder={p.origenPrecio === 'capital' && p.precioKg !== null
                                    ? numero(p.precioKg, 2)
                                    : t.semana.precio}
                                  disabled={p.enDespensa}
                                  value={precios[p.clave] ??
                                    (p.origenPrecio !== 'anotado' || p.precioKg === null
                                      ? ''
                                      : numero(p.precioKg, 2))}
                                  oninput={(e) => (precios[p.clave] = e.currentTarget.value)}
                                  onchange={(e) => guardarPrecio(p.clave, e.currentTarget.value)}
                                />
                              </td>
                              <td class="numerica tabular"
                                >{p.costo === null || p.enDespensa ? '—' : moneda(p.costo)}</td
                              >
                            {/if}
                          </tr>
                        {/each}
                      </tbody>
                    </table>
                  </div>
                </section>
              {/each}
            </div>
          {/each}
        </div>
      {/if}
    {/if}
  </section>
</div>

{#if hueco}
  <Cajon
    titulo={t.semana.elegirReceta}
    subtitulo={`${fechaCorta(hueco.dia)} · ${textos.comidas[hueco.momento as keyof typeof textos.comidas]}`}
    icono="cocina"
    oncerrar={() => (hueco = null)}
  >
    <div class="elegir">
      <MenuSelector
        rotulo={t.cocina.raciones}
        bind:valor={raciones}
        opciones={[0.5, 1, 2, 3, 4].map((v) => ({ valor: v, etiqueta: numero(v, 1) }))}
      />
      <input
        type="search"
        bind:value={consulta}
        maxlength="120"
        aria-label={t.cocina.buscar}
        placeholder={t.cocina.buscar}
      />
      <EstadoCarga
        cargando={catalogo.cargando && !catalogo.datos}
        fallo={catalogo.fallo}
        reintentar={() => (reintento += 1)}
      />
      <ListaPaginada elementos={catalogo.datos ?? []} limite={8} bind:indice={pagina}>
        {#snippet contenido(resultados)}
          {#each resultados as r (r.id)}
            <Boton
              type="button"
              class="opcion"
              disabled={acciones.ocupado}
              onclick={() =>
                void acciones.hacer(async () => {
                  if (!hueco) return;
                  await ipc.planPoner(hueco.dia, hueco.momento, r.id, raciones);
                  hueco = null;
                }, false)}
              ><strong>{r.nombre}</strong><small class="tabular"
                >{numero(r.kcal)}
                {textos.unidades.kcal} · {r.minutos}
                {textos.unidades.min} · {r.coincidencia}%</small
              ></Boton
            >
          {/each}
        {/snippet}
      </ListaPaginada>
    </div>
  </Cajon>
{/if}

<style>
  .barra-semana {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .barra-semana > :global(:last-child) {
    margin-left: auto;
  }
  .navegar-semana {
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .navegar-semana input[type='date'] {
    min-height: 2.375rem;
  }
  .semana {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--sc-espacio-2);
  }
  .dia {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
    padding: var(--sc-espacio-2);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    min-width: 0;
  }
  .dia.hoy {
    background: color-mix(in srgb, var(--m3c-primary) 8%, var(--m3c-surface-container-low));
  }
  .dia header {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    margin-bottom: var(--sc-espacio-1);
  }
  .dia header span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .comida {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    padding: 0.4rem 0.5rem;
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
    font-size: var(--sc-texto-xs);
  }
  .comida small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .comida span {
    padding-right: 1.5rem;
    line-height: 1.3;
  }
  .comida :global(.quitar) {
    position: absolute;
    top: 0.25rem;
    right: 0.25rem;
    min-height: 1.5rem;
    width: 1.5rem;
    padding: 0;
    display: grid;
    place-items: center;
    border: none;
    background: transparent;
  }
  /* Huecos: filas de ancho completo con borde discontinuo; el texto nunca se parte
     en dos líneas («Entre comidas»), se recorta con puntos suspensivos. */
  .dia :global(.hueco) {
    width: 100%;
    justify-content: flex-start;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-radius: var(--sc-radio-md);
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    min-height: 2rem;
    padding: 0 var(--sc-espacio-2);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font-weight: 500;
    font-size: var(--sc-texto-xs);
    border: 1px dashed color-mix(in srgb, var(--m3c-outline-variant) 70%, transparent);
  }
  .compra {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--sc-espacio-4);
  }
  .totales-cabecera {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .totales-cabecera h2 {
    margin: 0;
  }
  .totales-categorias {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-3) 0;
  }
  .totales-categorias .fila {
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  .totales-pie {
    margin: 0;
  }
  .grupos-compra {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--sc-espacio-4);
    align-items: start;
  }
  :global(.carcasa[data-ancho='amplio']) .grupos-compra:not(.una-columna) {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .col-compra {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    min-width: 0;
  }
  .grupo-compra {
    padding: var(--sc-espacio-3);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    min-width: 0;
  }
  .grupo-compra h3 {
    margin: 0 0 var(--sc-espacio-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .cabecera-compra {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-3);
  }
  .cabecera-compra h2 {
    margin: 0;
  }
  .acciones-compra {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
    margin-left: auto;
  }
  .tabla-compra .numerica {
    text-align: right;
    white-space: nowrap;
  }
  .tabla-compra .check {
    margin: 0;
  }
  .tabla-compra tr.en-casa span,
  .tabla-compra tr.comprado span {
    color: var(--m3c-on-surface-variant);
    text-decoration: line-through;
  }
  .precio.de-capital::placeholder {
    color: var(--m3c-primary);
    opacity: 1;
  }
  .precio {
    width: 6.5rem;
    padding: 0.3rem 0.5rem;
    text-align: right;
  }
  .totales {
    position: static;
  }
  .total {
    display: block;
    font-size: var(--sc-texto-3xl);
    font-weight: 750;
  }
  .elegir {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .elegir :global(.opcion) {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.125rem;
    text-align: left;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
  }
  .elegir small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }
  .plan {
    container: plan / inline-size;
  }
  .hueco-texto {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dia :global(.hueco svg) {
    flex-shrink: 0;
  }
  .compra > :global(.panel) {
    margin-bottom: 0;
  }
  @container plan (min-width: 26rem) {
    .semana {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .dia:last-child:nth-child(odd) {
      grid-column: 1 / -1;
    }
  }
  @container plan (min-width: 38rem) {
    .semana {
      grid-template-columns: repeat(12, minmax(0, 1fr));
    }
    .dia {
      grid-column: span 3;
    }
    .dia:nth-child(n + 5),
    .dia:last-child:nth-child(odd) {
      grid-column: span 4;
    }
  }
  @container plan (min-width: 68rem) {
    .semana {
      grid-template-columns: repeat(7, minmax(0, 1fr));
    }
    .dia:nth-child(n),
    .dia:last-child:nth-child(odd) {
      grid-column: auto;
    }
  }
</style>
