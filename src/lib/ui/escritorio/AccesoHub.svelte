<!--
  @component
  Ajustes → NB Hub: si esta copia la administra NB Hub, el estado del
  enlace local y los permisos recordados para la frecuencia de las copias. Sin
  NB Hub la aplicación funciona igual; aquí solo se explica qué cambia.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';

  let { gestionada }: { gestionada: boolean } = $props();
  let estado = $state<ipc.EstadoEnlaceHub | null>(null);
  let ocupado = $state(false);
  let vivo = false;
  async function cargar() {
    const e = await ipc.hubEstado();
    if (vivo) estado = e;
  }
  onMount(() => {
    vivo = true;
    let soltar: (() => void) | undefined;
    void ipc
      .alCambiarHub(() => void cargar().catch(() => {}))
      .then((s) => (vivo ? (soltar = s) : s()));
    void cargar().catch(() => {});
    return () => {
      vivo = false;
      soltar?.();
    };
  });
  async function aplicar(permitir: boolean) {
    if (ocupado) return;
    ocupado = true;
    try {
      if (permitir) await ipc.hubPermitirSolicitudes();
      else await ipc.hubRevocar();
      await cargar();
    } catch {
      notificar.error(t.hub.fallo);
    } finally {
      ocupado = false;
    }
  }
</script>

<!-- Una sola tarjeta, como Ajustes → NB Hub en NB Sound: qué es la conexión, si
     NB Hub administra esta copia y los permisos recordados con su acción. -->
<section aria-labelledby="titulo-hub">
  <h2 id="titulo-hub">{t.ajustes.hub}</h2>
  <p>{t.hub.descripcion}</p>
  <p>{gestionada ? t.hub.administradaSub : t.hub.independienteSub}</p>
  {#if estado}
    {#if !estado.disponible}<p>{t.hub.noDisponible}</p>{/if}
    {#if estado.recordadas !== null}
      <p role="status">
        {estado.recordadas ? t.hub.recordadas(estado.recordadas) : t.hub.ninguna}
      </p>
    {/if}
    {#if (estado.recordadas ?? 0) > 0}
      <p>{t.hub.efectoRevocar}</p>
      <button type="button" disabled={ocupado} onclick={() => void aplicar(false)}
        >{t.hub.revocar}</button
      >
    {/if}
    {#if (estado.revocadas ?? 0) > 0}
      <p>{t.hub.revocadas}</p>
      <button type="button" disabled={ocupado} onclick={() => void aplicar(true)}
        >{t.hub.permitirSolicitudes}</button
      >
    {/if}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }
  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }
  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    line-height: 1.5;
  }
  button {
    align-self: flex-start;
    padding: var(--ns-espacio-3) var(--ns-espacio-5);
    border: 1px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
