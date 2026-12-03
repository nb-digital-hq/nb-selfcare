<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';

  const acciones = new Acciones();
  let vista = $state<ipc.VistaPrevia | null>(null);
  onDestroy(() => {
    if (vista) void ipc.importarDescartar().catch(() => {});
  });
</script>

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.importar}</h1>
    <p class="subtitulo">{t.importar.sub}</p>
  </div>
  <button
    type="button"
    class="primario"
    disabled={acciones.ocupado}
    onclick={() =>
      void acciones.hacer(async () => {
        vista = await ipc.importarElegir(t.importar.elegir);
      }, false)}><Icon nombre="importar" tamano={18} />{t.importar.elegir}</button
  >
</div>

<div class="formatos">
  {#each [t.importar.xml, t.importar.csv, t.importar.json] as f (f.titulo)}
    <div class="formato tarjeta-dato">
      <strong>{f.titulo}</strong>
      <p class="ayuda">{f.texto}</p>
    </div>
  {/each}
</div>

{#if vista}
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
      <button
        type="button"
        class="primario"
        disabled={acciones.ocupado || vista.nuevas === 0}
        onclick={() =>
          void acciones.hacer(async () => {
            const n = await ipc.importarConfirmar();
            vista = null;
            notificar.exito(t.importar.guardadas(n));
          }, false)}>{t.importar.confirmar(vista.nuevas)}</button
      >
      <button
        type="button"
        disabled={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            await ipc.importarDescartar();
            vista = null;
          }, false)}>{textos.comun.cancelar}</button
      >
    </div>
  </section>
{/if}
<p class="ayuda">{t.importar.privacidad}</p>

<style>
  .formatos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-5);
  }
  .formato {
    padding: var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }
</style>
