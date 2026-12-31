<script lang="ts">
  import { untrack } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import {
    diarioEscribir,
    diarioSugerir,
    nocheAnotar,
    cafeinaTomar,
    cuerpoPesar,
    cuerpoPareceDeOtraPersona,
    type Hoy
  } from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { hora, horasDeMinutos, minutos, numero } from '#lib/core/dia.ts';
  import { pasoDe } from '#lib/core/paso.ts';
  import { causas, type Causas } from '#lib/core/ipc/escritorio.ts';

  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEscritorio } from '#lib/i18n/escritorio/index.ts';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';

  let {
    datos,
    registro = $bindable()
  }: { datos: Hoy; registro: 'diario' | 'descanso' | 'cafeina' | 'peso' | null } = $props();
  const acciones = new Acciones();
  async function pesar(valor: number) {
    const resultado = await cuerpoPesar(valor);
    confirmarPeso = null;
    peso = undefined;
    registro = null;
    if (resultado.falsaSubida) notificar.informacion(textos.ui.falsaSubida, resultado.falsaSubida);
  }
  let peso = $state<number | undefined>();
  let confirmarPeso = $state<number | null>(null);
  $effect(() => {
    if (registro === 'peso' && peso === undefined && datos.peso !== null) {
      peso = datos.peso;
    }
  });
  let texto = $state('');
  let animo = $state(3);
  let energia = $state(3);
  let estres = $state(3);
  let horas = $state(8);
  let despertar = $state('07:00');
  let pulso = $state<number | undefined>();
  let pasos = $state<number | undefined>();
  let verCurva = $state(false);
  const curva = new Recurso<Causas>();
  const cargarCurva = () => curva.cargar(causas);
  $effect(() => {
    if (registro !== 'cafeina' || !verCurva) return;
    void cambios.version;
    void cargarCurva();
    return () => curva.cancelar();
  });
  let fuente = $state('');
  let mg = $state(80);
  let sugerida = $state(false);
  $effect(() => {
    if (registro !== 'descanso') return;
    const noche = untrack(() => datos.noche);
    if (!noche) return;
    horas = horasDeMinutos(noche.minutos);
    if (noche.despertar !== null) despertar = hora(noche.despertar);
    pulso = noche.pulso ?? undefined;
    pasos = noche.pasos ?? undefined;
  });
</script>

