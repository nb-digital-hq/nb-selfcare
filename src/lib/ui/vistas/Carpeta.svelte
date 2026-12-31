<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { diaLegible, diaLocal, numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import { bienestarGuardar } from '#lib/core/ipc/index.ts';
  import { rangoVisual } from '#lib/core/rango.ts';
  import { mensajeError } from '#lib/i18n/errores.ts';

  const acciones = new Acciones();
  const recurso = new Recurso<ipc.Carpeta>();
  let anotando = $state(false);
  let nuevo = $state<ipc.NuevoResultado>({
    dia: diaLocal(),
    marcador: 'glucosaAyunas',
    valor: 0,
    nota: null,
    referenciaVault: null
  });
  let valorTexto = $state('');
  let anotandoPregunta = $state(false);
  let pregunta = $state('');
  let seleccion = $state<string | null>(null);
  /**
   * WHO-5: cinco preguntas de 0 (nunca) a 5 (todo el tiempo), `null` sin responder, como
   * en el teléfono. Con un 3 puesto de antemano, guardar sin tocar nada anotaba un índice
   * que nadie había contestado.
   */
  const SIN_RESPONDER: readonly (number | null)[] = [null, null, null, null, null];
  let respuestas = $state<(number | null)[]>([...SIN_RESPONDER]);
  const contestadas = $derived(respuestas.filter((r) => r !== null));
  const tonoPosicion = (p: string) =>
    p === 'dentro' ? 'ok' : p === 'sinRango' ? 'neutro' : 'alerta';

  $effect(() => {
    void cambios.version;
    void recurso.cargar(ipc.carpeta);
  });
  onDestroy(() => recurso.cancelar());

  const nombre = (k: string) => t.marcadores[k as keyof typeof t.marcadores] ?? k;
  const porMarcador = $derived.by(() => {
    const m = new Map<string, ipc.Resultado[]>();
    for (const r of recurso.datos?.resultados ?? [])
      m.set(r.marcador, [...(m.get(r.marcador) ?? []), r]);
    return [...m.entries()];
  });
  const marcador = (k: string) => recurso.datos?.marcadores.find((m) => m.clave === k);
  const rango = (m: ipc.Marcador | undefined) =>
    !m
      ? ''
      : m.minimo !== null && m.maximo !== null
        ? `${numero(m.minimo, 1)}–${numero(m.maximo, 1)} ${m.unidad}`
        : m.maximo !== null
          ? `< ${numero(m.maximo, 1)} ${m.unidad}`
          : `> ${numero(m.minimo ?? 0, 1)} ${m.unidad}`;

  async function hoja() {
    const hecho = await ipc.consultaPdf(
      {
        titulo: t.carpeta.hojaTitulo,
        generado: t.carpeta.generado,
        persona: t.carpeta.edad,
        tratamientos: t.carpeta.tratamientos,
        sinTratamientos: t.carpeta.sinTratamientos,
        signos: t.carpeta.signos,
        sinSignos: t.carpeta.sinSignos,
        tendencias: t.carpeta.tendencias,
        peso: t.carpeta.peso,
        analisis: t.carpeta.analisis,
        sinAnalisis: t.carpeta.sinAnalisis,
        preguntas: t.carpeta.preguntas,
        sinPreguntas: t.carpeta.sinPreguntas,
        aviso: t.comun.noEsDiagnostico,
        nombres: { ...t.marcadores, ...textos.vitales },
        posiciones: { ...t.posiciones }
      },
      t.carpeta.guardarHoja
    );
    if (hecho) notificar.exito(t.comun.pdfGuardado);
  }
</script>

<div class="barra-carpeta">
  <p class="ayuda"><Icon nombre="informacion" tamano={16} />{t.comun.noEsDiagnostico}</p>
  <Boton variante="primario" icono="mas" onclick={() => (anotando = true)}>{t.carpeta.anotar}</Boton
  >
</div>

<EstadoCarga
  cargando={recurso.cargando && !recurso.datos}
  fallo={recurso.fallo}
  reintentar={() => void recurso.cargar(ipc.carpeta)}
/>
{#if recurso.datos}
  <div class="carpeta">
    <section class="panel">
      <h2>{t.carpeta.resultados}</h2>
      {#if porMarcador.length === 0}
        <EstadoVacio titulo={t.carpeta.vacia} texto={t.carpeta.vaciaSub} icono="carpetaMedica" />
      {/if}
      {#each porMarcador as [clave, lista] (clave)}
        {@const ultimo = lista[0]}
        {@const m = marcador(clave)}
        {#if ultimo}
          {@const barra = rangoVisual(ultimo.valor, m?.minimo ?? null, m?.maximo ?? null)}
          <button
            type="button"
            class="marcador"
            class:abierto={seleccion === clave}
            aria-expanded={seleccion === clave}
            onclick={() => (seleccion = seleccion === clave ? null : clave)}
          >
            <span class="textos"
              ><strong>{nombre(clave)}</strong><small>{t.carpeta.orientativo(rango(m))}</small
              ></span
            >
            <span class="valor tabular">{numero(ultimo.valor, 1)} {m?.unidad ?? ''}</span>
            <span class="posicion" data-tono={tonoPosicion(ultimo.posicion)}
              >{t.posiciones[ultimo.posicion as keyof typeof t.posiciones]}</span
            >
            {#if barra}
              <span class="barra-rango" aria-hidden="true">
                <span
                  class="franja"
                  style:left={`${barra.desde}%`}
                  style:width={`${Math.max(1, barra.hasta - barra.desde)}%`}
                ></span>
                <span
                  class="punto"
                  data-tono={tonoPosicion(ultimo.posicion)}
                  style:left={`${barra.valor}%`}
                ></span>
              </span>
            {/if}
          </button>
          {#if seleccion === clave}
            <div class="historico">
              {#each lista as r (r.id)}
                <div class="fila">
                  <div class="datos-historico">
                    <span class="tabular">{diaLegible(r.dia)}</span>
                    <span class="tabular">{numero(r.valor, 1)} {m?.unidad ?? ''}</span>
                    <span class="detalle"
                      >{r.referenciaVault
                        ? t.carpeta.enVault(r.referenciaVault)
                        : (r.nota ?? '')}</span
                    >
                  </div>
                  <BotonEliminar tamano="fila" eliminar={() => ipc.analiticaBorrar(r.id)} />
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      {/each}
    </section>
    <div class="lateral">
      <aside class="panel" aria-label={t.carpeta.preguntas}>
        <h2>{t.carpeta.preguntas}</h2>
        <p class="ayuda">{t.carpeta.preguntasSub}</p>
        <div class="acciones">
          <Boton icono="mas" onclick={() => (anotandoPregunta = true)}
            >{textos.comun.registrar}</Boton
          >
          <Boton
            variante="primario"
            icono="pdf"
            disabled={acciones.ocupado}
            onclick={() => void acciones.hacer(hoja, false)}>{t.carpeta.hoja}</Boton
          >
        </div>
        {#each recurso.datos.preguntas as p (p.id)}
          <div class="fila">
            <label class="check"
              ><input
                type="checkbox"
                checked={p.resuelta}
                disabled={acciones.ocupado}
                onchange={(e) => {
                  const resuelta = e.currentTarget.checked;
                  e.currentTarget.checked = p.resuelta;
                  void acciones.hacer(() => ipc.preguntaEstado(p.id, resuelta));
                }}
              /><span class:resuelta={p.resuelta}>{p.texto}</span></label
            >
            <BotonEliminar tamano="fila" eliminar={() => ipc.preguntaEstado(p.id, null)} />
          </div>
        {:else}
          <p class="ayuda">{t.carpeta.sinPreguntas}</p>
        {/each}
      </aside>
      <!-- Bienestar acompaña a las preguntas en la columna lateral: no queda
           huérfano al final, a lo ancho, bajo el historial. -->
      <section class="panel bienestar" aria-labelledby="titulo-bienestar">
        <h2 id="titulo-bienestar">{textos.ui.bienestar}</h2>
        <p class="ayuda">{textos.ui.bienestarAyuda}</p>
        <form
          onsubmit={(e) => {
            e.preventDefault();
            if (contestadas.length < respuestas.length) return;
            void acciones.hacer(async () => {
              await bienestarGuardar([...contestadas]);
              respuestas = [...SIN_RESPONDER];
            });
          }}
        >
          <div class="preguntas-bienestar">
            {#each respuestas as respuesta, i (i)}
              {@const pregunta =
                textos.ui[
                  `bienestar${i + 1}` as
                    'bienestar1' | 'bienestar2' | 'bienestar3' | 'bienestar4' | 'bienestar5'
                ]}
              <div class="pregunta-bienestar">
                <span>{pregunta}</span>
                <Segmentado
                  etiqueta={pregunta}
                  valor={respuesta}
                  opciones={[0, 1, 2, 3, 4, 5].map((v) => ({ valor: v, etiqueta: String(v) }))}
                  onchange={(v) => (respuestas[i] = v)}
                />
              </div>
            {/each}
          </div>
          <Boton
            type="submit"
            variante="primario"
            disabled={acciones.ocupado || contestadas.length < respuestas.length}
            >{textos.comun.guardar}</Boton
          >
        </form>
      </section>
    </div>
  </div>
{/if}

{#if anotandoPregunta}
  <Cajon
    titulo={t.carpeta.preguntas}
    icono="carpetaMedica"
    oncerrar={() => (anotandoPregunta = false)}
  >
    <form
      class="pregunta"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          await ipc.preguntaAnotar(pregunta);
          pregunta = '';
          anotandoPregunta = false;
        }, false);
      }}
    >
      <textarea
        rows="3"
        bind:value={pregunta}
        maxlength="300"
        required
        placeholder={t.carpeta.preguntaEjemplo}
        aria-label={t.carpeta.preguntas}></textarea>
      <Boton variante="primario" type="submit" disabled={acciones.ocupado || !pregunta.trim()}
        >{textos.comun.registrar}</Boton
      >
    </form>
  </Cajon>
{/if}

{#if anotando && recurso.datos}
  <Cajon titulo={t.carpeta.anotar} icono="carpetaMedica" oncerrar={() => (anotando = false)}>
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const valor = Number(valorTexto.trim().replace(',', '.'));
        if (!valorTexto.trim() || !Number.isFinite(valor) || valor < 0) {
          notificar.error(mensajeError('INVALID_INPUT'));
          return;
        }
        void acciones.hacer(async () => {
          await ipc.analiticaAnotar({ ...$state.snapshot(nuevo), valor });
          // De un mismo informe se anotan varios resultados seguidos: se conservan la fecha
          // y la referencia, pero la nota era de este.
          valorTexto = '';
          nuevo.nota = null;
          anotando = false;
        });
      }}
    >
      <MenuSelector
        rotulo={t.carpeta.marcador}
        bind:valor={nuevo.marcador}
        opciones={recurso.datos.marcadores.map((m) => ({
          valor: m.clave,
          etiqueta: nombre(m.clave)
        }))}
      />
      <div class="campos">
        <label
          >{t.carpeta.valor(marcador(nuevo.marcador)?.unidad ?? '')}<input
            bind:value={valorTexto}
            inputmode="decimal"
            required
            class="tabular"
          /></label
        >
        <label
          >{textos.ui.fecha}<input
            type="date"
            bind:value={nuevo.dia}
            max={diaLocal()}
            required
          /></label
        >
      </div>
      <p class="ayuda">{t.carpeta.orientativo(rango(marcador(nuevo.marcador)))}</p>
      <label
        >{t.carpeta.vault}<input
          value={nuevo.referenciaVault ?? ''}
          oninput={(e) => (nuevo.referenciaVault = e.currentTarget.value || null)}
          maxlength="120"
          placeholder={t.carpeta.vaultEjemplo}
        /></label
      >
      <p class="ayuda">{t.carpeta.vaultSub}</p>
      <label
        >{textos.ui.nota}<input
          value={nuevo.nota ?? ''}
          oninput={(e) => (nuevo.nota = e.currentTarget.value || null)}
          maxlength="300"
        /></label
      >
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.guardar}</Boton
      >
    </form>
  </Cajon>
{/if}

<style>
  .barra-carpeta {
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .barra-carpeta > :global(button) {
    flex-shrink: 0;
    white-space: nowrap;
  }
  .barra-carpeta p {
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin: 0;
  }
  .carpeta {
    align-items: stretch;
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(18rem, 1fr);
    gap: var(--sc-espacio-4);
  }
  .bienestar {
    margin-bottom: 0;
  }
  .preguntas-bienestar {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--sc-espacio-3) var(--sc-espacio-5);
    margin-bottom: var(--sc-espacio-3);
  }
  .lateral {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .lateral :global(.panel) {
    margin-bottom: 0;
  }
  .barra-rango {
    position: relative;
    grid-column: 1 / -1;
    height: 0.5rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-surface) 8%, transparent);
  }
  .franja {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--sc-ok) 35%, transparent);
  }
  .punto {
    position: absolute;
    top: 50%;
    width: 0.875rem;
    height: 0.875rem;
    translate: -50% -50%;
    border: 2px solid var(--m3c-surface-container-high);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-on-surface-variant);
  }
  .punto[data-tono='ok'] {
    background: var(--sc-ok);
  }
  .punto[data-tono='alerta'] {
    background: var(--sc-alerta);
  }
  .datos-historico {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .pregunta-bienestar {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-3);
    font-size: var(--sc-texto-sm);
  }
  .carpeta > :global(.panel) {
    margin-bottom: 0;
  }
  .marcador {
    border: 1px solid var(--m3c-outline-variant);
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--sc-espacio-2) var(--sc-espacio-3);
    width: 100%;
    margin-bottom: var(--sc-espacio-2);
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: transparent;
    text-align: left;
    font-weight: 400;
  }
  .marcador.abierto {
    border-color: var(--m3c-primary);
    background: var(--m3c-surface-container-high);
  }
  .textos {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .textos small,
  .detalle {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .valor {
    font-weight: 700;
  }
  .posicion {
    padding: 0.15rem var(--sc-espacio-2);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-highest);
    font-size: var(--sc-texto-xs);
    font-weight: 700;
  }
  .posicion[data-tono='ok'] {
    background: color-mix(in srgb, var(--sc-ok) 20%, transparent);
  }
  .posicion[data-tono='alerta'] {
    background: color-mix(in srgb, var(--sc-alerta) 18%, transparent);
  }
  .historico {
    padding: 0 var(--sc-espacio-3) var(--sc-espacio-3);
  }
  .historico .fila {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    overflow-wrap: anywhere;
  }
  .pregunta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-3);
  }
  .pregunta textarea {
    flex: 1 1 100%;
    min-width: 0;
  }
  .pregunta :global(button) {
    margin-left: auto;
  }
  .resuelta {
    text-decoration: line-through;
    color: var(--m3c-on-surface-variant);
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .carpeta {
    grid-template-columns: 1fr;
  }
  .pregunta-bienestar :global(.segmentado) {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    --sc-segmento-espacio: 0;
  }
</style>
