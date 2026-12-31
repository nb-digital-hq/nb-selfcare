<!--
  @component
  Espacio Nutrición: el diario del día, la nutrición ampliada, la cocina y el plan
  con la compra. La subvista vive en `?vista=`; el catálogo, las combinaciones y
  las recetas propias cuelgan del diario y comparten su pestaña.
  La búsqueda de alimentos y de recetas es la de la barra superior: aquí no hay
  un segundo buscador.
-->
<script lang="ts">
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import { onDestroy, tick, untrack } from 'svelte';
  import { busquedaGlobal } from '#lib/core/busqueda.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { diaLocal, numero } from '#lib/core/dia.ts';
  import { hoyVivo, seguirHoy } from '#lib/core/hoy-vivo.svelte.ts';
  import { momentoPorHora } from '#lib/core/momento.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import Metrica from '#lib/ui/Metrica.svelte';
  import BarraMacro from '#lib/ui/BarraMacro.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';

  const MOMENTOS = ['breakfast', 'lunch', 'dinner', 'snack'] as const;
  type Momento = (typeof MOMENTOS)[number];
  const sub = subvista('comida', 'hoy');
  $effect(() => sub.recordar());
  const vista = $derived(sub.actual);
  /** Catálogo, combinaciones y recetas propias pertenecen al diario. */
  const pestana = $derived(
    vista === 'catalogo' || vista === 'combinaciones' || vista === 'recetas' ? 'hoy' : vista
  );
  const secciones = $derived([
    { id: 'hoy', titulo: t.espacios.diario },
    { id: 'nutricion', titulo: textos.nav.nutricion },
    { id: 'cocina', titulo: textos.nav.cocina },
    { id: 'semana', titulo: t.espacios.planYCompra }
  ]);
  const usaDia = $derived(vista !== 'cocina' && vista !== 'semana');

  const acciones = new Acciones();
  const datos = new Recurso<ipc.DiaComida>();
  const busqueda = new Recurso<ipc.Alimento[]>();
  const combos = new Recurso<ipc.Combo[]>();
  let dia = $state(diaLocal());
  const esHoy = $derived(dia === hoyVivo());
  // Con la aplicación abierta de un día para otro, el diario pasa al día nuevo: antes
  // seguía mostrando lo de ayer como si fuera de hoy.
  seguirHoy(
    () => dia,
    (nuevo) => (dia = nuevo)
  );
  let comida = $state<string>(momentoPorHora());
  let captura = $state<'frase' | 'codigo' | 'propio' | null>(null);
  let gramos = $state(100);
  let elegido = $state<ipc.Alimento | null>(null);
  let frase = $state('');
  let propuesta = $state<ipc.Propuesta[] | null>(null);
  let fraseRevisada = $state('');
  let codigo = $state('');
  let nombreCombo = $state('');
  let escala = $state(1);
  let propio = $state<ipc.NuevoAlimento>({
    nombre: '',
    marca: null,
    porcionG: 100,
    kcal: 0,
    proteina: 0,
    carbohidratos: 0,
    grasa: 0,
    fibra: 0,
    sodio: 0
  });

  const cargar = (fecha = dia) => untrack(() => datos.cargar(() => ipc.comidaDia(fecha), fecha));
  $effect(() => {
    if (!usaDia) return;
    void cambios.version;
    void dia;
    void cargar();
    return () => datos.cancelar();
  });
  $effect(() => {
    if (vista !== 'combinaciones') return;
    void cambios.version;
    void combos.cargar(ipc.comidaCombos);
    return () => combos.cancelar();
  });
  const consulta = $derived(busquedaGlobal.consulta.trim());
  let consultaMostrada = $state('');
  const cargarBusqueda = (q = consulta) => {
    consultaMostrada = q;
    return busqueda.cargar(() => ipc.comidaBuscar(q, 30), q);
  };
  // Una nueva consulta cancela el permiso de la anterior para pintar resultados.
  $effect(() => {
    if (vista !== 'catalogo') return;
    void cambios.version;
    const q = consulta;
    const espera = setTimeout(() => void cargarBusqueda(q), 180);
    return () => {
      clearTimeout(espera);
      busqueda.cancelar();
    };
  });
  // Resultados de Open Food Facts para la consulta mostrada, solo si se piden.
  let enLinea = $state<{ consulta: string; alimentos: ipc.Alimento[] } | null>(null);
  const buscarEnLinea = (q: string) =>
    acciones.hacer(async () => {
      enLinea = { consulta: q, alimentos: await ipc.comidaBuscarEnLinea(q) };
    }, false);
  onDestroy(() => {
    datos.cancelar();
    busqueda.cancelar();
    combos.cancelar();
  });

  function moverDia(dias: number) {
    const d = new Date(`${dia}T12:00:00`);
    d.setDate(d.getDate() + dias);
    const nuevo = diaLocal(d);
    if (nuevo <= diaLocal()) dia = nuevo;
  }
  /** «+» de un momento: abre el catálogo para ese momento con el foco en la búsqueda. */
  async function anadirA(momento: Momento) {
    comida = momento;
    sub.actual = 'catalogo';
    await tick();
    document.querySelector<HTMLInputElement>('.superior input[type="search"]')?.focus();
  }
  async function seleccionar(id: number) {
    await acciones.hacer(async () => {
      elegido = await ipc.comidaAlimento(id);
      gramos = elegido.porcionG;
    }, false);
  }
  const porMomento = $derived(
    Object.fromEntries(
      MOMENTOS.map((m) => [m, (datos.datos?.registros ?? []).filter((r) => r.comida === m)])
    ) as Record<Momento, ipc.DiaComida['registros']>
  );
  const nombreMomento = (m: string) =>
    textos.comidas[m as keyof typeof textos.comidas] ?? textos.ui.momento;