{#if registro === 'peso'}<Cajon
    titulo={textos.ui.pesoRapido}
    icono="cuerpo"
    oncerrar={() => {
      confirmarPeso = null;
      registro = null;
    }}
    ><form
      class="registro-formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (peso === undefined) return;
        const valor = peso;
        void acciones.hacer(async () => {
          const ajeno = await cuerpoPareceDeOtraPersona(valor);
          if (ajeno !== null) {
            confirmarPeso = valor;
          } else {
            await pesar(valor);
          }
        }, false);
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
      >
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.registrar}</Boton
      >
    </form></Cajon
  >
  {#if confirmarPeso !== null}<DialogoConfirmar
      abierto={true}
      titulo={textos.ui.peso}
      mensaje={textos.ui.pesoAjeno}
      textoConfirmar={textos.comun.confirmar}
      onconfirmar={() =>
        void acciones.hacer(async () => {
          if (confirmarPeso === null) return;
          await pesar(confirmarPeso);
        }, false)}
      oncerrar={() => (confirmarPeso = null)}
    />{/if}{/if}
{#if registro === 'diario'}<Cajon
    titulo={textos.ui.diario}
    icono="editar"
    oncerrar={() => (registro = null)}
    ><form
      class="registro-formulario"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          await diarioEscribir({ texto, animo, energia, estres, etiquetas: [] });
          texto = '';
          sugerida = false;
          registro = null;
        });
      }}
    >
      <p class="ayuda">{textos.ui.diarioSub}</p>
      <label
        >{textos.ui.nota}<textarea bind:value={texto} maxlength="5000" required></textarea></label
      >
      <div class="escalas">
        {#each [{ k: 'animo', t: textos.ui.animo, v: animo }, { k: 'energia', t: textos.ui.energiaDiario, v: energia }, { k: 'estres', t: textos.ui.estres, v: estres }] as e (e.k)}
          <div class="escala-diario">
            <span>{e.t}</span>
            <Segmentado
              etiqueta={e.t}
              valor={e.v}
              opciones={[1, 2, 3, 4, 5].map((n) => ({ valor: n, etiqueta: String(n) }))}
              onchange={(n) => {
                if (e.k === 'animo') animo = n;
                else if (e.k === 'energia') energia = n;
                else estres = n;
              }}
            />
          </div>
        {/each}
      </div>
      <div class="acciones">
        <Boton type="submit" variante="primario" disabled={acciones.ocupado}
          >{textos.comun.guardar}</Boton
        ><Boton
          type="button"
          disabled={acciones.ocupado || !texto.trim()}
          onclick={() =>
            void acciones.hacer(async () => {
              const s = await diarioSugerir(texto);
              animo = s.animo;
              energia = s.energia;
              estres = s.estres;
              sugerida = true;
            }, false)}>{textos.ui.sugerir}</Boton
        >
      </div>
      {#if sugerida}<p class="ayuda">{textos.ui.sugerencia}</p>{/if}
    </form></Cajon
  >{/if}
{#if registro === 'descanso'}<Cajon
    titulo={textos.ui.descanso}
    icono="reloj"
    oncerrar={() => (registro = null)}
    ><form
      class="registro-formulario"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          await nocheAnotar({
            minutos: Math.round(horas * 60),
            despertar: minutos(despertar),
            pulso: pulso ?? null,
            pasos: pasos ?? null
          });
          registro = null;
        });
      }}
    >
      <div class="campos">
        <label
          >{textos.ui.horasSueno}<input
            type="number"
            bind:value={horas}
            min="0"
            max="16"
            step={pasoDe(horas, 0.1)}
            required
          /></label
        ><label>{textos.ui.despertar}<input type="time" bind:value={despertar} required /></label
        ><label
          >{textos.ui.pulso}<input type="number" bind:value={pulso} min="30" max="140" /></label
        ><label
          >{textos.ui.pasos}<input type="number" bind:value={pasos} min="0" max="200000" /></label
        >
      </div>
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.guardar}</Boton
      >
    </form></Cajon
  >{/if}
{#if registro === 'cafeina'}<Cajon
    titulo={textos.ui.cafeina}
    icono="mas"
    oncerrar={() => (registro = null)}
    ><form
      class="registro-formulario"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          await cafeinaTomar(fuente, mg);
          fuente = '';
        });
      }}
    >
      <div class="campos">
        <label>{textos.ui.fuente}<input bind:value={fuente} required maxlength="30" /></label><label
          >{textos.ui.cafeinaMg}<input
            type="number"
            bind:value={mg}
            min="1"
            max="600"
            required
          /></label
        >
      </div>
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.registrar}</Boton
      >{#if datos.cafeina}<p class="ayuda">
          {numero(datos.cafeina.hoyMg)}
          {textos.unidades.mg} · {textos.comun.hoy}
        </p>{/if}
    </form>
    <Boton aria-expanded={verCurva} onclick={() => (verCurva = !verCurva)}
      >{textosEscritorio.causas.cafe}</Boton
    >
    {#if verCurva}
      <EstadoCarga
        cargando={curva.cargando}
        fallo={curva.fallo}
        reintentar={() => void cargarCurva()}
      />
      {#if curva.datos && !curva.fallo}
        {@const d = curva.datos}
        {#await import('#lib/ui/escritorio/CurvaCafeina.svelte') then m}
          <m.default
            puntos={d.curvaCafeina}
            dormir={d.dormir}
            limite={d.limite}
            tolerable={d.tolerableMg}
            etiqueta={textosEscritorio.causas.cafe}
            textoDormir={textosEscritorio.causas.dormir}
            textoLimite={textosEscritorio.causas.limite}
          />
        {/await}
      {/if}
    {/if}
  </Cajon>{/if}

<style>
  .escalas {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .escala-diario {
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    font-size: var(--sc-texto-sm);
  }
</style>
