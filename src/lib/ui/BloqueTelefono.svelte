<script lang="ts">
  import { onDestroy } from 'svelte';
  import { textos, idioma } from '#lib/i18n/index.ts';
  import { textosExtra } from '#lib/i18n/sincronizacion.ts';
  const extra = $derived(textosExtra());
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import EstadoCarga from './EstadoCarga.svelte';
  import DialogoConfirmar from './DialogoConfirmar.svelte';
  import Icon from './Icon.svelte';
  import { permisos } from '#lib/core/permisos.svelte.ts';
  import AvisoCortafuegos from './permisos/AvisoCortafuegos.svelte';

  const acciones = new Acciones();
  const estado = new Recurso<ipc.EstadoEnlace>();
  const conflictos = new Recurso<ipc.Conflicto[]>();
  let invitacion = $state<ipc.InvitacionEnlace | null>(null);
  let caduca = $state(0);
  let revocando = $state<ipc.ParEnlazado | null>(null);
  let reloj: ReturnType<typeof setInterval> | undefined;
  let dialogoQr: HTMLDialogElement | undefined = $state();

  function cerrarInvitacion() {
    invitacion = null;
    if (reloj) clearInterval(reloj);
    if (dialogoQr?.open) dialogoQr.close();
  }

  const cargar = () => {
    void estado.cargar(ipc.enlaceEstado);
    void conflictos.cargar(ipc.sincronizacionConflictos);
  };
  $effect(() => {
    void cambios.version;
    cargar();
  });
  onDestroy(() => {
    estado.cancelar();
    conflictos.cancelar();
    if (reloj) clearInterval(reloj);
  });

  const cuando = (iso: string | null) =>
    iso
      ? extra.enlace.ultima.replace(
          '{cuando}',
          new Intl.DateTimeFormat(idioma(), { dateStyle: 'medium', timeStyle: 'short' }).format(
            new Date(iso)
          )
        )
      : extra.enlace.nunca;

  const ruta = (qr: boolean[][]) =>
    qr.flatMap((fila, y) => fila.map((oscuro, x) => (oscuro ? `M${x} ${y}h1v1h-1z` : ''))).join('');

  async function invitar() {
    await acciones.hacer(async () => {
      invitacion = await ipc.enlaceInvitar();
      caduca = invitacion.caducaEnSegundos;
      if (dialogoQr && !dialogoQr.open) dialogoQr.showModal();
      if (reloj) clearInterval(reloj);
      reloj = setInterval(() => {
        caduca = Math.max(0, caduca - 1);
        if (caduca === 0) {
          cerrarInvitacion();
          cargar();
        }
      }, 1000);
    }, false);
  }

  const etiquetaEntidad = (e: string) => (extra.entidades as Record<string, string>)[e] ?? e;
</script>

<!--
  La misma tarjeta que «Tus teléfonos» en Dispositivos de NB Sound: título con
  icono, interruptor con su explicación, aviso del cortafuegos, la lista de
  teléfonos con «Desvincular» y el botón que abre el código de vinculación.
