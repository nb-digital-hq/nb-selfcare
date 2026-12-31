<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  import { onDestroy } from 'svelte';
  import { textos, IDIOMAS, NOMBRE_DEL_IDIOMA } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { hubEstado } from '#lib/core/ipc/escritorio.ts';
  import { restaurarDesplazamiento, seguirDesplazamiento } from '#lib/core/desplazamiento.ts';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { hora, minutos, porcentaje } from '#lib/core/dia.ts';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import DiasSemana from '#lib/ui/DiasSemana.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Logo from '#lib/ui/Logo.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';
  import type { TemaDelCatalogo } from '#lib/ui/temas.ts';
  import { GRUPOS_TEMAS } from '#lib/ui/ordenTemas.ts';
  import { DESIGN_STYLES } from '#lib/ui/lenguajes/base/contrato.ts';

  const TIPOGRAFIAS = [
    'Inter',
    'Fira Sans',
    'IBM Plex Sans',
    'Atkinson Hyperlegible',
    'Source Sans 3'
  ] as const;
  const ESCALAS = [75, 90, 100, 110, 125, 150] as const;

  let temas = $state<readonly TemaDelCatalogo[]>([]);
  const acciones = new Acciones();
  const configuracion = new Recurso<ipc.AjustesAvisos>();
  const red = new Recurso<ipc.PoliticaDeRed>();
  let borrador = $state<ipc.AjustesAvisos | null>(null);
  const inicio = new Recurso<boolean>();
  const aplicacion = new Recurso<Awaited<ReturnType<typeof ipc.salud>>>();
  const autoinicio = $derived(inicio.datos ?? false);
  const version = $derived(aplicacion.datos?.version ?? '');
  const gestionada = $derived(aplicacion.datos?.gestionadaPorHub ?? false);
  let actualizacion = $state<ipc.Actualizacion | null>(null);
  let buscada = $state(false);
  // `actualizaciones` vive ahora dentro de `Acerca de`, como en NB Sound y NB Books.
  const pedida =
    (typeof location !== 'undefined' && new URLSearchParams(location.search).get('seccion')) ||
    estadoVistas.seccionAjustes ||
    'general';
  // `actualizaciones` vive en «Acerca de»; el teléfono está en la barra superior.
  let seccion = $state(
    pedida === 'actualizaciones'
      ? 'acerca'
      : [
            'general',
            'apariencia',
            'avisos',
            'copias',
            'hub',
            'permisos',
            'red',
            'atajos',
            'acerca'
          ].includes(pedida)
        ? pedida
        : 'general'
  );
  $effect(() => {
    estadoVistas.seccionAjustes = seccion;
  });
  let reintento = $state(0);
  // NB Hub vinculado (con un permiso recordado) protege las copias: Ajustes delega.
  // Ante cualquier duda al consultarlo, el control propio sigue a la vista.
  let vinculada = $state(false);
  // Cada sección de Ajustes recuerda su propio desplazamiento.
  let detalle = $state<HTMLElement | null>(null);
  $effect(() => {
    const nodo = detalle;
    if (!nodo) return;
    const clave = `ajustes:${seccion}`;
    const soltarRestaurar = restaurarDesplazamiento(nodo, clave);
    const soltarSeguir = seguirDesplazamiento(nodo, () => clave);
    return () => {
      soltarRestaurar();
      soltarSeguir();
    };
  });
  $effect(() => {
    if (seccion !== 'copias') return;
    let vigente = true;
    hubEstado()
      .then((e) => {
        if (vigente) vinculada = (e.recordadas ?? 0) > 0;
      })
      .catch(() => {
        if (vigente) vinculada = false;
      });
    return () => {
      vigente = false;
    };
  });
  // Al cambiar el tamaño, los botones siguen a la vista (como en NB Sound).
  let grupoEscala = $state<HTMLElement | null>(null);

  const apartados = $derived<readonly { id: string; titulo: string; icono: NombreDeIcono }[]>([
    { id: 'general', titulo: t.ajustes.general, icono: 'ajustes' },
    { id: 'apariencia', titulo: textos.ui.apariencia, icono: 'apariencia' },
    { id: 'avisos', titulo: textos.ui.avisos, icono: 'reloj' },
    { id: 'copias', titulo: textos.ui.copias, icono: 'descargar' },
    { id: 'hub', titulo: t.ajustes.hub, icono: 'tablero' },
    { id: 'permisos', titulo: t.ajustes.permisos, icono: 'red' },
    { id: 'red', titulo: t.ajustes.privacidad, icono: 'privacidad' },
    { id: 'atajos', titulo: t.ajustes.atajos, icono: 'teclado' },
    { id: 'acerca', titulo: textos.ui.acerca, icono: 'informacion' }
  ]);

  function navegar(e: KeyboardEvent, indice: number) {
    let siguiente = indice;
    if (e.key === 'ArrowDown') siguiente = (indice + 1) % apartados.length;
    else if (e.key === 'ArrowUp') siguiente = (indice + apartados.length - 1) % apartados.length;
    else if (e.key === 'Home') siguiente = 0;
    else if (e.key === 'End') siguiente = apartados.length - 1;
    else return;
    e.preventDefault();
    const a = apartados[siguiente];
    if (!a) return;
    seccion = a.id;
    document.getElementById(`ajuste-${seccion}`)?.focus();
  }

  const cargar = () =>
    configuracion.cargar(ipc.avisosAjustes).then(() => {
      if (!acciones.ocupado && configuracion.datos) borrador = structuredClone(configuracion.datos);
    });
  $effect(() => {
    if (seccion !== 'avisos' && seccion !== 'general') return;
    void cambios.version;
    void cargar();
    return () => configuracion.cancelar();
  });
  $effect(() => {
    if (seccion !== 'red' && seccion !== 'acerca') return;
    void cambios.version;
    void red.cargar(ipc.politicaRed);
    return () => red.cancelar();
  });
  const consultarInicio = () => inicio.cargar(() => ipc.inicioConSistema(null));
  $effect(() => {
    if (seccion !== 'general') return;
    void consultarInicio();
    return () => inicio.cancelar();
  });
  $effect(() => {
    if (seccion !== 'general' && seccion !== 'avisos' && seccion !== 'hub' && seccion !== 'acerca')
      return;
    void aplicacion.cargar(ipc.salud);
    return () => aplicacion.cancelar();
  });
  $effect(() => {
    if (seccion !== 'apariencia') return;
    void import('#lib/ui/temas.ts').then((m) => {
      temas = m.TEMAS;
    });
  });
  onDestroy(() => {
    configuracion.cancelar();
    red.cancelar();
  });

  /** Los avisos se guardan con cada cambio: Ajustes no tiene botón de guardar. */
  function avisos(cambio: Partial<ipc.AjustesAvisos>) {
    if (!borrador || acciones.ocupado) return;
    const anterior = $state.snapshot(borrador);
    borrador = { ...anterior, ...cambio };
    void acciones.hacer(async () => {
      try {
        await ipc.guardarAvisos({ ...anterior, ...cambio });
      } catch (causa) {
        borrador = anterior;
        throw causa;
      }
    });
  }

  async function politica(servicio: ipc.Servicio | null, activo: boolean) {
    const anterior = red.datos;
    if (!anterior) return;
    const nueva: ipc.PoliticaDeRed =
      servicio === null
        ? { ...anterior, general: activo }
        : {
            ...anterior,
            servicios: activo
              ? [...new Set([...anterior.servicios, servicio])]
              : anterior.servicios.filter((s) => s !== servicio)
          };
    await ipc.cambiarPoliticaRed(nueva);
    await red.cargar(ipc.politicaRed);
  }

  const intervalos = (maximo: number) =>
    [0, 15, 20, 30, 45, 60, 90, 120]
      .filter((v) => v <= maximo)
      .map((v) => ({ valor: v, etiqueta: v === 0 ? t.ajustes.apagado : t.ajustes.cadaMin(v) }));
