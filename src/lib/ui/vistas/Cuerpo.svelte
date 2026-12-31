<!--
  @component
  Espacio Cuerpo: peso y medidas, rutinas y ayuno, con la subvista en `?vista=`.
  Peso y medidas abre con la gráfica de evolución y, debajo, la composición y el
  historial en dos columnas.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Recurso, Acciones } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { diaLegible, diaLocal, numero } from '#lib/core/dia.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { pasoDe } from '#lib/core/paso.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Metrica from '#lib/ui/Metrica.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import GraficaPeso from '#lib/ui/escritorio/GraficaPeso.svelte';
  import Composicion from '#lib/ui/escritorio/Composicion.svelte';
  import HistorialCuerpo from '#lib/ui/evolucion/HistorialCuerpo.svelte';

  const sub = subvista('cuerpo', 'cuerpo');
  $effect(() => sub.recordar());
  const vista = $derived(sub.actual);
  const secciones = $derived([
    { id: 'cuerpo', titulo: t.espacios.pesoYMedidas },
    { id: 'rutinas', titulo: textos.nav.rutinas },
    { id: 'ayuno', titulo: textos.nav.ayuno }
  ]);

  const recurso = new Recurso<ipc.ResumenCuerpo>();
  const acciones = new Acciones();
  let registro = $state<'peso' | 'cinta' | 'entrenamiento' | null>(null);
  let peso = $state<number | undefined>();
  let confirmarPeso = $state<number | null>(null);
  let cintura = $state(80);
  let cuello = $state(35);
  let cadera = $state<number | undefined>();
  let categoria = $state<ipc.Categoria>('cardio');
  let intensidad = $state<ipc.Intensidad>('moderada');
  let minutos = $state(30);
  let rango = $state(90);
  const datos = $derived(recurso.datos);
  const cargar = () => recurso.cargar(ipc.cuerpoResumen);
  $effect(() => {
    if (vista !== 'cuerpo') return;
    void cambios.version;
    void cargar();
    return () => recurso.cancelar();
  });
  onDestroy(() => recurso.cancelar());
  const desde = $derived.by(() => {
    const d = new Date(`${diaLocal()}T12:00:00`);
    d.setDate(d.getDate() - rango);
    return diaLocal(d);
  });
  const serie = $derived((datos?.serie ?? []).filter((p) => p.dia >= desde));
  async function guardarPesaje(valor: number) {
    const resultado = await ipc.cuerpoPesar(valor);
    confirmarPeso = null;
    peso = undefined;
    registro = null;
    // El cajón ya está cerrado: dentro de él, este aviso no llegaba a verse.
    if (resultado.falsaSubida) notificar.informacion(textos.ui.falsaSubida, resultado.falsaSubida);
  }
