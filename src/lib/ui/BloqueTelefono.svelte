<script lang="ts">
  import Boton from './Boton.svelte';
  import { onDestroy, tick, untrack } from 'svelte';
  import { textos, idioma } from '#lib/i18n/index.ts';
  import { textosExtra } from '#lib/i18n/sincronizacion.ts';
  import { esTecnico, rotuloCampo, valorCampo } from '#lib/i18n/camposSincronizacion.ts';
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
  const idRevision = $props.id();
  let revisando = $state(false);
  let botonInvitar = $state<HTMLButtonElement>();
  let desmontado = false;
  let invitacion = $state<ipc.InvitacionEnlace | null>(null);
  let caduca = $state(0);
  let revocando = $state<ipc.ParEnlazado | null>(null);
  let reloj: ReturnType<typeof setInterval> | undefined;
  let dialogoQr: HTMLDialogElement | undefined = $state();

  function cerrarInvitacion() {
    if (!invitacion) return;
    invitacion = null;
    if (reloj) clearInterval(reloj);
    reloj = undefined;
    if (dialogoQr?.open) dialogoQr.close();
    botonInvitar?.focus();
  }

  const cargar = () => void estado.cargar(ipc.enlaceEstado);
  const cargarConflictos = () => void conflictos.cargar(ipc.sincronizacionConflictos);
  $effect(() => {
    void cambios.version;
    untrack(cargar);
  });
  $effect(() => {
    if (!revisando) return;
    void cambios.version;
    untrack(cargarConflictos);
    return () => conflictos.cancelar();
  });
  onDestroy(() => {
    desmontado = true;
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
      const nueva = await ipc.enlaceInvitar();
      if (desmontado) return;
      invitacion = nueva;
      caduca = invitacion.caducaEnSegundos;
      await tick();
      if (desmontado) return;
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
  <section class="panel grupo" aria-labelledby={idRevision + '-telefonos'}>
    <h2 id={idRevision + '-telefonos'} class="titulo-grupo">
      <Icon nombre="telefono" tamano={20} />{extra.enlace.telefonos}
    </h2>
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
                : extra.enlace
                    .inactivo}{#if e.registros > 0}{` · ${extra.enlace.registros.replace('{n}', String(e.registros))}`}{/if}</span
            >
          </small>
        </span>
        <input
          type="checkbox"
          role="switch"
          checked={e.activo}
          disabled={acciones.ocupado}
          onchange={(ev) => {
            const control = ev.currentTarget;
            const activar = control.checked;
            control.checked = e.activo;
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

      <Boton
        bind:elemento={botonInvitar}
        class="boton"
        variante="primario"
        deshabilitado={!e.activo}
        ocupado={acciones.ocupado}
        onclick={invitar}
        icono="mas"
        etiqueta={extra.enlace.vincular}
      />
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
              <Boton
                type="button"
                class="boton"
                disabled={acciones.ocupado}
                onclick={() => (revocando = par)}>{extra.enlace.revocar}</Boton
              >
            </li>
          {/each}
        </ul>
      {/if}
      <Boton
        aria-expanded={revisando}
        aria-controls={revisando ? idRevision : undefined}
        onclick={() => (revisando = !revisando)}
      >
        {extra.enlace.revisar}{#if e.porRevisar > 0}{` (${e.porRevisar})`}{/if}
      </Boton>
    {/if}
  </section>
</div>

{#if revisando}
  <section id={idRevision} class="panel grupo" aria-labelledby={idRevision + '-conflictos'}>
    <h2 id={idRevision + '-conflictos'}>{extra.enlace.revisar}</h2>
    <EstadoCarga
      cargando={conflictos.cargando}
      fallo={conflictos.fallo}
      reintentar={cargarConflictos}
    />
    {#if conflictos.datos?.length}<p class="ayuda">{extra.enlace.revisarAyuda}</p>
    {:else if conflictos.datos && !conflictos.cargando && !conflictos.fallo}
      <p>{extra.enlace.sinConflictos}</p>
    {/if}
    {#each conflictos.datos ?? [] as c (c.nodo + c.operacion)}
      {@const visibles = c.campos.filter((campo) => !esTecnico(campo.campo))}
      <article class="conflicto">
        <h3>{etiquetaEntidad(c.entidad)}</h3>
        {#if c.borradoAqui}<p class="ayuda">{extra.enlace.borradoAqui}</p>{/if}
        {#if c.borradoEnTelefono}<p class="ayuda">{extra.enlace.borradoTelefono}</p>{/if}
        {#if visibles.length > 0}
          <dl class="campos">
            {#each visibles as campo (campo.campo)}
              <div class="campo">
                <dt>{rotuloCampo(campo.campo)}</dt>
                <dd class="lados">
                  <span class="lado"
                    ><small>{extra.enlace.esteEquipo}</small>{valorCampo(
                      campo.campo,
                      campo.esteEquipo
                    )}</span
                  >
                  <span class="lado"
                    ><small>{extra.enlace.enTelefono}</small>{valorCampo(
                      campo.campo,
                      campo.telefono
                    )}</span
                  >
                </dd>
              </div>
            {/each}
          </dl>
        {/if}
        <div class="acciones">
          <Boton
            type="button"
            variante="contorno"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(() => ipc.sincronizacionResolver(c.nodo, c.operacion, false))}
            >{extra.enlace.usarEste}</Boton
          ><Boton
            type="button"
            variante="primario"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(() => ipc.sincronizacionResolver(c.nodo, c.operacion, true))}
            >{extra.enlace.usarTelefono}</Boton
          >
        </div>
      </article>
    {/each}
  </section>
{/if}

<dialog
  bind:this={dialogoQr}
  class="dialogo-qr"
  aria-labelledby={invitacion ? idRevision + '-qr' : undefined}
  onclose={cerrarInvitacion}
>
  {#if invitacion}
    <header class="cabecera-dialogo">
      <h2 id={idRevision + '-qr'}>{extra.enlace.vincular}</h2>
      <Boton
        type="button"
        class="cerrar"
        aria-label={textos.comun.cerrar}
        onclick={() => dialogoQr?.close()}><Icon nombre="cerrar" tamano={18} /></Boton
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
      <Boton
        type="button"
        variante="contorno"
        onclick={() => void navigator.clipboard?.writeText(invitacion?.texto ?? '')}
        >{extra.enlace.copiarCodigo}</Boton
      >
    </div>
    <p class="ayuda caduca" aria-live="polite">
      {Math.floor(caduca / 60)}:{String(caduca % 60).padStart(2, '0')}
    </p>
  {/if}
</dialog>

<DialogoConfirmar
  abierto={revocando !== null}
  titulo={revocando
    ? extra.enlace.telefono.replace('{alias}', revocando.alias)
    : extra.enlace.revocar}
  mensaje={extra.enlace.revocarConfirmar}
  textoConfirmar={extra.enlace.revocar}
  destructivo
  ocupado={acciones.ocupado}
  onconfirmar={() => {
    const par = revocando;
    if (par)
      void acciones.hacer(async () => {
        await ipc.enlaceRevocar(par.nodo);
        revocando = null;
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
    margin: 0;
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
    flex-direction: row;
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
  .grupos :global(.boton) {
    align-self: flex-start;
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
  .campos {
    display: grid;
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-2) 0 var(--sc-espacio-3);
    font-size: var(--sc-texto-sm);
  }
  .campo {
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--nb-radio-sm, var(--sc-radio-sm, 8px));
    background: var(--m3c-surface-container-high);
  }
  .campo dt {
    font-weight: 600;
    margin-bottom: var(--sc-espacio-1);
  }
  .lados {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9rem, 1fr));
    gap: var(--sc-espacio-2);
    margin: 0;
  }
  .lado {
    display: grid;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .lado small {
    color: var(--m3c-on-surface-variant);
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
  .cabecera-dialogo :global(.cerrar) {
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
