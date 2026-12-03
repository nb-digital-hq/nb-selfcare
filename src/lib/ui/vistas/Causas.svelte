<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { hora, minutos, numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import CurvaCafeina from '#lib/ui/escritorio/CurvaCafeina.svelte';
  import TarjetaDato from '#lib/ui/TarjetaDato.svelte';

  const acciones = new Acciones();
  const recurso = new Recurso<ipc.Causas>();
  let ultima = $state('16:00');
  let tazas = $state(2);
  let mgTaza = $state(95);
  let cambioKcal = $state(-300);
  let semanas = $state(8);
  let simulacion = $state<ipc.Simulacion | null>(null);

  $effect(() => {
    void cambios.version;
    void recurso.cargar(ipc.causas);
  });
  $effect(() => {
    const e: ipc.Escenario = {
      ultimaTaza: minutos(ultima),
      mgPorTaza: mgTaza,
      tazas,
      cambioKcal,
      semanas
    };
    void ipc
      .causasSimular(e)
      .then((s) => (simulacion = s))
      .catch(() => (simulacion = null));
  });
  onDestroy(() => recurso.cancelar());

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

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.causas}</h1>
  </div>
  <button
    type="button"
    class="primario"
    disabled={acciones.ocupado}
    onclick={() => void acciones.hacer(exportar, false)}
    ><Icon nombre="pdf" tamano={18} />{t.causas.exportar}</button
  >
</div>
<p class="aviso-medico"><Icon nombre="informacion" tamano={16} />{t.comun.noEsDiagnostico}</p>

<EstadoCarga
  cargando={recurso.cargando && !recurso.datos}
  fallo={recurso.fallo}
  reintentar={() => void recurso.cargar(ipc.causas)}
/>
{#if recurso.datos}
  {@const d = recurso.datos}
  <div class="hero hero-causas">
    <section class="principal">
      <div class="rotulo-dato"><Icon nombre="bombilla" tamano={18} />{t.causas.titulo}</div>
      {#if d.hallazgos.length === 0}
        <EstadoVacio
          titulo={t.causas.sinHallazgos}
          texto={t.causas.sinHallazgosSub(d.diasConDatos)}
          icono="bombilla"
        />
      {:else}
        <ul class="hallazgos">
          {#each d.hallazgos as h (h.clave)}
            <li class:favorable={h.favorable}>
              <p>{frase(h)}</p>
              <small class="tabular">{t.causas.basadoEn(h.diasCon, h.diasSin)}</small>
            </li>
          {/each}
        </ul>
      {/if}
      <a class="enlace-discreto" href="/importar"
        >{t.causas.masDatos}<Icon nombre="derecha" tamano={16} /></a
      >
    </section>
    <section class="secundaria">
      <div class="rotulo-dato"><Icon nombre="reloj" tamano={18} />{t.causas.cafe}</div>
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
  </div>

  <section class="panel">
    <h2>{t.causas.simulador}</h2>
    <p class="ayuda">{t.causas.simuladorSub}</p>
    <div class="simulador">
      <div class="campos">
        <label>{t.causas.ultimaTaza}<input type="time" bind:value={ultima} /></label>
        <MenuSelector
          rotulo={t.causas.tazas}
          bind:valor={tazas}
          opciones={[0, 1, 2, 3, 4].map((v) => ({ valor: v, etiqueta: String(v) }))}
        />
        <MenuSelector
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
          rotulo={t.causas.cambioComida}
          bind:valor={cambioKcal}
          opciones={[-500, -300, -150, 0, 150, 300].map((v) => ({
            valor: v,
            etiqueta: t.causas.kcalDia(v)
          }))}
        />
        <MenuSelector
          rotulo={t.causas.durante}
          bind:valor={semanas}
          opciones={[2, 4, 8, 12, 26].map((v) => ({ valor: v, etiqueta: t.causas.semanas(v) }))}
        />
      </div>
      {#if simulacion}
        <div class="resultados">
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
    </div>
  </section>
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
  .hero-causas {
    display: grid;
    grid-template-columns: minmax(0, 1.8fr) minmax(0, 1.2fr);
    gap: var(--sc-espacio-4);
    margin-bottom: var(--sc-espacio-5);
  }
  .hero-causas > section {
    padding: var(--sc-espacio-5);
    border-radius: var(--nb-radio-hero);
    background: var(--m3c-surface-container-high);
    min-width: 0;
  }
  .hero-causas .principal {
    background: linear-gradient(
      120deg,
      color-mix(in srgb, var(--m3c-primary) 12%, var(--m3c-surface-container-high)),
      var(--m3c-surface-container-high) 70%
    );
  }
  .hallazgos {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
    margin: var(--sc-espacio-4) 0;
    padding: 0;
    list-style: none;
  }
  .hallazgos li {
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container-high);
  }
  .hallazgos p {
    margin: 0 0 var(--sc-espacio-1);
    font-size: var(--sc-texto-md);
    line-height: 1.5;
  }
  .hallazgos small {
    color: var(--m3c-on-surface-variant);
  }
  .simulador .campos {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
  }
  .resultados {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    gap: var(--sc-espacio-3);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .hero-causas {
    grid-template-columns: 1fr;
  }
</style>