</script>

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.cuerpo}</h1>
  </div>
  {#if vista === 'cuerpo'}
    <div class="acciones">
      <Boton type="button" onclick={() => (registro = 'cinta')}>{textos.ui.cinta}</Boton><Boton
        type="button"
        onclick={() => (registro = 'entrenamiento')}>{textos.ui.entrenamiento}</Boton
      ><Boton type="button" variante="primario" icono="mas" onclick={() => (registro = 'peso')}
        >{textos.ui.peso}</Boton
      >
    </div>
  {/if}
</div>
<Secciones
  clave="cuerpo"
  opciones={secciones}
  bind:actual={() => vista, (v) => (sub.actual = v as typeof vista)}
  etiqueta={textos.nav.cuerpo}
/>
<div id="cuerpo-contenido" role="tabpanel" aria-labelledby={`cuerpo-${vista}`}>
  {#if vista === 'rutinas'}{#await import('./Rutinas.svelte')}<EstadoCarga
        cargando={true}
        fallo={null}
        reintentar={() => {}}
      />{:then m}<m.default />{/await}
  {:else if vista === 'ayuno'}{#await import('./Ayuno.svelte')}<EstadoCarga
        cargando={true}
        fallo={null}
        reintentar={() => {}}
      />{:then m}<m.default />{/await}
  {:else}
    <EstadoCarga
      cargando={recurso.cargando && !datos}
      fallo={recurso.fallo}
      reintentar={() => void cargar()}
    />
    {#if datos && !recurso.fallo}
      <section class="panel evolucion-peso" aria-labelledby="titulo-tendencia">
        <div class="metricas">
          <Metrica
            titulo={textos.ui.peso}
            valor={datos.ultimo?.pesoKg ?? null}
            unidad="kg"
          /><Metrica
            titulo={textos.ui.tendencia}
            valor={datos.ultimo?.tendenciaKg ?? null}
            unidad="kg"
          /><Metrica titulo={textos.ui.objetivo} valor={datos.pesoMetaKg} unidad="kg" /><Metrica
            titulo={textos.ui.imc}
            valor={datos.ultimo?.imc ?? null}
          />
        </div>
        <div class="cabecera-grafica">
          <h2 id="titulo-tendencia">{textos.ui.tendencia}</h2>
          {#if datos.cambio30 !== null}<span class="ayuda tabular"
              >{t.espacios.cambio30(
                `${datos.cambio30 > 0 ? '+' : ''}${numero(datos.cambio30, 1)}`
              )}</span
            >{/if}
          <Segmentado
            etiqueta={t.espacios.verMasDias}
            valor={rango}
            opciones={[30, 90, 180].map((v) => ({ valor: v, etiqueta: t.espacios.diasCount(v) }))}
            onchange={(v) => (rango = v)}
          />
        </div>
        {#if serie.length >= 1}<GraficaPeso
            {serie}
            meta={datos.pesoMetaKg}
            etiqueta={textos.ui.tendencia}
            textoMeta={textos.ui.objetivo}
            textoTendencia={textos.ui.tendencia}
          />{:else}<EstadoVacio titulo={textos.comun.vacio} />{/if}
        <div class="pie-grafica">
          <p class="ayuda">{textos.comun.estimacion}</p>
          <Boton
            type="button"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(async () => {
                const c = await ipc.cuerpoCalibrar();
                notificar.informacion(c.calibro ? textos.ui.calibrado : textos.ui.faltanDatos);
              }, false)}>{textos.ui.calibrar}</Boton
          >
        </div>
      </section>
      <div class="dos-columnas-cuerpo">
        <div class="col-cuerpo">
          <Composicion />
          <section class="panel">
            <h2>{textos.ui.hitos}</h2>
            <div class="hitos">
              {#each datos.hitos.filter((h) => h.logrado) as h}<span class="hito tabular"
                  >{numero(h.pesoKg, 1)}
                  {textos.unidades.kg}{h.dia ? ` · ${diaLegible(h.dia)}` : ''}</span
                >{:else}<p class="ayuda">{textos.comun.vacio}</p>{/each}
            </div>
          </section>
        </div>
        <div class="col-cuerpo">
          <HistorialCuerpo entrenos={datos.entrenos} historial={datos.historial} />
        </div>
      </div>
    {/if}
  {/if}
</div>

{#if registro === 'peso'}<Cajon
    titulo={textos.ui.peso}
    icono="cuerpo"
    oncerrar={() => (registro = null)}
    ><form
      class="registro-formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (peso !== undefined) {
          const valor = peso;
          void acciones.hacer(async () => {
            const ajeno = await ipc.cuerpoPareceDeOtraPersona(valor);
            if (ajeno !== null) confirmarPeso = valor;
            else await guardarPesaje(valor);
          }, false);
        }
      }}
    >
      <label
        >{textos.ui.peso}<input
          type="number"
          bind:value={peso}
          min="25"
          max="350"
          step={pasoDe(peso, 0.1, 25)}
          required
        /></label
      ><Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.registrar}</Boton
      >
    </form></Cajon
  >{/if}
{#if registro === 'cinta'}<Cajon
    titulo={textos.ui.cinta}
    icono="cuerpo"
    oncerrar={() => (registro = null)}
    ><form
      class="registro-formulario"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          await ipc.cuerpoCinta({
            cinturaCm: cintura,
            cuelloCm: cuello,
            caderaCm: cadera ?? null
          });
          registro = null;
        });
      }}
    >
      <div class="campos">
        <label
          >{textos.ui.cintura}<input
            type="number"
            bind:value={cintura}
            min="40"
            max="250"
            step="0.1"
            required
          /></label
        ><label
          >{textos.ui.cuello}<input
            type="number"
            bind:value={cuello}
            min="20"
            max="80"
            step="0.1"
            required
          /></label
        ><label
          >{textos.ui.cadera}<input
            type="number"
            bind:value={cadera}
            min="50"
            max="250"
            step="0.1"
          /></label
        >
      </div>
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.registrar}</Boton
      >
    </form></Cajon
  >{/if}
{#if registro === 'entrenamiento'}<Cajon
    titulo={textos.ui.entrenamiento}
    icono="mas"
    oncerrar={() => (registro = null)}
    ><form
      onsubmit={(e) => {
        e.preventDefault();
        // Se cierra al guardar: con el cajón abierto, pulsar otra vez anotaba dos entrenos.
        void acciones.hacer(async () => {
          await ipc.cuerpoEntrenar(categoria, intensidad, minutos);
          registro = null;
        });
      }}
    >
      <div class="campos">
        <MenuSelector
          rotulo={textos.ui.categoria}
          bind:valor={categoria}
          opciones={Object.entries(textos.categorias).map(([valor, etiqueta]) => ({
            valor: valor as typeof categoria,
            etiqueta
          }))}
        /><MenuSelector
          rotulo={textos.ui.intensidad}
          bind:valor={intensidad}
          opciones={Object.entries(textos.intensidades).map(([valor, etiqueta]) => ({
            valor: valor as typeof intensidad,
            etiqueta
          }))}
        /><label
          >{textos.ui.minutos}<input
            type="number"
            bind:value={minutos}
            min="1"
            max="360"
            required
          /></label
        >
      </div>
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.registrar}</Boton
      >
    </form></Cajon
  >{/if}
