<!--
  @component
  Ayuno, dentro del espacio Cuerpo. A la izquierda el reloj en vivo con su
  protocolo y la hora de inicio real, editable en un campo de hora; a la derecha
  las fases metabólicas, siempre visibles, con la actual marcada.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { diaLegible, diaLocal, numero } from '#lib/core/dia.ts';
  import { observarRelojVisible } from '#lib/core/reloj-visible.ts';
  import { horaActual, horaDeInicio, minutosDesde, minutosDesdeDia } from '#lib/core/ayuno-hora.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { mensajeError } from '#lib/i18n/errores.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import Anillo from '#lib/ui/Anillo.svelte';
  import Metrica from '#lib/ui/Metrica.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import ListaPaginada from '#lib/ui/ListaPaginada.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import FasesAyuno from '#lib/ui/escritorio/FasesAyuno.svelte';

  const recurso = new Recurso<ipc.EstadoAyuno>();
  const acciones = new Acciones();
  let horas = $state(16);
  let inicio = $state(horaActual());
  let ajuste = $state('');
  let ajusteDia = $state('');
  let aviso = $state<ipc.Aviso | null>(null);
  let objetivoRevisado = $state<number | null>(null);
  let reloj = $state(Date.now());
  const cargar = () => recurso.cargar(ipc.ayunoEstado);
  $effect(() => {
    void cambios.version;
    void cargar();
    return () => recurso.cancelar();
  });
  onDestroy(() => recurso.cancelar());
  $effect(() => {
    if (!recurso.datos?.enCurso) return;
    return observarRelojVisible(document, (ahora) => (reloj = ahora));
  });
  // El ajuste parte del inicio confirmado por Rust y solo se reescribe cuando ese inicio
  // cambia: releer el mismo ayuno no borra la hora que se está corrigiendo.
  const inicioConfirmado = $derived(recurso.datos?.enCurso?.inicio);
  $effect(() => {
    if (!inicioConfirmado) return;
    ajuste = horaDeInicio(inicioConfirmado);
    ajusteDia = inicioConfirmado.slice(0, 10);
  });
  // Cada lectura de Rust renueva la referencia para no contar dos veces el tiempo.
  const transcurrido = $derived(
    Math.max(0, (recurso.datos?.enCurso?.horas ?? 0) + (reloj - recurso.actualizadoEn) / 3600000)
  );
  const reloj24 = $derived(
    `${Math.floor(transcurrido).toString().padStart(2, '0')}:${Math.floor((transcurrido % 1) * 60)
      .toString()
      .padStart(2, '0')}:${Math.floor((transcurrido * 3600) % 60)
      .toString()
      .padStart(2, '0')}`
  );
  const hace = $derived(minutosDesde(inicio) ?? 0);

  async function comenzar(confirmado = false) {
    const objetivo = horas;
    const retroactivo = hace;
    const alerta = await ipc.ayunoComprobar(objetivo);
    if (horas !== objetivo || hace !== retroactivo) return;
    if (
      alerta &&
      !(confirmado && objetivoRevisado === objetivo && aviso?.motivo === alerta.motivo)
    ) {
      aviso = alerta;
      objetivoRevisado = objetivo;
      return;
    }
    await ipc.ayunoEmpezar(`${objetivo} h`, objetivo, retroactivo);
    aviso = null;
    objetivoRevisado = null;
  }
</script>

<EstadoCarga
  cargando={recurso.cargando && !recurso.datos}
  fallo={recurso.fallo}
  reintentar={() => void cargar()}
