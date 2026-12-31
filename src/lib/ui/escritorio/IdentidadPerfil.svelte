<script lang="ts">
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import { actualizarFotoPerfil, fotoPerfil } from '#lib/core/foto-perfil.svelte.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { perfilFotoPoner } from '#lib/core/ipc/escritorio.ts';
  import { resumen, actualizarResumen } from '#lib/core/resumen.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Icon from '#lib/ui/Icon.svelte';

  /** Días con algo para la persona en este año; sin el dato, la línea dice solo la edad. */
  let { dias = 0 }: { dias?: number } = $props();

  const perfil = $derived(resumen.datos?.perfil ?? null);
  const acciones = new Acciones();
  let editando = $state(false);
  let nombreNuevo = $state('');

  async function cambiarFoto() {
    if (await perfilFotoPoner(t.perfil.cambiarFoto)) await actualizarFotoPerfil();
  }

  function guardarNombre() {
    const limpio = nombreNuevo.trim();
    if (!limpio) return;
    void acciones.hacer(async () => {
      if (limpio !== perfil?.nombre) {
        await ipc.perfilCambiar({ nombre: limpio });
        await actualizarResumen();
      }
      editando = false;
    });
  }

  function enfocar(nodo: HTMLInputElement) {
    nodo.focus();
    nodo.select();
  }
</script>

{#if perfil}
  <header class="identidad">
    <button
      type="button"
      class="foto"
      title={t.perfil.cambiarFoto}
      aria-label={t.perfil.cambiarFoto}
      disabled={acciones.ocupado}
      onclick={() => void acciones.hacer(cambiarFoto, false)}
    >
      {#if fotoPerfil.datos}
        <img src={fotoPerfil.datos} alt="" draggable="false" decoding="async" />
      {:else}
        <span class="inicial" aria-hidden="true"
          >{perfil.nombre.trim().charAt(0).toUpperCase()}</span
        >
      {/if}
      <span class="velo" aria-hidden="true"><Icon nombre="editar" tamano={22} /></span>
    </button>
    <div class="datos">
      {#if editando}
        <input
          class="nombre-campo"
          aria-label={t.perfil.cambiarNombre}
          maxlength="60"
          bind:value={nombreNuevo}
          use:enfocar
          onkeydown={(e) => {
            if (e.key === 'Enter') void guardarNombre();
            if (e.key === 'Escape') {
              e.stopPropagation();
              editando = false;
            }
          }}
        />
        <div class="acciones">
          <Boton ocupado={acciones.ocupado} onclick={guardarNombre}>{textos.comun.guardar}</Boton>
          <Boton disabled={acciones.ocupado} onclick={() => (editando = false)}
            >{textos.comun.cancelar}</Boton
          >
        </div>{:else}
        <h1>
          <button
            type="button"
            class="nombre"
            title={t.perfil.cambiarNombre}
            onclick={() => {
              nombreNuevo = perfil?.nombre ?? '';
              editando = true;
            }}
            >{perfil.nombre}<span class="lapiz" aria-hidden="true"
              ><Icon nombre="editar" tamano={22} /></span
            ></button
          >
        </h1>
        <p class="resumen">
          {[x.perfil.edades(perfil.edad), ...(dias ? [x.anio.diasConAlgo(dias)] : [])].join(' · ')}
        </p>
      {/if}
    </div>
  </header>
{/if}

<style>
  .identidad {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-5);
    margin: calc(-1 * var(--ns-espacio-2)) calc(-1 * var(--ns-espacio-5)) var(--ns-espacio-4);
    padding: var(--ns-espacio-3) var(--ns-espacio-5);
    /* Acaba en el fondo del lienzo, como la cabecera de «Tu música» de NB Sound. */
    background: linear-gradient(
      180deg,
      color-mix(in srgb, var(--m3c-primary-container) 75%, var(--m3c-surface-container-low)) 0%,
      var(--m3c-surface-container-low) 100%
    );
  }
  .foto {
    position: relative;
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 4rem;
    height: 4rem;
    min-height: 0;
    padding: 0;
    overflow: hidden;
    border: 3px solid var(--m3c-primary);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }
  .foto img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .inicial {
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
    color: var(--m3c-primary);
  }
  .velo {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-inverse-surface);
    color: var(--m3c-inverse-on-surface);
    opacity: 0;
    transition: opacity var(--ns-duracion-corta) var(--ns-curva);
  }
  .foto:hover .velo,
  .foto:focus-visible .velo {
    opacity: 0.7;
  }
  .datos {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    min-width: 0;
  }

  h1 {
    margin: 0;
    font-size: var(--sc-texto-2xl);
    line-height: 1.05;
  }
  .resumen {
    margin: 0;
    color: var(--m3c-on-surface-variant);
  }
  .nombre {
    text-align: left;
    white-space: normal;
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-height: 0;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    cursor: text;
  }
  .nombre:hover:not(:disabled) {
    background: none;
  }
  .lapiz {
    display: inline-flex;
    color: var(--m3c-on-surface-variant);
    opacity: 0;
    transition: opacity var(--ns-duracion-corta) var(--ns-curva);
  }
  .nombre:hover .lapiz,
  .nombre:focus-visible .lapiz {
    opacity: 1;
  }
  .nombre-campo {
    width: min(100%, 28rem);
    max-width: none;
    padding: 0 var(--ns-espacio-2);
    border: none;
    border-bottom: 2px solid var(--m3c-primary);
    border-radius: 0;
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
    line-height: 1.05;
  }
  .foto:hover:not(:disabled) {
    border-color: var(--m3c-primary);
  }
  :global(.carcasa[data-ancho='compacto']) :is(h1, .nombre-campo) {
    font-size: var(--sc-texto-xl);
  }
</style>
