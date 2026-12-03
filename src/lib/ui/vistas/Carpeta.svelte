<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { diaLocal, numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';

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
  let pregunta = $state('');
  let seleccion = $state<string | null>(null);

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

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.carpeta}</h1>
  </div>
  <div class="acciones">
    <button type="button" onclick={() => (anotando = true)}
      ><Icon nombre="mas" tamano={18} />{t.carpeta.anotar}</button
    >
    <button
      type="button"
      class="primario"
      disabled={acciones.ocupado}
      onclick={() => void acciones.hacer(hoja, false)}
      ><Icon nombre="pdf" tamano={18} />{t.carpeta.hoja}</button
    >
  </div>
</div>
<p class="ayuda">{t.comun.noEsDiagnostico}</p>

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
          <button
            type="button"
            class="marcador"
            class:abierto={seleccion === clave}
            onclick={() => (seleccion = seleccion === clave ? null : clave)}
          >
            <span class="textos"
              ><strong>{nombre(clave)}</strong><small>{t.carpeta.orientativo(rango(m))}</small
              ></span
            >
            <span class="valor tabular">{numero(ultimo.valor, 1)} {m?.unidad ?? ''}</span>
            <span class="posicion" data-posicion={ultimo.posicion}
              >{t.posiciones[ultimo.posicion as keyof typeof t.posiciones]}</span
            >
          </button>
          {#if seleccion === clave}
            <div class="historico">
              {#each lista as r (r.id)}
                <div class="fila">
                  <span class="tabular">{r.dia}</span>
                  <span class="tabular">{numero(r.valor, 1)} {m?.unidad ?? ''}</span>
                  <span class="detalle"
                    >{r.referenciaVault
                      ? t.carpeta.enVault(r.referenciaVault)
                      : (r.nota ?? '')}</span
                  >
                  <BotonEliminar eliminar={() => ipc.analiticaBorrar(r.id)} />
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      {/each}
    </section>
    <aside class="panel" aria-label={t.carpeta.preguntas}>
      <h2>{t.carpeta.preguntas}</h2>
      <p class="ayuda">{t.carpeta.preguntasSub}</p>
      <form
        class="pregunta"
        onsubmit={(e) => {
          e.preventDefault();
          void acciones.hacer(async () => {
            await ipc.preguntaAnotar(pregunta);
            pregunta = '';
          }, false);
        }}
      >
        <input
          bind:value={pregunta}
          maxlength="300"
          required
          placeholder={t.carpeta.preguntaEjemplo}
          aria-label={t.carpeta.preguntas}
        />
        <button type="submit" disabled={acciones.ocupado || !pregunta.trim()}
          >{textos.comun.registrar}</button
        >
      </form>
      {#each recurso.datos.preguntas as p (p.id)}
        <div class="fila">
          <label class="check"
            ><input
              type="checkbox"
              checked={p.resuelta}
              onchange={(e) =>
                void acciones.hacer(() => ipc.preguntaEstado(p.id, e.currentTarget.checked), false)}
            /><span class:resuelta={p.resuelta}>{p.texto}</span></label
          >
          <BotonEliminar eliminar={() => ipc.preguntaEstado(p.id, null)} />
        </div>
      {/each}
    </aside>
  </div>
{/if}

{#if anotando && recurso.datos}
  <Cajon titulo={t.carpeta.anotar} icono="carpetaMedica" oncerrar={() => (anotando = false)}>
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const valor = Number(valorTexto.replace(',', '.'));
        if (!(valor >= 0)) return;
        void acciones.hacer(async () => {
          await ipc.analiticaAnotar({ ...$state.snapshot(nuevo), valor });
          valorTexto = '';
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
      <button class="primario" disabled={acciones.ocupado}>{textos.comun.guardar}</button>
    </form>
  </Cajon>
{/if}

<style>
  .carpeta {
    display: grid;
    grid-template-columns: minmax(0, 1.8fr) minmax(16rem, 1fr);
    gap: var(--sc-espacio-5);
    /* Las dos columnas miden lo mismo: sin huecos bajo la tarjeta más corta. */
    align-items: stretch;
  }
  .carpeta > :global(.panel) {
    margin-bottom: 0;
  }
  .marcador {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    width: 100%;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: transparent;
    text-align: left;
    font-weight: 400;
  }
  .marcador.abierto {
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
  .posicion[data-posicion='dentro'] {
    background: color-mix(in srgb, var(--sc-exito, var(--m3c-primary)) 18%, transparent);
  }
  .posicion[data-posicion='encima'],
  .posicion[data-posicion='debajo'] {
    background: color-mix(in srgb, var(--sc-advertencia, var(--m3c-error)) 22%, transparent);
  }
  .historico {
    padding: 0 var(--sc-espacio-3) var(--sc-espacio-3);
  }
  .historico .fila {
    display: grid;
    grid-template-columns: 7rem 7rem 1fr auto;
  }
  .pregunta {
    display: flex;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-3);
  }
  .pregunta input {
    flex: 1;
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
</style>