<DialogoConfirmar
  abierto={confirmarPeso !== null}
  titulo={textos.ui.peso}
  mensaje={textos.ui.pesoAjeno}
  ocupado={acciones.ocupado}
  oncerrar={() => (confirmarPeso = null)}
  onconfirmar={() =>
    void acciones.hacer(async () => {
      if (confirmarPeso !== null) await guardarPesaje(confirmarPeso);
    })}
/>

<style>
  .cabecera-grafica {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-3);
    margin: var(--sc-espacio-4) 0 var(--sc-espacio-2);
  }
  .cabecera-grafica h2 {
    margin: 0;
  }
  .cabecera-grafica > :global(:last-child) {
    margin-left: auto;
  }
  .pie-grafica {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-2);
  }
  .pie-grafica p {
    margin: 0;
  }
  .evolucion-peso {
    container-type: inline-size;
  }
  .evolucion-peso .metricas {
    grid-template-columns: minmax(0, 1fr);
  }
  @container (min-width: 29rem) {
    .evolucion-peso .metricas {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @container (min-width: 59rem) {
    .evolucion-peso .metricas {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
  /* El historial (tabla y gráfica) pesa más que composición e hitos. */
  .dos-columnas-cuerpo {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.3fr);
    align-items: start;
    display: grid;
    gap: var(--sc-espacio-4);
  }
  .col-cuerpo {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    min-width: 0;
  }
  .col-cuerpo > :global(.panel) {
    margin-bottom: 0;
  }
  .hitos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .hito {
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--sc-ok) 16%, transparent);
    font-size: var(--sc-texto-sm);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .dos-columnas-cuerpo {
    grid-template-columns: 1fr;
  }
</style>