-->
<div class="grupos">
  <section class="grupo" aria-labelledby="titulo-telefonos">
    <h3 id="titulo-telefonos" class="titulo-grupo">
      <Icon nombre="telefono" tamano={20} />{extra.enlace.telefonos}
    </h3>
    <EstadoCarga
      cargando={estado.cargando && !estado.datos}
      fallo={estado.fallo}
      reintentar={cargar}
    />
    {#if estado.datos}
      {@const e = estado.datos}
      <label class="ajuste">
        <span class="rotulo">
          {extra.enlace.titulo}
          <small>
            {extra.enlace.explicacion}
            <span role="status"
              >{e.activo
                ? extra.enlace.activo.replace('{direccion}', e.direccion ?? '')
                : extra.enlace.inactivo}{#if e.registros > 0}
                · {extra.enlace.registros.replace('{n}', String(e.registros))}{/if}</span
            >
          </small>
        </span>
        <input
          type="checkbox"
          role="switch"
          checked={e.activo}
          disabled={acciones.ocupado}
          onchange={(ev) => {
            const activar = ev.currentTarget.checked;
            void acciones.hacer(async () => {
              if (!activar) cerrarInvitacion();
              await ipc.enlaceActivar(activar);
              cargar();
              if (activar) await permisos.alEncender();
            }, false);
          }}
        />
      </label>
      {#if e.activo}<AvisoCortafuegos />{/if}

      {#if e.pares.length === 0}
        <p>{extra.enlace.sinTelefonos}</p>
      {:else}
        <ul class="telefonos">
          {#each e.pares as par (par.nodo)}
            <li>
              <Icon nombre="telefono" tamano={22} />
              <span class="datos">
                <strong>{extra.enlace.telefono.replace('{alias}', par.alias)}</strong>
                <small>{cuando(par.ultima)}</small>
              </span>
              <button
                type="button"
                class="boton"
                disabled={acciones.ocupado}
                onclick={() => (revocando = par)}>{extra.enlace.revocar}</button
              >
            </li>
          {/each}
        </ul>
      {/if}
      <button
        type="button"
        class="boton principal"
        disabled={acciones.ocupado || !e.activo}
        onclick={invitar}
      >
        <Icon nombre="mas" tamano={18} />
        {extra.enlace.vincular}
      </button>
    {/if}
  </section>
</div>

{#if conflictos.datos && conflictos.datos.length > 0}
  <section class="panel" aria-labelledby="titulo-conflictos">
    <h2 id="titulo-conflictos">{extra.enlace.revisar}</h2>
    <p class="ayuda">{extra.enlace.revisarAyuda}</p>
    {#each conflictos.datos as c (c.nodo + c.operacion)}
      <article class="conflicto">
        <h3>{etiquetaEntidad(c.entidad)}</h3>
        {#if c.borradoAqui}<p class="ayuda">{extra.enlace.borradoAqui}</p>{/if}
        {#if c.borradoEnTelefono}<p class="ayuda">{extra.enlace.borradoTelefono}</p>{/if}
        {#if c.campos.length > 0}
          <table>
            <thead
              ><tr
                ><th scope="col">{extra.enlace.campo}</th><th scope="col"
                  >{extra.enlace.esteEquipo}</th
                ><th scope="col">{extra.enlace.enTelefono}</th></tr
              ></thead
            >
            <tbody>
              {#each c.campos as campo (campo.campo)}
                <tr
                  ><th scope="row">{campo.campo}</th><td>{campo.esteEquipo ?? '—'}</td><td
                    >{campo.telefono ?? '—'}</td
                  ></tr
                >
              {/each}
            </tbody>
          </table>
        {/if}
        <div class="acciones">
          <button
            type="button"
            class="contorno"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(() => ipc.sincronizacionResolver(c.nodo, c.operacion, false))}
            >{extra.enlace.usarEste}</button
          ><button
            type="button"
            class="primario"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(() => ipc.sincronizacionResolver(c.nodo, c.operacion, true))}
            >{extra.enlace.usarTelefono}</button
          >
        </div>
      </article>
    {/each}
  </section>
{/if}

<dialog
  bind:this={dialogoQr}
  class="dialogo-qr"
  aria-labelledby="titulo-qr"
  onclose={cerrarInvitacion}
>
  {#if invitacion}
    <header class="cabecera-dialogo">
      <h2 id="titulo-qr">{extra.enlace.vincular}</h2>
      <button
        type="button"
        class="cerrar"
        aria-label={textos.comun.cerrar}
        onclick={() => dialogoQr?.close()}><Icon nombre="cerrar" tamano={18} /></button
      >
    </header>
    <svg
      class="qr"
      role="img"
      aria-label={extra.enlace.qrRotulo}
      viewBox={`-4 -4 ${invitacion.qr.length + 8} ${invitacion.qr.length + 8}`}
      shape-rendering="crispEdges"
      ><rect
        x="-4"
        y="-4"
        width={invitacion.qr.length + 8}
        height={invitacion.qr.length + 8}
        fill="var(--sc-qr-fondo)"
      /><path d={ruta(invitacion.qr)} fill="var(--sc-qr-tinta)" /></svg
    >
    <p>{extra.enlace.qrAyuda}</p>
    <p class="ayuda">{extra.enlace.sinCamara}</p>
    <div class="codigo">
      <code aria-label={extra.enlace.codigoTexto}>{invitacion.texto}</code>
      <button
        type="button"
        class="contorno"
        onclick={() => void navigator.clipboard?.writeText(invitacion?.texto ?? '')}
        >{extra.enlace.copiarCodigo}</button
      >
    </div>
    <p class="ayuda caduca" aria-live="polite">
      {Math.floor(caduca / 60)}:{String(caduca % 60).padStart(2, '0')}
    </p>
  {/if}
</dialog>

<DialogoConfirmar
  abierto={revocando !== null}
  titulo={extra.enlace.revocar}
  mensaje={extra.enlace.revocarConfirmar}
  textoConfirmar={extra.enlace.revocar}
  destructivo
  ocupado={acciones.ocupado}
  onconfirmar={() => {
    const par = revocando;
    revocando = null;
    if (par)
      void acciones.hacer(async () => {
        await ipc.enlaceRevocar(par.nodo);
        cargar();
      });
  }}
  oncerrar={() => (revocando = null)}
/>

<style>
  .grupos {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }
  .grupo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-high);
  }
  .titulo-grupo {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    margin: 0;
    color: var(--m3c-on-surface);
    font-size: var(--ns-texto-md);
    font-weight: 700;
  }
  .titulo-grupo :global(svg) {
    color: var(--m3c-primary);
  }
  .ajuste {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }
  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }
  .rotulo small,
  .grupo > p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 400;
  }
  .rotulo small span {
    display: block;
  }
  .ajuste input[type='checkbox'] {
    flex-shrink: 0;
  }
  .telefonos {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .telefonos li {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }
  .datos {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }
  .datos strong {
    overflow: hidden;
    font-size: var(--ns-texto-sm);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .datos small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }
  .boton {
    display: inline-flex;
    align-self: flex-start;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.5rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .boton.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .boton:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .conflicto {
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--nb-radio-md, var(--sc-radio-md));
    background: var(--m3c-surface-container);
    margin-top: var(--sc-espacio-3);
  }
  .conflicto h3 {
    margin-top: 0;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    margin: var(--sc-espacio-2) 0 var(--sc-espacio-3);
    font-size: var(--sc-texto-sm);
  }
  th,
  td {
    padding: var(--sc-espacio-1) var(--sc-espacio-2);
    text-align: left;
    border-bottom: 1px solid var(--m3c-outline-variant);
  }
  .dialogo-qr {
    width: min(26rem, calc(100vw - 2rem));
    padding: var(--sc-espacio-5);
    border: var(--nb-borde-flotante);
    border-radius: var(--nb-radio-dialogo);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    text-align: center;
  }
  .dialogo-qr::backdrop {
    background: color-mix(in srgb, var(--m3c-scrim) 50%, transparent);
  }
  .cabecera-dialogo {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--sc-espacio-3);
  }
  .cabecera-dialogo h2 {
    margin: 0;
  }
  .cerrar {
    width: 2.5rem;
    padding: 0;
    border: none;
    border-radius: var(--nb-radio-pleno);
  }
  .qr {
    display: block;
    width: 14rem;
    height: 14rem;
    margin: 0 auto var(--sc-espacio-3);
    border-radius: var(--nb-radio-md, var(--sc-radio-md));
  }
  .codigo {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--nb-radio-md, var(--sc-radio-md));
    background: var(--m3c-surface-container);
    text-align: left;
  }
  .codigo code {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    font-size: var(--sc-texto-xs);
    user-select: all;
  }
  .caduca {
    margin-bottom: 0;
    font-variant-numeric: tabular-nums;
  }
</style>
