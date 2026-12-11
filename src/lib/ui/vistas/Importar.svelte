<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { elegirParaVista, enOrdenDeImportacion } from '#lib/core/importacion.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Boton from '#lib/ui/Boton.svelte';

  const acciones = new Acciones();
  let vista = $state<ipc.VistaPrevia | null>(null);
  let cerrada = false;
  onDestroy(() => {
    cerrada = true;
    if (vista) void enOrdenDeImportacion(ipc.importarDescartar).catch(() => {});
  });

  async function elegir() {
    const previa = await elegirParaVista(t.importar.elegir, () => cerrada);
    if (!cerrada) vista = previa;
  }
</script>

<div class="cabecera-vista cabecera-importar">
  <div>
    <h2>{textos.nav.importar}</h2>
    <p class="subtitulo">{t.importar.sub}</p>
  </div>
  {#if !vista}
    <Boton
      variante="primario"
      icono="importar"
      ocupado={acciones.ocupado}
      onclick={() => void acciones.hacer(elegir, false)}>{t.importar.elegir}</Boton
    >
  {/if}
</div>

{#if !vista}
  <div class="ancho-formatos">
    <div class="formatos">
      {#each [t.importar.xml, t.importar.csv, t.importar.json] as f (f.titulo)}
        <div class="formato">
          <strong>{f.titulo}</strong>
          <p class="ayuda">{f.texto}</p>
        </div>
      {/each}
    </div>
  </div>
{:else}
  <section class="panel">
    <h2>{t.importar.previa}</h2>
    <p class="ayuda">{t.importar.formatoLeido(t.importar.formatos[vista.formato])}</p>
    {#each vista.tipos as tipo (tipo.tipo)}
      <div class="fila">
        <div>
          <strong>{t.importar.tipos[tipo.tipo]}</strong>
          <p class="detalle tabular">{t.importar.rango(tipo.desde, tipo.hasta)}</p>
        </div>
        <span class="tabular">{t.importar.nuevas(numero(tipo.nuevas), numero(tipo.muestras))}</span>
      </div>
    {:else}
      <p class="ayuda">{t.importar.nada}</p>
    {/each}
    {#if vista.ignoradas > 0}<p class="ayuda">{t.importar.ignoradas(vista.ignoradas)}</p>{/if}
    {#if vista.recortado}<p class="ayuda">{t.importar.recortado}</p>{/if}
    <div class="acciones">
      <Boton
        type="button"
        variante="primario"
        disabled={acciones.ocupado || vista.nuevas === 0}
        onclick={() =>
          void acciones.hacer(async () => {
            let n: number;
            try {
              n = await enOrdenDeImportacion(ipc.importarConfirmar);
            } catch (causa) {
              // El runtime consume el lote al comenzar la confirmación.
              vista = null;
              throw causa;
            }
            vista = null;
            notificar.exito(t.importar.guardadas(n));
          }, false)}>{t.importar.confirmar(vista.nuevas)}</Boton
      >
      <Boton
        type="button"
        disabled={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            await enOrdenDeImportacion(ipc.importarDescartar);
            vista = null;
          }, false)}>{textos.comun.cancelar}</Boton
      >
    </div>
  </section>
{/if}
<p class="ayuda">{t.importar.privacidad}</p>

<style>
  .formatos {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-5);
  }
  .formato {
    box-shadow: var(--nb-sombra-tarjeta);
    border: var(--nb-borde-tarjeta);
    padding: var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
  }
  .ancho-formatos {
    container: formatos / inline-size;
  }
  .cabecera-importar {
    flex-wrap: wrap;
  }
  @container formatos (min-width: 42rem) {
    .formatos {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
</style>