</script>

<div class="ajustes">
  <nav class="ajustes-indice" aria-label={textos.nav.ajustes}>
    <div role="tablist" aria-orientation="vertical">
      {#each apartados as a, indice (a.id)}
        <button
          id={`ajuste-${a.id}`}
          role="tab"
          type="button"
          class="pestana-seccion"
          class:activa={seccion === a.id}
          aria-selected={seccion === a.id}
          aria-controls="ajustes-detalle"
          tabindex={seccion === a.id ? 0 : -1}
          onclick={() => (seccion = a.id)}
          onkeydown={(e) => navegar(e, indice)}
          ><Icon nombre={a.icono} tamano={18} /><span>{a.titulo}</span></button
        >
      {/each}
    </div>
  </nav>
  <div
    class="ajustes-detalle"
    bind:this={detalle}
    id="ajustes-detalle"
    role="tabpanel"
    aria-labelledby={`ajuste-${seccion}`}
    tabindex="0"
  >
    <!-- El índice ya dice dónde se está: el título solo lo leen los lectores de
         pantalla, y el contenido sube para ganar espacio. -->
    <h1 class="solo-lectores">{textos.nav.ajustes}</h1>

    {#if seccion === 'general' || seccion === 'avisos' || seccion === 'hub' || seccion === 'acerca'}
      <EstadoCarga
        cargando={aplicacion.cargando && !aplicacion.datos}
        fallo={aplicacion.fallo}
        reintentar={() => void aplicacion.cargar(ipc.salud)}
      />
    {/if}
    {#if seccion === 'general'}
      <section aria-labelledby="t-general">
        <h2 id="t-general">{t.ajustes.general}</h2>
        <EstadoCarga
          cargando={configuracion.cargando && !borrador}
          fallo={configuracion.fallo}
          reintentar={() => void cargar()}
        />
        {#if borrador}
          <label class="check"
            ><span>{textos.ui.bandeja}</span><input
              type="checkbox"
              role="switch"
              checked={borrador.seguirEnBandeja}
              disabled={acciones.ocupado}
              onchange={(e) => {
                const activo = e.currentTarget.checked;
                e.currentTarget.checked = borrador?.seguirEnBandeja ?? false;
                avisos({ seguirEnBandeja: activo });
              }}
            /></label
          >
          <p class="ayuda">{t.ajustes.bandejaAyuda}</p>
        {/if}
        <label class="check"
          ><span>{textos.ui.inicioSistema}</span><input
            type="checkbox"
            role="switch"
            checked={autoinicio}
            disabled={acciones.ocupado ||
              inicio.datos === null ||
              !aplicacion.datos ||
              (gestionada && !autoinicio)}
            onchange={(e) => {
              const activo = e.currentTarget.checked;
              e.currentTarget.checked = autoinicio;
              void acciones.hacer(async () => (inicio.datos = await ipc.inicioConSistema(activo)));
            }}
          /></label
        >
        {#if gestionada}<p class="ayuda">{textos.ui.inicioHub}</p>{/if}
      </section>
      <EstadoCarga
        cargando={inicio.cargando}
        fallo={inicio.fallo}
        reintentar={() => void consultarInicio()}
      />
    {:else if seccion === 'apariencia'}
      <!-- Una sola tarjeta y el mismo orden que Ajustes → Apariencia en NB Sound:
           idioma, estilo, temas por grupo, tipografía y tamaño. -->
      <section class="apariencia" aria-labelledby="t-apariencia">
        <h2 id="t-apariencia">{textos.ui.apariencia}</h2>
        <div class="ajuste">
          <span class="rotulo">{textos.ui.idioma}</span>
          <div class="escalas" role="radiogroup" aria-label={textos.ui.idioma}>
            {#each IDIOMAS as i (i)}
              <button
                type="button"
                role="radio"
                lang={i}
                aria-checked={(aparienciaActual.actual.idioma ?? 'es') === i}
                class:activa={(aparienciaActual.actual.idioma ?? 'es') === i}
                disabled={acciones.ocupado}
                onclick={() => void acciones.hacer(() => aparienciaActual.cambiar('idioma', i))}
                >{NOMBRE_DEL_IDIOMA[i]}</button
              >
            {/each}
          </div>
        </div>

        <h3>{t.ajustes.lenguaje}</h3>
        <div class="lenguajes" role="radiogroup" aria-label={t.ajustes.lenguaje}>
          {#each DESIGN_STYLES as l (l)}
            <button
              type="button"
              role="radio"
              class="lenguaje"
              aria-checked={aparienciaActual.actual.lenguaje === l}
              disabled={acciones.ocupado}
              onclick={() => void acciones.hacer(() => aparienciaActual.cambiar('lenguaje', l))}
            >
              <span class="muestra-lenguaje" data-estilo={l} aria-hidden="true"
                ><i></i><span><i></i><i></i></span></span
              >
              <strong>{t.lenguajes[l].nombre}</strong><small>{t.lenguajes[l].texto}</small>
            </button>
          {/each}
        </div>

        {#each GRUPOS_TEMAS as grupo (grupo)}
          {@const delGrupo = temas.filter((x) => x.grupo === grupo)}
          {#if delGrupo.length}
            <h3>{t.gruposTemas[grupo]}</h3>
            <div class="temas" role="radiogroup" aria-label={t.gruposTemas[grupo]}>
              {#each delGrupo as tema (tema.id)}
                {@const elegido = aparienciaActual.actual.tema === tema.id}
                <button
                  type="button"
                  role="radio"
                  class="tema"
                  class:elegido
                  aria-checked={elegido}
                  disabled={acciones.ocupado}
                  onclick={() =>
                    void acciones.hacer(() => aparienciaActual.cambiar('tema', tema.id))}
                >
                  <span
                    class="maqueta-tema"
                    style:--fondo={tema.colores.fondo}
                    style:--superficie={tema.colores.superficieAlt}
                    style:--elevado={tema.colores.fondoElevado}
                    style:--acento={tema.colores.acento}
                    aria-hidden="true"
                  >
                    <span class="maqueta-lateral"></span>
                    <span class="maqueta-principal">
                      <span class="maqueta-cabecera"></span>
                      <span class="maqueta-cuerpo">
                        <span class="maqueta-tarjeta"></span>
                        <span class="maqueta-boton"></span>
                      </span>
                    </span>
                  </span>
                  <!-- check-i18n: no es texto: los nombres propios de los temas son los mismos en toda la suite. -->
                  <span class="nombre-tema">{tema.nombre}</span>
                </button>
              {/each}
            </div>
          {/if}
        {/each}

        <h3>{textos.ui.tipografia}</h3>
        <div class="tipografias" role="radiogroup" aria-label={textos.ui.tipografia}>
          {#each TIPOGRAFIAS as f (f)}
            {@const elegida = aparienciaActual.actual.tipografia === f}
            <button
              type="button"
              role="radio"
              class="tipografia"
              class:elegido={elegida}
              aria-checked={elegida}
              disabled={acciones.ocupado}
              style:font-family={`'${f}', system-ui, sans-serif`}
              onclick={() => void acciones.hacer(() => aparienciaActual.cambiar('tipografia', f))}
            >
              <!-- check-i18n: no es texto: el nombre propio de la familia tipográfica. -->
              <strong>{f.replace(/^IBM /, '')}</strong>
              <span>{t.ajustes.muestraTexto}</span>
            </button>
          {/each}
        </div>

        <div class="ajuste" bind:this={grupoEscala}>
          <span class="rotulo">{t.ajustes.escala}</span>
          <div class="escalas" role="radiogroup" aria-label={t.ajustes.escala}>
            {#each ESCALAS as v (v)}
              <button
                type="button"
                role="radio"
                aria-checked={aparienciaActual.actual.escala === v}
                class:activa={aparienciaActual.actual.escala === v}
                disabled={acciones.ocupado}
                onclick={() =>
                  void acciones
                    .hacer(() => aparienciaActual.cambiar('escala', v))
                    .then(() =>
                      requestAnimationFrame(() => grupoEscala?.scrollIntoView({ block: 'center' }))
                    )}>{porcentaje(v)}</button
              >
            {/each}
          </div>
        </div>
      </section>
    {:else if seccion === 'avisos'}
      <section aria-labelledby="t-avisos">
        <h2 id="t-avisos">{textos.ui.avisos}</h2>
        <EstadoCarga
          cargando={configuracion.cargando && !borrador}
          fallo={configuracion.fallo}
          reintentar={() => void cargar()}
        />
        {#if borrador}
          <div class="filas-ajuste">
            <span>{t.ajustes.pausa}</span>
            <MenuSelector
              ancho
              controlado
              deshabilitado={acciones.ocupado}
              valor={borrador.pausaCadaMin}
              ariaLabel={t.ajustes.pausa}
              opciones={intervalos(120)}
              onchange={(v) => avisos({ pausaCadaMin: v })}
            />
            <span>{t.ajustes.vista}</span>
            <MenuSelector
              ancho
              controlado
              deshabilitado={acciones.ocupado}
              valor={borrador.vistaCadaMin}
              ariaLabel={t.ajustes.vista}
              opciones={intervalos(120).filter((o) => o.valor === 0 || o.valor >= 15)}
              onchange={(v) => avisos({ vistaCadaMin: v })}
            />
            <span>{t.ajustes.agua}</span>
            <MenuSelector
              ancho
              controlado
              deshabilitado={acciones.ocupado}
              valor={borrador.aguaCadaMin}
              ariaLabel={t.ajustes.agua}
              opciones={intervalos(120)}
              onchange={(v) => avisos({ aguaCadaMin: v })}
            />
            <span>{textos.ui.jornadaDesde}</span>
            <input
              type="time"
              disabled={acciones.ocupado}
              value={hora(borrador.jornadaDesde)}
              aria-label={textos.ui.jornadaDesde}
              onchange={(e) => avisos({ jornadaDesde: minutos(e.currentTarget.value) })}
            />
            <span>{textos.ui.jornadaHasta}</span>
            <input
              type="time"
              disabled={acciones.ocupado}
              value={hora(borrador.jornadaHasta)}
              aria-label={textos.ui.jornadaHasta}
              onchange={(e) => avisos({ jornadaHasta: minutos(e.currentTarget.value) })}
            />
          </div>
          <div class="dias-aviso">
            <DiasSemana valor={borrador.jornadaDias} onchange={(v) => avisos({ jornadaDias: v })} />
          </div>
          <label class="check"
            ><span>{textos.ui.avisosTomas}</span><input
              type="checkbox"
              role="switch"
              checked={borrador.tomas}
              disabled={acciones.ocupado}
              onchange={(e) => {
                const activo = e.currentTarget.checked;
                e.currentTarget.checked = borrador?.tomas ?? false;
                avisos({ tomas: activo });
              }}
            /></label
          >
          <Boton
            type="button"
            disabled={acciones.ocupado}
            onclick={() => void acciones.hacer(() => ipc.avisosPosponer(30))}
            >{textos.ui.posponer}</Boton
          >
        {/if}
      </section>
    {:else if seccion === 'copias' && vinculada}
      {#await import('#lib/ui/escritorio/AvisoHub.svelte') then m}<m.default
          descripcion={t.hub.gestionadoCopia}
          onabrir={() => (seccion = 'hub')}
        />{/await}
    {:else if seccion === 'copias'}
      {#key reintento}{#await import('#lib/ui/BloqueCopia.svelte') then m}<m.default
          />{:catch}<EstadoCarga
            cargando={false}
            fallo="COMPONENT_UNAVAILABLE"
            reintentar={() => reintento++}
          />{/await}{/key}
    {:else if seccion === 'hub'}
      {#if aplicacion.datos}{#await import('#lib/ui/escritorio/AccesoHub.svelte') then m}<m.default
            {gestionada}
          />{/await}{/if}
      {#await import('#lib/ui/escritorio/IntegracionSuite.svelte') then m}<m.default />{/await}
    {:else if seccion === 'permisos'}
      {#key reintento}{#await import('#lib/ui/permisos/SeccionPermisos.svelte')}
          <EstadoCarga cargando={true} fallo={null} reintentar={() => {}} />
        {:then m}<m.default />{:catch}
          <EstadoCarga
            cargando={false}
            fallo="COMPONENT_UNAVAILABLE"
            reintentar={() => reintento++}
          />
        {/await}{/key}
    {:else if seccion === 'red'}
      <section class="red" aria-labelledby="t-red">
        <h2 id="t-red">{t.ajustes.privacidad}</h2>
        <p class="ayuda">{textos.ui.sinTelemetria}</p>
        <EstadoCarga
          cargando={red.cargando && !red.datos}
          fallo={red.fallo}
          reintentar={() => void red.cargar(ipc.politicaRed)}
        />
        {#if red.datos}
          <label class="check"
            ><span>{textos.ui.permitirRed}</span><input
              type="checkbox"
              role="switch"
              checked={red.datos.general}
              disabled={acciones.ocupado}
              onchange={(e) => {
                const v = e.currentTarget.checked;
                e.currentTarget.checked = red.datos?.general ?? false;
                void acciones.hacer(() => politica(null, v));
              }}
            /></label
          >
          <label class="check"
            ><span>{textos.ui.off}</span><input
              type="checkbox"
              role="switch"
              checked={red.datos.servicios.includes('openFoodFacts')}
              disabled={acciones.ocupado}
              onchange={(e) => {
                const v = e.currentTarget.checked;
                e.currentTarget.checked = red.datos?.servicios.includes('openFoodFacts') ?? false;
                void acciones.hacer(() => politica('openFoodFacts', v));
              }}
            /></label
          >
          <p class="ayuda">{textos.ui.offConsentimiento}</p>
          <label class="check"
            ><span>{textos.ui.actualizaciones}</span><input
              type="checkbox"
              role="switch"
              checked={red.datos.servicios.includes('actualizaciones')}
              disabled={acciones.ocupado}
              onchange={(e) => {
                const v = e.currentTarget.checked;
                e.currentTarget.checked = red.datos?.servicios.includes('actualizaciones') ?? false;
                void acciones.hacer(() => politica('actualizaciones', v));
              }}
            /></label
          >
          <p class="ayuda">{textos.ui.actualizacionesConsentimiento}</p>
        {/if}
      </section>
    {:else if seccion === 'atajos'}
      <section aria-labelledby="t-atajos">
        <h2 id="t-atajos">{t.ajustes.atajos}</h2>
        <dl class="atajos">
          {#each t.atajos as a (a.teclas)}
            <div>
              <!-- check-i18n: no es texto: las teclas se escriben igual en todos los idiomas. -->
              <dt><kbd>{a.teclas}</kbd></dt>
              <dd>{a.accion}</dd>
            </div>
          {/each}
        </dl>
      </section>
    {:else if seccion === 'acerca'}
      <section>
        <div class="marca-acerca">
          <Logo />
          <div>
            <strong>{textos.app.nombre}</strong>
            {#if version}<span class="ayuda">{version}</span>{/if}
          </div>
        </div>
        <p class="ayuda">{textos.ui.sinTelemetria}</p>
        <p class="ayuda">{t.comun.noEsDiagnostico}</p>
        <p class="ayuda">{t.ajustes.acercaLicencia}</p>
        <p class="ayuda">{t.ajustes.acercaTerceros}</p>
        <div class="actualizaciones" aria-labelledby="titulo-actualizaciones">
          <h3 id="titulo-actualizaciones">{textos.ui.actualizaciones}</h3>
          {#if gestionada}{#await import('#lib/ui/escritorio/AvisoHub.svelte') then m}<m.default
                descripcion={textos.ui.actualizacionesHub}
                onabrir={() => (seccion = 'hub')}
              />{/await}{:else if aplicacion.datos}
            <Boton
              type="button"
              variante="contorno"
              disabled={acciones.ocupado ||
                !red.datos?.general ||
                !red.datos?.servicios.includes('actualizaciones')}
              onclick={() =>
                void acciones.hacer(async () => {
                  actualizacion = await ipc.actualizacionBuscar();
                  buscada = true;
                }, false)}>{textos.ui.buscarActualizacion}</Boton
            >
            {#if actualizacion}<div class="resultado">
                <strong>{actualizacion.version}</strong>
                <p>{actualizacion.notas ?? ''}</p>
                <Boton
                  type="button"
                  variante="primario"
                  disabled={acciones.ocupado}
                  onclick={() => void acciones.hacer(ipc.actualizacionInstalar, false)}
                  >{textos.ui.instalarActualizacion}</Boton
                >
              </div>{:else if buscada}<p class="ayuda">{textos.ui.sinActualizacion}</p>{/if}
          {/if}
        </div>
      </section>
    {/if}
  </div>
</div>

<style>
  /* Misma disposición que los Ajustes de NB Sound: índice fijo a la izquierda con
     píldoras, y a la derecha el título y las tarjetas de la sección. */
  /* Vista fijada (AppShell): cada columna se desplaza por su cuenta y sin barras
     a la vista, así el índice se recorre entero aunque la sección sea larga. */
  .ajustes {
    display: grid;
    grid-template-columns: 14rem minmax(0, 1fr);
    gap: var(--ns-espacio-6);
    height: 100%;
    min-height: 0;
  }
  .ajustes-indice {
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: none;
  }
  .ajustes-indice [role='tablist'] {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
  }
  .ajustes-detalle {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-5);
    max-width: 56rem;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
    padding-bottom: var(--ns-espacio-6);
  }
  .ajustes-detalle > h1.solo-lectores {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
    border: 0;
  }
  .ajustes-detalle > :global(section),
  .ajustes-detalle :global(section.panel) {
    margin: 0;
  }

  /* Un rótulo largo salta de línea: en la ventana estrecha se cortaba a media palabra. */
  .pestana-seccion {
    height: auto;
    padding-block: var(--sc-espacio-2);
    line-height: 1.25;
    white-space: normal;
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
    justify-content: flex-start;
    width: 100%;
    text-align: left;
    border: none;
    border-radius: var(--nb-radio-nav);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font-weight: 500;
    min-height: 2.75rem;
    padding: 0 var(--sc-espacio-4);
  }
  .pestana-seccion:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }
  .pestana-seccion.activa,
  .pestana-seccion.activa:hover:not(:disabled) {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    font-weight: 650;
  }
  .ajustes-detalle > section {
    padding: var(--sc-espacio-5);
    margin-bottom: var(--sc-espacio-4);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    box-shadow: var(--nb-sombra-tarjeta);
    background: var(--m3c-surface-container-high);
  }
  h3 {
    margin: 0 0 var(--sc-espacio-3);
  }
  .check:has(input[role='switch']) {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
  }
  .check input[role='switch'] {
    flex-shrink: 0;
  }
  /* Las horas, a la altura y el cuerpo de los selectores de la misma columna. */
  .filas-ajuste > input {
    width: 100%;
    /* Altura fija: WebKit suma la del selector de hora interno y lo dejaba más alto. */
    height: 2.25rem;
    min-height: 0;
    padding-block: 0;
    font-size: var(--sc-texto-sm);
  }
  /* Mismo tamaño que los interruptores de debajo («Avisos de tomas»), que son `label`. */
  .filas-ajuste > span {
    font-size: var(--sc-texto-sm);
  }
  .actualizaciones {
    border-top: 1px solid var(--m3c-outline-variant);
    padding-top: var(--sc-espacio-4);
  }
  .filas-ajuste {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 14rem;
    align-items: center;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  /* Las tres tarjetas de estilo pasan a una columna cuando el detalle no les da
     al menos 10rem a cada una (ventanas medianas con el índice al lado). */
  .lenguajes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr));
    gap: var(--ns-espacio-3);
  }
  .lenguaje {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-3);
    border: 2px solid transparent;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    cursor: pointer;
    text-align: left;
    white-space: normal;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .lenguaje[aria-checked='true'] {
    border-color: var(--m3c-primary);
  }
  .lenguaje small {
    color: var(--m3c-on-surface-variant);
  }
  .muestra-lenguaje {
    display: flex;
    width: 100%;
    height: 4rem;
    gap: var(--ns-espacio-2);
    background: var(--m3c-surface);
    padding: var(--ns-espacio-2);
  }
  .muestra-lenguaje i {
    display: block;
    background: var(--m3c-primary-container);
    width: 1rem;
    height: 100%;
    border-radius: var(--ns-radio-sm);
  }
  .muestra-lenguaje span {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--ns-espacio-1);
  }
  .muestra-lenguaje span i {
    width: 100%;
  }
  .muestra-lenguaje[data-estilo='material'] {
    border-radius: var(--ns-radio-lg);
  }
  .muestra-lenguaje[data-estilo='cupertino'] > i {
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
  }
  .muestra-lenguaje[data-estilo='fluent'] i {
    border-radius: 0;
    border-left: 3px solid var(--m3c-primary);
  }
  .ajuste {
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }
  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }
  .escalas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-1);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-segmentado);
  }
  .escalas button {
    min-width: 3.5rem;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: 0;
    border-radius: var(--nb-radio-segmento);
    background: none;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }
  .escalas button:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }
  .escalas button.activa {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .temas {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
    gap: var(--ns-espacio-2);
  }
  .tema,
  .tipografia {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-2);
    border: 2px solid transparent;
    border-radius: var(--nb-radio-campo);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .tema.elegido,
  .tipografia.elegido {
    border-color: var(--m3c-primary);
  }
  .maqueta-tema {
    position: relative;
    display: flex;
    width: 100%;
    height: 3.5rem;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    background: var(--fondo);
  }
  .maqueta-lateral {
    width: 24%;
    height: 100%;
    background: var(--superficie);
  }
  .maqueta-principal {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }
  .maqueta-cabecera {
    width: 100%;
    height: 30%;
    background: var(--elevado);
  }
  .maqueta-cuerpo {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-1);
  }
  .maqueta-tarjeta {
    flex: 1 1 auto;
    height: 80%;
    border-radius: var(--ns-radio-sm);
    background: var(--superficie);
  }
  .maqueta-boton {
    width: 1rem;
    height: 80%;
    border-radius: var(--ns-radio-sm);
    background: var(--acento);
  }
  .nombre-tema {
    overflow: hidden;
    font-size: var(--ns-texto-xs);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .tipografias {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--ns-espacio-2);
  }
  .tipografia span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }
  .apariencia {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }
  .apariencia h3 {
    margin: var(--ns-espacio-3) 0 0;
    font-size: var(--ns-texto-md);
  }
  .ajustes-detalle h2 {
    margin: 0 0 var(--ns-espacio-3);
    font-size: var(--ns-texto-lg);
  }
  .apariencia h2 {
    margin: 0;
  }
  .atajos {
    margin: 0;
  }
  .atajos div {
    display: grid;
    grid-template-columns: 9rem minmax(0, 1fr);
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-2);
  }
  .atajos dd {
    margin: 0;
  }
  .marca-acerca {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-4);
    margin-bottom: var(--sc-espacio-4);
    --logo-tamano: 3.5rem;
  }
  .marca-acerca > div {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
  }
  kbd {
    padding: 0.15rem var(--sc-espacio-2);
    border-radius: var(--sc-radio-sm);
    background: var(--m3c-surface-container-highest);
    font-family: var(--sc-font-mono);
    font-size: var(--sc-texto-xs);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .ajustes {
    grid-template-columns: 10rem minmax(0, 1fr);
    gap: var(--sc-espacio-3);
  }
  .ajustes-detalle {
    container: detalle / inline-size;
  }
  @container detalle (max-width: 34rem) {
    .filas-ajuste {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--sc-espacio-1) var(--sc-espacio-3);
    }
  }
  :global(.carcasa[data-ancho='compacto']) .ajustes {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
  }
  :global(.carcasa[data-ancho='compacto']) .ajustes-indice [role='tablist'] {
    flex-direction: row;
    overflow-x: auto;
  }
  :global(.carcasa[data-ancho='compacto']) .pestana-seccion {
    flex: 0 0 auto;
    width: auto;
  }
  :global(.carcasa[data-ancho='compacto']) .filas-ajuste {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.carcasa[data-ancho='compacto']) .lenguajes {
    grid-template-columns: minmax(0, 1fr);
  }
  .tipografia {
    white-space: normal;
    min-width: 0;
  }
  .dias-aviso {
    margin-bottom: var(--sc-espacio-3);
  }
  .red p.ayuda {
    margin: 0 0 var(--sc-espacio-3);
  }
</style>
