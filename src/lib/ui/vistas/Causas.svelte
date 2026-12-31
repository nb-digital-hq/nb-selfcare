<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { hora, minutos, numero } from '#lib/core/dia.ts';
  import Relaciones from '#lib/ui/evolucion/Relaciones.svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import CurvaCafeina from '#lib/ui/escritorio/CurvaCafeina.svelte';
  import TarjetaDato from '#lib/ui/TarjetaDato.svelte';
  import BarraMacro from '#lib/ui/BarraMacro.svelte';

  /**
   * Días con datos a partir de los que suelen aparecer patrones: cada comparación
   * pide al menos cinco días con y cinco sin (`MINIMO_POR_GRUPO` en causas.rs), y
   * dos semanas dan margen para que ambos grupos se llenen.
   */
  const DIAS_PARA_PATRONES = 14;

  const acciones = new Acciones();
  const recurso = new Recurso<ipc.Causas>();
  let ultima = $state('16:00');
  let tazas = $state(2);
  let mgTaza = $state(95);
  let cambioKcal = $state(-300);
  let semanas = $state(8);
  const escenario = new Recurso<ipc.Simulacion>();
  const simulacion = $derived(escenario.datos);
  let reintento = $state(0);

  $effect(() => {
    void cambios.version;
    void recurso.cargar(ipc.causas);
  });
  $effect(() => {
    void reintento;
    const e: ipc.Escenario = {
      ultimaTaza: minutos(ultima),
      mgPorTaza: mgTaza,
      tazas,
      cambioKcal,
      semanas
    };
    const espera = setTimeout(
      () => void escenario.cargar(() => ipc.causasSimular(e), JSON.stringify(e)),
      120
    );
    return () => {
      clearTimeout(espera);
      escenario.cancelar();
    };
  });
  onDestroy(() => {
    recurso.cancelar();
    escenario.cancelar();
  });

  const frase = (h: ipc.Hallazgo) => t.hallazgos[h.clave as keyof typeof t.hallazgos](h);

  async function exportar() {
    const datos = recurso.datos;
    const frases = Object.fromEntries((datos?.hallazgos ?? []).map((h) => [h.clave, frase(h)]));
    const hecho = await ipc.resumenPdf(
      {
        titulo: t.causas.resumenTitulo,
        subtitulo: t.causas.resumenSub,
        medias: t.causas.medias,
        hallazgos: t.causas.titulo,
        sinHallazgos: t.causas.sinHallazgos,
        aviso: t.comun.noEsDiagnostico,
        etiquetas: { ...t.causas.etiquetas },
        frases
      },
      t.causas.guardarResumen
    );
    if (hecho) notificar.exito(t.comun.pdfGuardado);
  }
</script>

<p class="aviso-medico"><Icon nombre="informacion" tamano={16} />{t.comun.noEsDiagnostico}</p>

<EstadoCarga
  cargando={recurso.cargando && !recurso.datos}
  fallo={recurso.fallo}
  reintentar={() => void recurso.cargar(ipc.causas)}