</script>

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.nutricion}</h1>
  </div>
</div>
<Secciones
  clave="comida"
  opciones={secciones}
  bind:actual={() => pestana, (v) => (sub.actual = v as typeof vista)}
  etiqueta={textos.nav.nutricion}
/>
<div id="comida-contenido" role="tabpanel" aria-labelledby={`comida-${pestana}`}>
  {#if usaDia}
    <!-- Franja del día: fecha navegable, aviso de día pasado y los cuatro macros. -->
    <section class="panel franja-dia" aria-label={textos.ui.fecha}>
      <div class="selector-dia">
        <Boton
          icono="izquierda"
          aria-label={t.espacios.diaAnterior}
          title={t.espacios.diaAnterior}
          onclick={() => moverDia(-1)}
        />
        <label class="fecha-pildora"
          ><span class="sr-only">{textos.ui.fecha}</span><input
            type="date"
            bind:value={dia}
            max={diaLocal()}
            aria-label={textos.ui.fecha}
          /></label
        >
        <Boton
          icono="derecha"
          aria-label={t.espacios.diaSiguiente}
          title={t.espacios.diaSiguiente}
          disabled={esHoy}
          onclick={() => moverDia(1)}
        />
        {#if !esHoy}<Boton onclick={() => (dia = diaLocal())}>{textos.comun.hoy}</Boton>{/if}
        <span class="separador"></span>
        {#if vista === 'hoy'}
          <Boton
            icono="reintentar"
            disabled={acciones.ocupado || !datos.datos?.hayAyer || !esHoy}
            onclick={() => void acciones.hacer(ipc.comidaRepetirAyer)}
            >{textos.ui.repetirAyer}</Boton
          >
        {:else}
          <MenuSelector
            prefijo={textos.ui.momento}
            bind:valor={comida}
            opciones={MOMENTOS.map((valor) => ({ valor, etiqueta: textos.comidas[valor] }))}
          />
        {/if}
      </div>
      {#if !esHoy}<p class="aviso-fecha" role="status">
          <Icon nombre="informacion" tamano={16} />{textos.ui.viendoFechaPasada}
        </p>{/if}
      {#if datos.datos && !datos.fallo}
        {@const d = datos.datos}
        <div class="macros">
          <BarraMacro
            titulo={textos.ui.energia}
            valor={d.totales.kcal}
            meta={d.metas.kcal}
            unidad={textos.unidades.kcal}
          /><BarraMacro
            titulo={textos.ui.proteina}
            valor={d.totales.proteina}
            meta={d.metas.proteinaG}
            unidad={textos.unidades.g}
            tono="proteina"
          /><BarraMacro
            titulo={textos.ui.carbohidratos}
            valor={d.totales.carbohidratos}
            meta={d.metas.carbohidratosG}
            unidad={textos.unidades.g}
            tono="carbo"
          /><BarraMacro
            titulo={textos.ui.grasa}
            valor={d.totales.grasa}
            meta={d.metas.grasaG}
            unidad={textos.unidades.g}
            tono="grasa"
          />
        </div>
      {/if}
    </section>
    <EstadoCarga cargando={datos.cargando} fallo={datos.fallo} reintentar={() => void cargar()} />
  {/if}

  {#if vista === 'hoy'}{#if datos.datos && !datos.fallo}
      {@const d = datos.datos}
      <div class="maestro-detalle">
        <div class="momentos">
          <div class="rejilla-momentos">
            {#each MOMENTOS as m (m)}
              {@const filas = porMomento[m]}
              <section class="panel momento" aria-labelledby={`momento-${m}`}>
                <header>
                  <h2 id={`momento-${m}`}>{textos.comidas[m]}</h2>
                  <span class="tabular subtotal"
                    >{numero(filas.reduce((s, r) => s + r.kcal, 0))} {textos.unidades.kcal}</span
                  >
                  <Boton
                    icono="mas"
                    class="anadir-momento"
                    aria-label={t.espacios.anadirA(textos.comidas[m])}
                    title={t.espacios.anadirA(textos.comidas[m])}
                    disabled={!esHoy}
                    onclick={() => void anadirA(m)}
                  />
                </header>
                {#each filas as registro (registro.id)}<div class="fila">
                    <div>
                      <strong>{registro.nombre}</strong>
                      <p class="detalle tabular">
                        {registro.hora} · {numero(registro.gramos)}
                        {textos.unidades.g} · {numero(registro.kcal)}
                        {textos.unidades.kcal}
                      </p>
                    </div>
                    <BotonEliminar tamano="fila" eliminar={() => ipc.comidaBorrar([registro.id])} />
                  </div>{:else}<p class="ayuda vacio-momento">
                    {t.espacios.sinResultadosMomento}
                  </p>{/each}
              </section>
            {/each}
          </div>
        </div>
        <aside class="lateral" aria-label={t.espacios.hidratacion}>
          <section class="panel" aria-labelledby="titulo-hidratacion">
            <h2 id="titulo-hidratacion">{t.espacios.hidratacion}</h2>
            <Metrica
              titulo={textos.ui.agua}
              valor={d.aguaMl}
              meta={d.aguaMetaMl}
              unidad={textos.unidades.ml}
              tono="agua"
            />
            <div class="vasos-rapidos">
              {#each [250, 500] as ml (ml)}<Boton
                  variante="secundario"
                  icono="mas"
                  disabled={acciones.ocupado || !esHoy}
                  onclick={() => void acciones.hacer(() => ipc.comidaBeber(ml))}
                  >{t.espacios.masMl(ml)}</Boton
                >{/each}
            </div>
            {#each d.agua as vaso (vaso.id)}<div class="fila">
                <span class="tabular">{vaso.hora} · {vaso.ml} {textos.unidades.ml}</span
                ><BotonEliminar tamano="fila" eliminar={() => ipc.comidaBorrarVaso(vaso.id)} />
              </div>{/each}
          </section>
          <section class="panel" aria-labelledby="titulo-micros">
            <h2 id="titulo-micros">{t.espacios.micronutrientes}</h2>
            <div class="micros">
              <BarraMacro
                titulo={textos.ui.fibra}
                valor={d.totales.fibra}
                meta={d.metas.fibraG}
                unidad={textos.unidades.g}
                tono="ok"
              /><BarraMacro
                titulo={textos.ui.sodio}
                valor={d.totales.sodio}
                meta={d.metas.sodioMg}
                unidad={textos.unidades.mg}
                tono={d.totales.sodio > d.metas.sodioMg ? 'alerta' : 'aviso'}
              /><BarraMacro
                titulo={textos.ui.potasio}
                valor={d.totales.potasio}
                meta={d.metas.potasioMg}
                unidad={textos.unidades.mg}
                tono="info"
              /><BarraMacro
                titulo={textos.ui.magnesio}
                valor={d.totales.magnesio}
                meta={d.metas.magnesioMg}
                unidad={textos.unidades.mg}
                tono="primario"
              />
            </div>
            <p class="ayuda">{textos.comun.estimacion}</p>
            <Boton variante="texto" onclick={() => (sub.actual = 'nutricion')}
              >{t.espacios.verNutricion}<Icon nombre="derecha" tamano={16} /></Boton
            >
          </section>
          <section class="panel atajos-catalogo">
            <h2>{textos.ui.buscarAlimento}</h2>
            <div class="acciones">
              <Boton icono="buscar" onclick={() => void anadirA(comida as Momento)}
                >{textos.ui.buscarAlimento}</Boton
              ><Boton icono="serie" onclick={() => (sub.actual = 'combinaciones')}
                >{textos.ui.combinaciones}</Boton
              ><Boton icono="cocina" onclick={() => (sub.actual = 'recetas')}
                >{textos.ui.recetas}</Boton
              >
            </div>
          </section>
        </aside>
      </div>
    {/if}
  {:else if vista === 'nutricion'}{#if datos.datos}{#await import('#lib/ui/escritorio/NutricionAmpliada.svelte') then m}<m.default
          totales={datos.datos.totales}
          momento={comida}
        />{/await}{/if}
  {:else if vista === 'cocina'}{#await import('./Cocina.svelte')}<EstadoCarga
        cargando={true}
        fallo={null}
        reintentar={() => {}}
      />{:then m}<m.default />{/await}
  {:else if vista === 'semana'}{#await import('./Semana.svelte')}<EstadoCarga
        cargando={true}
        fallo={null}
        reintentar={() => {}}
      />{:then m}<m.default />{/await}
  {:else}
    <nav class="migas" aria-label={t.espacios.diario}>
      <Boton icono="izquierda" onclick={() => (sub.actual = 'hoy')}
        >{t.espacios.volverAlDiario}</Boton
      >
      <span class="ayuda">{t.espacios.anadiendoA(nombreMomento(comida))}</span>
      <div class="segmentos-diario">
        <Segmentado
          prefijoId="comida"
          etiqueta={t.espacios.diario}
          valor={vista}
          opciones={[
            { valor: 'catalogo', etiqueta: textos.ui.buscarAlimento },
            { valor: 'combinaciones', etiqueta: textos.ui.combinaciones },
            { valor: 'recetas', etiqueta: textos.ui.recetas }
          ]}
          onchange={(id) => (sub.actual = id)}
        />
      </div>
    </nav>
    {#if vista === 'catalogo'}<div class="catalogo">
        <section class="panel">
          <h2>
            {consulta ? t.espacios.resultadosDe(consulta) : textos.ui.buscarAlimento}
          </h2>
          {#if !consulta}<p class="ayuda">{t.espacios.escribeArriba}</p>{/if}
          <EstadoCarga
            cargando={busqueda.cargando}
            fallo={busqueda.fallo}
            reintentar={() => void cargarBusqueda()}
          />{#if busqueda.datos && !busqueda.fallo && consulta === consultaMostrada}{#each busqueda.datos as a (a.id)}<div
                class="fila"
              >
                <Boton type="button" class="alimento" onclick={() => void seleccionar(a.id)}
                  ><strong>{a.nombre}</strong><small
                    >{numero(a.kcal)} {textos.unidades.kcal} / {textos.ui.por100g}</small
                  ></Boton
                ><Boton
                  type="button"
                  disabled={acciones.ocupado}
                  aria-label={textos.ui.favorito}
                  aria-pressed={a.favorito}
                  onclick={() =>
                    void acciones.hacer(async () => {
                      await ipc.comidaFavorito(a.id, !a.favorito);
                    }, false)}><Icon nombre="favorito" /></Boton
                >
              </div>{:else}<EstadoVacio titulo={textos.comun.sinResultados} />{/each}{/if}
          {#if consulta && consulta === consultaMostrada && !busqueda.cargando}
            {#if enLinea?.consulta === consulta}
              <h3 class="en-linea">{t.espacios.enLinea}</h3>
              {#each enLinea.alimentos.filter((a) => !busqueda.datos?.some((b) => b.id === a.id)) as a (a.id)}<div
                  class="fila"
                >
                  <Boton type="button" class="alimento" onclick={() => void seleccionar(a.id)}
                    ><strong>{a.nombre}</strong><small
                      >{numero(a.kcal)} {textos.unidades.kcal} / {textos.ui.por100g}</small
                    ></Boton
                  >
                </div>{:else}<p class="ayuda">{textos.comun.sinResultados}</p>{/each}
            {:else}
              <Boton
                type="button"
                icono="buscar"
                disabled={acciones.ocupado}
                onclick={() => void buscarEnLinea(consulta)}>{t.espacios.buscarEnLinea}</Boton
              >
              <p class="ayuda">{t.espacios.buscarEnLineaAyuda}</p>
            {/if}
          {/if}
        </section>
        <aside class="panel otras-formas" aria-labelledby="titulo-otras-formas">
          <h2 id="titulo-otras-formas">{t.espacios.otrasFormas}</h2>
          <Boton icono="nota" onclick={() => (captura = 'frase')}>{textos.ui.frase}</Boton>
          <Boton icono="qr" onclick={() => (captura = 'codigo')}>{textos.ui.codigo}</Boton>
          <Boton icono="mas" onclick={() => (captura = 'propio')}>{textos.ui.alimentoPropio}</Boton>
        </aside>
      </div>
    {:else if vista === 'combinaciones'}<section class="panel">
        <h2>{textos.ui.combinaciones}</h2>
        <form
          class="campos"
          onsubmit={(e) => {
            e.preventDefault();
            void acciones.hacer(async () => {
              await ipc.comidaGuardarCombo(nombreCombo, dia, comida);
              nombreCombo = '';
            });
          }}
        >
          <label
            >{textos.ui.nombreCombo}<input
              bind:value={nombreCombo}
              required
              maxlength="80"
            /></label
          ><Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.ui.guardarCombo}</Boton
          >
        </form>
        <label class="escala-combo"
          >{textos.ui.escala}<input
            type="number"
            bind:value={escala}
            min="0.1"
            max="10"
            step="0.1"
          /></label
        ><EstadoCarga
          cargando={combos.cargando}
          fallo={combos.fallo}
          reintentar={() => void combos.cargar(ipc.comidaCombos)}
        />{#each combos.datos ?? [] as combo (combo.id)}<div class="fila">
            <div>
              <strong>{combo.nombre}</strong>
              <p class="detalle">{numero(combo.kcal)} {textos.unidades.kcal}</p>
            </div>
            <div class="acciones">
              <Boton
                type="button"
                disabled={acciones.ocupado || !esHoy}
                onclick={() =>
                  void acciones.hacer(() => ipc.comidaRegistrarCombo(combo.id, escala, comida))}
                >{textos.comun.registrar}</Boton
              ><BotonEliminar tamano="fila" eliminar={() => ipc.comidaBorrarCombo(combo.id)} />
            </div>
          </div>{/each}
      </section>
    {:else if vista === 'recetas'}{#await import('#lib/ui/BloqueRecetas.svelte') then modulo}<modulo.default
          {dia}
          {comida}
        />{/await}
    {/if}
  {/if}
</div>

{#if captura === 'frase'}<Cajon
    titulo={textos.ui.frase}
    icono="comida"
    oncerrar={() => (captura = null)}
  >
    <form
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          const enviada = frase;
          const leida = await ipc.comidaProponer(enviada);
          if (frase !== enviada) return;
          propuesta = leida;
          fraseRevisada = enviada;
        }, false);
      }}
    >
      <label
        >{textos.ui.fraseEjemplo}<textarea
          bind:value={frase}
          maxlength="1000"
          required
          oninput={() => (propuesta = null)}></textarea></label
      ><Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.ui.revisarPropuesta}</Boton
      >{#if propuesta?.length}<div class="resultado">
          {#each propuesta as p}<p>
              <strong>{p.alimento?.nombre ?? p.leido.termino}</strong> · {numero(p.leido.gramos)}
              {textos.unidades.g} · {numero(p.kcal)}
              {textos.unidades.kcal}
            </p>
            {#if !p.alimento}<p class="ayuda">{textos.ui.sinCatalogo}</p>{/if}{/each}<Boton
            type="button"
            variante="primario"
            disabled={acciones.ocupado || frase !== fraseRevisada || !esHoy}
            onclick={() =>
              void acciones.hacer(async () => {
                await ipc.comidaRegistrarFrase(fraseRevisada, comida);
                propuesta = null;
                frase = '';
                captura = null;
              })}>{textos.ui.confirmarComida}</Boton
          >
        </div>{/if}
    </form></Cajon
  >
{:else if captura === 'codigo'}<Cajon
    titulo={textos.ui.codigo}
    icono="comida"
    oncerrar={() => (captura = null)}
  >
    <form
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          elegido = await ipc.comidaCodigo(codigo);
          captura = null;
          gramos = elegido.porcionG;
        }, false);
      }}
    >
      <label
        >{textos.ui.codigo}<input
          bind:value={codigo}
          inputmode="numeric"
          pattern={'[0-9]{8,14}'}
          required
        /></label
      >
      <p class="ayuda">{textos.ui.codigoAyuda}</p>
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}>{textos.ui.buscar}</Boton
      >
    </form></Cajon
  >
{:else if captura === 'propio'}<Cajon
    titulo={textos.ui.alimentoPropio}
    icono="comida"
    oncerrar={() => (captura = null)}
  >
    <form
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          elegido = await ipc.comidaCrear($state.snapshot(propio));
          captura = null;
          gramos = elegido.porcionG;
        });
      }}
    >
      <p class="ayuda">{textos.ui.por100}</p>
      <div class="campos">
        <label
          >{textos.ui.nombre}<input bind:value={propio.nombre} required maxlength="120" /></label
        ><label
          >{textos.ui.porcion}<input
            type="number"
            bind:value={propio.porcionG}
            min="1"
            max="5000"
            required
          /></label
        >{#each ['kcal', 'proteina', 'carbohidratos', 'grasa', 'fibra', 'sodio'] as k}<label
            >{textos.ui[
              k as 'kcal' | 'proteina' | 'carbohidratos' | 'grasa' | 'fibra' | 'sodio'
            ]}<input
              type="number"
              min="0"
              max="100000"
              step="0.1"
              required
              bind:value={
                propio[k as 'kcal' | 'proteina' | 'carbohidratos' | 'grasa' | 'fibra' | 'sodio']
              }
            /></label
          >{/each}
      </div>
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.guardar}</Boton
      >
    </form>
  </Cajon>
{/if}
{#if elegido}<Cajon titulo={elegido.nombre} icono="comida" oncerrar={() => (elegido = null)}
    ><form
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          if (elegido) await ipc.comidaRegistrar(elegido.id, gramos, comida);
          elegido = null;
        });
      }}
    >
      <p class="ayuda">
        {textos.ui.por100} · {numero(elegido.kcal)}
        {textos.unidades.kcal} · {textos.ui.proteina}: {numero(elegido.proteina, 1)}
        {textos.unidades.g} · {textos.ui.nova}
        {elegido.nova ?? '—'}
      </p>
      <div class="campos">
        <label
          >{textos.ui.gramos}<input
            type="number"
            bind:value={gramos}
            min="1"
            max="5000"
            step="0.1"
            required
          /></label
        ><MenuSelector
          rotulo={textos.ui.momento}
          bind:valor={comida}
          opciones={MOMENTOS.map((valor) => ({ valor, etiqueta: textos.comidas[valor] }))}
        />
      </div>
      <div class="acciones">
        <Boton type="submit" variante="primario" disabled={acciones.ocupado || !esHoy}
          >{textos.comun.registrar}</Boton
        ><Boton type="button" onclick={() => (elegido = null)}>{textos.comun.cancelar}</Boton>
      </div>
    </form></Cajon
  >{/if}

<style>
  .en-linea {
    margin: var(--sc-espacio-4) 0 var(--sc-espacio-2);
    font-size: var(--sc-texto-sm);
    color: var(--m3c-on-surface-variant);
  }
  .franja-dia {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  .selector-dia {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .separador {
    flex: 1;
  }
  .fecha-pildora input {
    min-height: 2.375rem;
    padding: 0 var(--sc-espacio-3);
    border-radius: var(--nb-radio-control);
  }
  .aviso-fecha {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin: 0;
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: color-mix(in srgb, var(--sc-aviso) 16%, transparent);
    font-size: var(--sc-texto-sm);
  }
  .macros {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--sc-espacio-4);
  }
  /* Las comidas arriba, en una fila, y lo demás debajo en otra de tarjetas del
     mismo alto: con las comidas a un lado y una columna alta al otro, quedaba un
     hueco bajo las comidas. */
  .maestro-detalle {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--sc-espacio-4);
  }
  .momentos {
    container: momentos / inline-size;
  }
  .rejilla-momentos {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--sc-espacio-4);
  }
  .momentos :global(.panel),
  .lateral :global(.panel) {
    margin-bottom: 0;
  }
  .momento header {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-2);
  }
  .momento h2 {
    flex: 1;
    margin: 0;
    font-size: var(--sc-texto-md);
  }
  .subtotal {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .momento :global(.anadir-momento) {
    width: 2.25rem;
    min-height: 2.25rem;
    padding: 0;
    display: grid;
    place-items: center;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    border: none;
  }
  .vacio-momento {
    margin: var(--sc-espacio-2) 0;
  }
  .lateral {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(17rem, 1fr));
    gap: var(--sc-espacio-4);
  }
  .vasos-rapidos {
    flex-wrap: wrap;
    display: flex;
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-3) 0;
  }
  .micros {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  .migas {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .segmentos-diario {
    display: flex;
    gap: var(--sc-espacio-2);
    margin-left: auto;
  }
  .catalogo {
    display: grid;
    grid-template-columns: minmax(0, 1.8fr) minmax(15rem, 1fr);
    gap: var(--sc-espacio-4);
    align-items: stretch;
  }
  .catalogo :global(.panel) {
    margin-bottom: 0;
  }
  .otras-formas {
    align-self: start;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  :global(.alimento) {
    min-width: 0;
    flex: 1 1 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    align-items: flex-start;
    text-align: left;
    background: none;
    border: 0;
    padding: 0;
  }
  :global(.alimento) small {
    color: var(--m3c-on-surface-variant);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .maestro-detalle,
  :global(.carcasa:not([data-ancho='amplio'])) .catalogo {
    grid-template-columns: 1fr;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .macros {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  @container momentos (min-width: 30rem) {
    .rejilla-momentos {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @container momentos (min-width: 60rem) {
    .rejilla-momentos {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
  :global(.carcasa[data-ancho='compacto']) .macros {
    grid-template-columns: minmax(0, 1fr);
  }
  .escala-combo {
    margin-bottom: var(--sc-espacio-3);
  }
</style>
