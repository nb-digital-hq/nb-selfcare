<!--
  @component
  La barra superior, con la misma geometría que NB Sound: buscador en píldora a la
  izquierda y, a la derecha, el chip «Teléfono» (abre su cajón, como «Dispositivos»
  en NB Sound) y una única acción primaria «+ Registrar comida» (cajón de registro).
-->
<script lang="ts">
  import Boton from './Boton.svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import {
    buscarAlimentos,
    busquedaGlobal,
    escribirAlimentos,
    fijarBusquedaContextual
  } from '#lib/core/busqueda.svelte.ts';
  import { alcanceDeBusqueda } from '#lib/core/subvista.ts';
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import Icon from './Icon.svelte';
  import { cajones } from '#lib/core/cajones.svelte.ts';

  let { onregistrar, registrando = false }: { onregistrar: () => void; registrando?: boolean } =
    $props();
  let ancho = $state(0);
  /** Los botones llevan su nombre solo si la búsqueda sigue teniendo sitio. */
  const conNombres = $derived(ancho === 0 || ancho >= 816);
  const contexto = $derived(
    alcanceDeBusqueda(page.url.pathname, page.url.searchParams.get('vista'), estadoVistas.pestanas)
  );
  // Un solo campo para todo el espacio: en Nutrición el catálogo lee esta misma
  // consulta en vivo, así que ninguna vista necesita un segundo buscador.
  const valorCampo = $derived(
    contexto === 'recetas'
      ? busquedaGlobal.recetas
      : contexto === 'ejercicios'
        ? busquedaGlobal.ejercicios
        : busquedaGlobal.consulta
  );
  const etiquetaPlaceholder = $derived(
    contexto === 'recetas'
      ? textos.ui.buscarRecetas
      : contexto === 'ejercicios'
        ? textos.ui.buscarEjercicios
        : textos.ui.buscarSuite
  );
  function alEscribir(valor: string) {
    if (contexto === 'alimentos') escribirAlimentos(valor);
    else fijarBusquedaContextual(contexto, valor);
  }
</script>

<header class="superior" class:solo-iconos={!conNombres} bind:clientWidth={ancho}>
  <search class="busqueda">
    <form
      class="caja"
      onsubmit={(e) => {
        e.preventDefault();
        if (contexto === 'alimentos' && buscarAlimentos(busquedaGlobal.consulta)) {
          void goto('/comida?vista=catalogo');
        }
      }}
    >
      <span class="icono-buscar"><Icon nombre="buscar" tamano={20} /></span>
      <input
        type="search"
        value={valorCampo}
        oninput={(e) => alEscribir(e.currentTarget.value)}
        maxlength="120"
        autocomplete="off"
        spellcheck="false"
        placeholder={etiquetaPlaceholder}
        aria-label={etiquetaPlaceholder}
      />
      {#if valorCampo}
        <Boton
          type="button"
          class="boton-borrar"
          aria-label={textos.comun.cerrar}
          title={textos.comun.cerrar}
          onclick={() => alEscribir('')}
        >
          <Icon nombre="cerrar" tamano={16} />
        </Boton>
      {/if}
    </form>
  </search>

  <!-- El tooltip solo cuando el botón se queda en icono: con el nombre visible repetía
       el mismo texto encima. -->
  <div class="acciones">
    <Boton
      type="button"
      class="boton-dispositivos"
      aria-label={textos.ui.dispositivos}
      title={conNombres ? undefined : textos.ui.dispositivos}
      aria-expanded={cajones.dispositivos}
      onclick={() => (cajones.dispositivos = !cajones.dispositivos)}
    >
      <Icon nombre="telefono" tamano={18} />
      <span class="texto-dispositivos">{textos.ui.dispositivos}</span>
    </Boton>
    <Boton
      type="button"
      variante="primario"
      class="boton-anadir"
      aria-label={textos.ui.registroRapido}
      title={conNombres ? undefined : textos.ui.registroRapido}
      aria-expanded={registrando}
      onclick={onregistrar}
    >
      <Icon nombre="mas" tamano={20} />
      <span class="texto-anadir">{textos.ui.registroRapido}</span>
    </Boton>
  </div>
</header>

{#if cajones.dispositivos}
  {#await import('./CajonDispositivos.svelte') then m}
    <m.default oncerrar={() => (cajones.dispositivos = false)} />
  {/await}
{/if}

<style>
  /*
   * `contain: layout size`: escribir en la búsqueda no puede ensuciar la
   * disposición de lo que hay debajo. NB Books lo midió en WebKitGTK: sin esto,
   * 133 ms por letra; con esto, 17.
   */
  .superior {
    contain: layout size;
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-4);
    height: var(--ns-alto-superior);
    padding: 0 var(--ns-espacio-5);
    background: var(--m3c-surface);
  }

  .busqueda {
    flex: 1;
    min-width: 0;
    max-width: 40rem;
  }

  .caja {
    margin: 0;
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
  }

  .caja:focus-within {
    outline: 2px solid var(--m3c-primary);
  }

  /* La caja entera ya marca el foco; el contorno del propio campo, dentro,
     dibujaba un segundo marco. */
  .caja input:focus-visible {
    outline-color: transparent;
  }

  .icono-buscar {
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
  }

  /* El campo va sin marco propio en todos los lenguajes: el marco es la caja. */
  .superior .caja input {
    min-height: 0;
    padding: 0;
    border: none;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
  }

  input::-webkit-search-cancel-button,
  input::-webkit-search-decoration {
    appearance: none;
    -webkit-appearance: none;
    display: none;
  }

  input::placeholder {
    color: var(--m3c-on-surface-variant);
  }

  .superior :global(button.boton-borrar) {
    display: grid;
    place-items: center;
    width: 1.75rem;
    min-height: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: none;
    box-shadow: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .superior :global(.boton-borrar):hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .acciones {
    flex: 0 0 auto;
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .superior :global(.boton-dispositivos) {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-control);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      border-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .superior :global(.boton-dispositivos):hover {
    background: var(--m3c-surface-container-high);
  }

  .superior :global(.boton-dispositivos[aria-expanded='true']) {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    border-color: var(--m3c-primary);
  }

  .solo-iconos :is(.texto-dispositivos, .texto-anadir) {
    display: none;
  }

  .superior.solo-iconos :global(:is(.boton-dispositivos, .boton-anadir)) {
    width: 2.75rem;
    padding: 0;
    justify-content: center;
  }

  .superior :global(.boton-anadir) {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--nb-radio-control);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .superior :global(.boton-anadir):hover {
    background: var(--m3c-primary-dim, var(--m3c-primary));
  }

  .superior :global(.boton-anadir[aria-expanded='true']) {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
</style>