/>
{#if recurso.datos}
  {@const d = recurso.datos}
  {@const hallazgos = [...d.hallazgos].sort(
    (a, b) => Math.min(b.diasCon, b.diasSin) - Math.min(a.diasCon, a.diasSin)
  )}
  {@const principal = hallazgos[0]}
  <div class="patrones">
    <section class="panel principal" aria-labelledby="titulo-hallazgos">
      <h2 id="titulo-hallazgos">{t.causas.titulo}</h2>
      {#if !principal}
        <div class="progreso">
          <Icon nombre="bombilla" tamano={28} />
          <div>
            <BarraMacro
              titulo={t.espacios.diasConDatos}
              valor={d.diasConDatos}
              meta={DIAS_PARA_PATRONES}
              tono="info"
            />
            <p class="ayuda">{t.causas.sinHallazgosSub(d.diasConDatos)}</p>
          </div>
        </div>
      {:else}
        <p class="destacado">{frase(principal)}</p>
        <p class="ayuda tabular">{t.causas.basadoEn(principal.diasCon, principal.diasSin)}</p>
        <ul class="hallazgos">
          {#each hallazgos.slice(1) as h (h.clave)}
            <li data-tono={h.favorable ? 'ok' : 'aviso'}>
              <p>{frase(h)}</p>
              <small class="tabular">{t.causas.basadoEn(h.diasCon, h.diasSin)}</small>
            </li>
          {/each}
        </ul>
      {/if}
      <div class="acciones">
        <a class="enlace-discreto" href="/perfil?vista=importar"
          >{t.causas.masDatos}<Icon nombre="derecha" tamano={16} /></a
        >
        <Boton
          variante="primario"
          icono="pdf"
          ocupado={acciones.ocupado}
          onclick={() => void acciones.hacer(exportar, false)}>{t.causas.exportar}</Boton
        >
      </div>
    </section>
    <section class="panel" aria-labelledby="titulo-cafe">
      <h2 id="titulo-cafe">{t.causas.cafe}</h2>
      <CurvaCafeina
        puntos={d.curvaCafeina}
        dormir={d.dormir}
        limite={d.limite}
        tolerable={d.tolerableMg}
        etiqueta={t.causas.cafe}
        textoDormir={t.causas.dormir}
        textoLimite={t.causas.limite}
      />
      <p class="ayuda">{t.causas.cafeSub(hora(((d.limite % 1440) + 1440) % 1440))}</p>
    </section>
    <div class="simulador">
      <Relaciones hallazgos={d.hallazgos.map((h) => h.clave)} />
    </div>
    <section class="panel simulador" aria-labelledby="titulo-simulador">
      <h2 id="titulo-simulador">{t.causas.simulador}</h2>
      <p class="ayuda">{t.causas.simuladorSub}</p>
      <div class="campos">
        <label>{t.causas.ultimaTaza}<input type="time" bind:value={ultima} /></label>
        <MenuSelector
          ancho
          rotulo={t.causas.tazas}
          bind:valor={tazas}
          opciones={[0, 1, 2, 3, 4].map((v) => ({ valor: v, etiqueta: String(v) }))}
        />
        <MenuSelector
          ancho
          rotulo={t.causas.tipoTaza}
          bind:valor={mgTaza}
          opciones={[
            { valor: 40, etiqueta: t.causas.te },
            { valor: 65, etiqueta: t.causas.expreso },
            { valor: 95, etiqueta: t.causas.filtrado },
            { valor: 150, etiqueta: t.causas.grande }
          ]}
        />
        <MenuSelector
          ancho
          rotulo={t.causas.cambioComida}
          bind:valor={cambioKcal}
          opciones={[-500, -300, -150, 0, 150, 300].map((v) => ({
            valor: v,
            etiqueta: t.causas.kcalDia(v)
          }))}
        />
        <MenuSelector
          ancho
          rotulo={t.causas.durante}
          bind:valor={semanas}
          opciones={[2, 4, 8, 12, 26].map((v) => ({ valor: v, etiqueta: t.causas.semanas(v) }))}
        />
      </div>
      <EstadoCarga
        cargando={escenario.cargando && !simulacion}
        fallo={escenario.fallo}
        reintentar={() => reintento++}
      />
      {#if simulacion}
        <div class="resultados" aria-live="polite">
          <TarjetaDato
            etiqueta={t.causas.alDormir}
            valor={numero(simulacion.cafeinaAlDormirMg)}
            unidad={textos.unidades.mg}
            subtitulo={simulacion.porEncimaDeLoTolerable
              ? t.causas.puedeCostar
              : t.causas.noDeberiaNotarse}
            tendencia={simulacion.porEncimaDeLoTolerable ? 'negativa' : 'positiva'}
            delta={simulacion.porEncimaDeLoTolerable ? '!' : undefined}
          />
          <TarjetaDato
            etiqueta={t.causas.peso}
            valor={`${simulacion.cambioPesoKg > 0 ? '+' : ''}${numero(simulacion.cambioPesoKg, 1)}`}
            unidad={textos.unidades.kg}
            subtitulo={t.causas.pesoSub(semanas)}
          />
        </div>
      {/if}
    </section>
  </div>
{/if}

<style>
  .aviso-medico {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin: 0 0 var(--sc-espacio-4);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .patrones {
    align-items: stretch;
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: var(--sc-espacio-4);
  }
  .patrones :global(.panel) {
    margin-bottom: 0;
  }
  .simulador {
    grid-column: 1 / -1;
  }
  .principal {
    background: linear-gradient(
      120deg,
      color-mix(in srgb, var(--m3c-primary) 12%, var(--m3c-surface-container-high)),
      var(--m3c-surface-container-high) 70%
    );
  }
  .progreso {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--sc-espacio-3);
    align-items: start;
    color: var(--m3c-on-surface-variant);
  }
  .progreso p {
    margin: var(--sc-espacio-2) 0 0;
  }
  .destacado {
    margin: 0 0 var(--sc-espacio-1);
    font-size: var(--sc-texto-lg);
    font-weight: 650;
    line-height: 1.4;
  }
  .hallazgos {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-4) 0;
    padding: 0;
    list-style: none;
  }
  .hallazgos li {
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-left: 3px solid var(--sc-aviso);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  .hallazgos li[data-tono='ok'] {
    border-left-color: var(--sc-ok);
  }
  .hallazgos p {
    margin: 0 0 var(--sc-espacio-1);
    line-height: 1.5;
  }
  .hallazgos small {
    color: var(--m3c-on-surface-variant);
  }
  /* Cada selector lleva rótulo y valor en la misma pastilla («Tipo de bebida: Café de
     filtro»): con 11 rem ambos salían recortados; ahora cada uno llena su celda. */
  .simulador .campos {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 21rem), 1fr));
    display: grid;
    gap: var(--sc-espacio-3);
    align-items: end;
  }
  .resultados > :global(*) {
    flex: 1 1 min(100%, max(14rem, 25%));
    min-width: 0;
  }
  .resultados {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-3);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .patrones {
    grid-template-columns: 1fr;
  }
  .principal .acciones :global(.enlace-discreto) {
    margin-top: 0;
  }
</style>
