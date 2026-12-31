<!--
  @component
  La barra lateral: el logotipo arriba (estático, sin enlace), los destinos en tres
  grupos con su rótulo y, al pie, Perfil, Ajustes, contraer la barra y la pantalla
  completa. El destino activo usa el contenedor secundario tonal; el acento
  primario se reserva para la acción principal de la barra superior.

  Por debajo de 1080 px, o si la persona la contrae, queda en riel de 5 rem: solo
  iconos, con la etiqueta como nombre accesible y en el `title`.
-->
<script lang="ts">
  import Boton from './Boton.svelte';
  import { page } from '$app/state';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { AJUSTES, estaActivo, PERFIL, SECCIONES, type Destino } from '#lib/core/navegacion.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';

  let { estrecha = false }: { estrecha?: boolean } = $props();
  const esCompacta = $derived(estrecha || aparienciaActual.barraLateralCompacta);
</script>

{#snippet enlace(destino: Destino)}
  {@const activo = estaActivo(destino, page.url.pathname)}
  <li>
    <a
      href={destino.ruta}
      class="destino"
      class:activo
      aria-current={activo ? 'page' : undefined}
      title={esCompacta ? destino.etiqueta : undefined}
      draggable="false"
    >
      <span class="icono"><Icon nombre={destino.icono} tamano={20} /></span>
      <span class="etiqueta">{destino.etiqueta}</span>
    </a>
  </li>
{/snippet}

<nav class="lateral" aria-label={textos.nav.principal}>
  <div class="marca"><Logo /></div>

  <div class="grupos">
    {#each SECCIONES as seccion (seccion.id)}
      <section class="seccion" aria-labelledby={`rotulo-${seccion.id}`}>
        <h2 class="rotulo" id={`rotulo-${seccion.id}`}>{seccion.etiqueta}</h2>
        <ul>
          {#each seccion.destinos as destino (destino.id)}
            {@render enlace(destino)}
          {/each}
        </ul>
      </section>
    {/each}
  </div>

  <div class="pie">
    <ul>
      {@render enlace(PERFIL)}
      {@render enlace(AJUSTES)}
    </ul>
    <div class="pie-colapso">
      {#if !estrecha}
        <Boton
          type="button"
          class="boton-colapso"
          onclick={() => aparienciaActual.alternarBarraLateral()}
          title={esCompacta ? textos.nav.expandirLateral : undefined}
          aria-label={esCompacta ? textos.nav.expandirLateral : textos.nav.colapsarLateral}
        >
          <span class="icono">
            <Icon nombre={esCompacta ? 'derecha' : 'izquierda'} tamano={20} />
          </span>
          <span class="etiqueta">
            {esCompacta ? textos.nav.expandirLateral : textos.nav.colapsarLateral}
          </span>
        </Boton>
      {/if}
      <Boton
        type="button"
        class="boton-colapso boton-pantalla"
        onclick={() => void pantalla.alternar()}
        title={pantalla.completa ? textos.nav.salirPantallaCompleta : textos.nav.pantallaCompleta}
        aria-label={pantalla.completa
          ? textos.nav.salirPantallaCompleta
          : textos.nav.pantallaCompleta}
        aria-pressed={pantalla.completa}
      >
        <span class="icono">
          <Icon
            nombre={pantalla.completa ? 'salirPantallaCompleta' : 'pantallaCompleta'}
            tamano={20}
          />
        </span>
      </Boton>
    </div>
  </div>
</nav>

<style>
  .lateral .rotulo {
    margin-bottom: clamp(0rem, 0.4cqh, var(--ns-espacio-1));
  }
  .grupos {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: clamp(var(--ns-espacio-1), 1.2cqh, var(--ns-espacio-3));
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .grupos::-webkit-scrollbar {
    display: none;
  }

  .lateral {
    display: flex;
    flex-direction: column;
    /* Todo a la vista en cualquier ventana: lo que se aprieta sale de la altura de la
       propia barra, así que vale también con la interfaz ampliada. */
    gap: clamp(var(--ns-espacio-1), 1.6cqh, var(--ns-espacio-4));
    height: 100%;
    padding: clamp(var(--ns-espacio-2), 1.6cqh, var(--ns-espacio-4)) var(--ns-espacio-3) 0;
    background: var(--m3c-surface);
    overflow: hidden;
  }

  .marca {
    display: grid;
    place-items: center;
    padding-bottom: clamp(0rem, 0.8cqh, var(--ns-espacio-2));

    --logo-tamano: clamp(2.25rem, 8cqh, 4.5rem);
  }

  .rotulo {
    margin: 0 0 var(--ns-espacio-2);
    padding: 0 var(--ns-espacio-4);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: clamp(0rem, 0.4cqh, var(--ns-espacio-1));
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pie {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  .marca,
  .seccion,
  .pie,
  .pie-colapso {
    flex-shrink: 0;
  }

  .destino {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    width: 100%;
    min-height: clamp(1.75rem, 4.7cqh, 2.75rem);
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--nb-radio-nav);
    color: var(--m3c-on-surface-variant);
    text-decoration: none;
    font-size: var(--ns-texto-sm);
    font-weight: 500;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .destino:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  /* El destino activo en píldora tonal suave Material 3, reservando --m3c-primary para CTAs. */
  .destino.activo {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }

  .icono {
    display: grid;
    place-items: center;
    color: var(--m3c-on-surface-variant);
    flex-shrink: 0;
  }

  .activo .icono {
    color: var(--m3c-on-secondary-container);
  }

  .etiqueta {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /*
   * El pie mide lo mismo que la barra de reproducción y su raya está a la misma
   * altura que el borde de ella: la ventana se lee como un solo marco.
   */
  .pie-colapso {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    height: var(--ns-alto-reproductor);
    margin: 0 calc(-1 * var(--ns-espacio-3));
    padding: 0 var(--ns-espacio-3);
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .lateral :global(.boton-colapso) {
    display: flex;
    flex: 1;
    min-width: 0;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    background: transparent;
    border: none;
    border-radius: var(--nb-radio-nav);
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    font-size: var(--ns-texto-sm);
    font-weight: 500;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .lateral :global(.boton-pantalla) {
    flex: 0 0 auto;
    justify-content: center;
    width: 2.75rem;
    padding: 0;
  }

  .lateral :global(.boton-colapso):hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  /* En riel: la carcasa no es amplia (ver anchos.ts) o está en modo compacto manual. */
  :global(.carcasa:not([data-ancho='amplio'])),
  :global(.carcasa.compacta) {
    .lateral {
      align-items: center;
      padding-inline: var(--ns-espacio-2);
    }

    .marca {
      --logo-tamano: 2.75rem;
    }

    .rotulo,
    .etiqueta {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }

    .destino,
    :global(.boton-colapso) {
      position: relative;
      justify-content: center;
      width: 2.75rem;
      min-height: clamp(1.75rem, 4.7cqh, 2.75rem);
      padding: 0;
      border-radius: var(--nb-radio-nav);
      margin: 0 auto;
    }

    .pie-colapso {
      margin: 0 calc(-1 * var(--ns-espacio-2));
      width: auto;
      height: auto;
      flex-direction: column;
      justify-content: center;
      padding: var(--ns-espacio-2) var(--ns-espacio-2);
    }
  }

  /* Muy baja: los rótulos ceden su sitio, pero siguen para los lectores de pantalla. */
  @container lateral (max-height: 38rem) {
    .rotulo {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }
</style>