/>
{#if recurso.datos && !recurso.fallo}
  {@const d = recurso.datos}
  <div class="ayuno">
    {#if !d.activo}<section class="panel">
        <p class="ayuda">{textos.comun.estimacion}</p>
        <Boton
          type="button"
          variante="primario"
          disabled={acciones.ocupado}
          onclick={() => void acciones.hacer(() => ipc.perfilCambiar({ ayunoActivo: true }))}
          >{textos.ui.habilitarAyuno}</Boton
        >
      </section>
    {:else if d.enCurso}<section class="panel cronometro" aria-labelledby="titulo-ayuno">
        <h2 id="titulo-ayuno">{d.enCurso.protocolo}</h2>
        <Anillo
          valor={transcurrido}
          maximo={d.enCurso.horasMeta}
          etiqueta={textos.nav.ayuno}
          texto={reloj24}
          unidad={textos.ui.tiempoTranscurrido}
          animar={false}
          tono="ayuno"
        />
        <p class="tabular">
          {textos.ui.objetivo}: {d.enCurso.horasMeta}
          {textos.unidades.h} · {t.espacios.faseActual}: {t.ayuno.nombresFase[
            [0, 4, 12, 18, 24].findLastIndex((h) => transcurrido >= h)
          ]}
        </p>
        <form
          class="ajustar"
          onsubmit={(e) => {
            e.preventDefault();
            const minutos = minutosDesdeDia(ajusteDia, ajuste);
            if (minutos === null) {
              notificar.error(mensajeError('INVALID_INPUT'));
              return;
            }
            void acciones.hacer(() => ipc.ayunoAjustar(minutos));
          }}
        >
          <label
            >{textos.ui.fecha}<input
              type="date"
              bind:value={ajusteDia}
              max={diaLocal()}
              required
            /></label
          ><label>{textos.ui.horaInicio}<input type="time" bind:value={ajuste} required /></label
          ><Boton type="submit" disabled={acciones.ocupado}>{textos.comun.guardar}</Boton>
        </form>
        <Boton
          type="button"
          variante="primario"
          disabled={acciones.ocupado}
          onclick={() => void acciones.hacer(ipc.ayunoTerminar)}>{textos.comun.terminar}</Boton
        >
      </section>
    {:else}<form
        class="panel cronometro"
        onsubmit={(e) => {
          e.preventDefault();
          void acciones.hacer(() => comenzar(), false);
        }}
      >
        <h2>{textos.ui.elegirDuracion}</h2>
        <Anillo
          valor={0}
          maximo={horas}
          etiqueta={textos.nav.ayuno}
          texto={`${horas} ${textos.unidades.h}`}
          unidad={textos.ui.horasMeta}
          animar={false}
          tono="ayuno"
        />
        <Segmentado
          etiqueta={textos.ui.elegirDuracion}
          valor={horas}
          deshabilitado={acciones.ocupado}
          opciones={[12, 14, 16, 18, 20].map((v) => ({
            valor: v,
            etiqueta: `${v} ${textos.unidades.h}`
          }))}
          onchange={(v) => {
            horas = v;
            aviso = null;
            objetivoRevisado = null;
          }}
        />
        <div class="campos-inicio">
          <label
            >{textos.ui.horasMeta}<input
              type="number"
              bind:value={horas}
              min="1"
              max="72"
              required
              oninput={() => {
                aviso = null;
                objetivoRevisado = null;
              }}
            /></label
          ><label>{textos.ui.horaInicio}<input type="time" bind:value={inicio} required /></label>
        </div>
        {#if hace > 0}<p class="ayuda">{t.espacios.empezoHace(hace)}</p>{/if}
        <Boton type="submit" variante="primario" disabled={acciones.ocupado || hace > 2880}
          >{textos.comun.iniciar}</Boton
        >{#if aviso}<div class="resultado" role="alert">
            <strong>{textos.ui.ayunoAviso}</strong>
            <p>
              {aviso.motivo === 'tca'
                ? textos.ui.ayunoTca
                : aviso.motivo === 'glucosa'
                  ? textos.ui.ayunoGlucosa
                  : textos.ui.ayunoFrecuencia}
            </p>
            <div class="acciones">
              {#if aviso.alternativa !== null}<Boton
                  type="button"
                  onclick={() => {
                    if (aviso?.alternativa !== null && aviso?.alternativa !== undefined)
                      horas = aviso.alternativa;
                    aviso = null;
                    objetivoRevisado = null;
                  }}>{textos.ui.alternativa}</Boton
                >{/if}<Boton
                type="button"
                disabled={acciones.ocupado}
                onclick={() => void acciones.hacer(() => comenzar(true))}
                >{textos.comun.confirmar}</Boton
              ><Boton type="button" onclick={() => (aviso = null)}>{textos.comun.cancelar}</Boton>
            </div>
          </div>{/if}
      </form>{/if}
    <section class="panel">
      <h2>{textos.ui.historial}</h2>
      {#if d.historial.length === 0}<EstadoVacio titulo={textos.comun.vacio} />{:else}<ListaPaginada
          elementos={d.historial}
          limite={6}
        >
          {#snippet contenido(filas)}
            {#each filas as a (a.id)}<div class="fila">
                <span class="tabular"
                  >{diaLegible(a.dia)} · {a.protocolo} · {numero(a.horas, 1)}
                  {textos.unidades.h}</span
                ><BotonEliminar tamano="fila" eliminar={() => ipc.ayunoBorrar(a.id)} />
              </div>{/each}
          {/snippet}
        </ListaPaginada>{/if}
    </section>
    <div class="metricas-ayuno">
      <Metrica titulo={textos.ui.frecuenciaSemanal} valor={d.rachaSemanal} tono="ayuno" /><Metrica
        titulo={textos.ui.duracionMedia}
        valor={d.mediaHoras}
        unidad={textos.unidades.h}
        tono="ayuno"
      />
    </div>
    <FasesAyuno horas={d.enCurso ? transcurrido : 0} />
  </div>
  <p class="ayuda">{textos.comun.estimacion}</p>
{/if}

<style>
  .ayuno {
    align-items: stretch;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: var(--sc-espacio-4);
  }
  .ayuno > :global(.panel) {
    margin-bottom: 0;
  }
  .metricas-ayuno,
  .ayuno > :global(.panel-fases) {
    grid-column: 1 / -1;
  }
  .cronometro {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sc-espacio-4);
    padding: var(--sc-espacio-6);
    text-align: center;
    --anillo-tamano: 13rem;
    --anillo-texto: var(--sc-texto-3xl);
    background: linear-gradient(
      160deg,
      color-mix(in srgb, var(--sc-ayuno) 14%, var(--m3c-surface-container-high)),
      var(--m3c-surface-container-high) 70%
    );
  }
  .cronometro :global(.segmentado) {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    max-width: 100%;
  }
  .cronometro :global(.segmentado button) {
    min-width: 0;
    padding-inline: var(--sc-espacio-1);
    font-size: var(--sc-texto-sm);
  }
  .cronometro h2,
  .cronometro p {
    margin: 0;
  }
  .ajustar,
  .campos-inicio {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    justify-content: center;
    gap: var(--sc-espacio-3);
    text-align: left;
  }
  .ajustar input,
  .campos-inicio input {
    width: 8rem;
  }
  .ajustar input[type='date'] {
    width: 10rem;
  }
  .metricas-ayuno {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sc-espacio-3);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .ayuno {
    grid-template-columns: 1fr;
  }
</style>
