<script lang="ts">
  import { onMount, untrack, type Snippet } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { diaLocal } from '#lib/core/dia.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { precargarFotoPerfil } from '#lib/core/foto-perfil.svelte.ts';
  import { resumen, actualizarResumen } from '#lib/core/resumen.svelte.ts';
  import { escuchar, type AvisoEscritorio } from '#lib/core/ipc/index.ts';
  import type { DestinoSuite } from '#lib/bindings/index.ts';
  import { buscarAlimentos, fijarBusquedaContextual } from '#lib/core/busqueda.svelte.ts';
  import { rutaGuardadaValida, rutaDeArranque } from '#lib/core/navegacion.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { aEscalaBase, clasificarAncho } from './anchos';
  import NavLateral from './NavLateral.svelte';
  import BarraSuperior from './BarraSuperior.svelte';
  import EstadoCarga from './EstadoCarga.svelte';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { restaurarDesplazamiento, seguirDesplazamiento } from '#lib/core/desplazamiento.ts';

  let { children }: { children: Snippet } = $props();
  let ancho = $state(1280);
  let rapida = $state(false);
  const clase = $derived(clasificarAncho(aEscalaBase(ancho, aparienciaActual.actual.escala)));

  /** Lo que se puede editar conserva su menú contextual (copiar, pegar, corregir). */
  function editable(objetivo: EventTarget | null): boolean {
    return (
      objetivo instanceof HTMLElement &&
      Boolean(
        objetivo.closest('input, textarea, [contenteditable="true"], [data-seleccionable="true"]')
      )
    );
  }

  function alRecuperarFoco() {
    const actual = resumen.datos;
    const ahora = new Date();
    if (actual && (actual.dia !== diaLocal(ahora) || actual.hora !== ahora.getHours())) {
      cambios.avisar();
    }
  }

  function alPulsar(e: KeyboardEvent) {
    if (e.key === 'F11') {
      e.preventDefault();
      void pantalla.alternar();
      return;
    }
    if (
      e.key === 'Escape' &&
      pantalla.completa &&
      !document.querySelector('dialog[open], [popover]:popover-open')
    ) {
      e.preventDefault();
      void pantalla.salir();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k' && resumen.datos?.perfil) {
      e.preventDefault();
      rapida = true;
    }
  }
  $effect(() => {
    if (cambios.restauraciones) void aparienciaActual.cargar(document.documentElement);
  });
  let navegacionLista = $state(false);
  $effect(() => {
    void cambios.version;
    void untrack(actualizarResumen);
  });
  onMount(() => {
    void precargarFotoPerfil();
    let viva = true;
    const cancelaciones: (() => void)[] = [];
    const suscribir = <T,>(evento: string, funcion: (carga: T) => void) => {
      void escuchar<T>(evento, funcion)
        .then((cancelar) => {
          if (viva) cancelaciones.push(cancelar);
          else cancelar();
        })
        .catch(() => {});
    };
    suscribir<void>('datos:cambio', () => {
      cambios.avisar();
    });
    suscribir<AvisoEscritorio>('avisos:aviso', (aviso) => {
      if (aviso.tipo === 'toma') notificar.informacion(textos.ui.tomas);
      else
        notificar.informacion(
          aviso.tipo === 'vista'
            ? textos.ui.descansoVisual
            : aviso.tipo === 'agua'
              ? textos.ui.agua
              : textos.ui.pausaActiva
        );
    });
    void pantalla.sincronizar();
    suscribir<string>('avisos:empezar', () => {
      void goto('/cuidado');
    });
    // NB Hub (tablero o NB Spotlight) pide abrir una sección: el runtime ya la validó
    // contra su lista cerrada; aquí solo se aceptan rutas internas simples.
    suscribir<DestinoSuite>('suite:abrir', (d) => {
      if (!/^\/[a-z]*$/.test(d.ruta)) return;
      if (d.busqueda && d.alcance === 'alimentos') buscarAlimentos(d.busqueda);
      else if (d.busqueda && (d.alcance === 'recetas' || d.alcance === 'ejercicios'))
        fijarBusquedaContextual(d.alcance, d.busqueda);
      void goto(d.ruta);
    });
    void (async () => {
      try {
        const ruta = rutaDeArranque(page.url.pathname, localStorage.getItem('sc:ultima-ruta'));
        if (ruta) await goto(ruta, { replaceState: true });
      } catch {
        /* La caché no impide abrir Hoy. */
      } finally {
        navegacionLista = true;
      }
    })();
    return () => {
      viva = false;
      for (const cancelar of cancelaciones) cancelar();
      resumen.cancelar();
    };
  });
  $effect(() => {
    if (!navegacionLista) return;
    const ruta = page.url.pathname || '/';
    if (rutaGuardadaValida(ruta)) {
      try {
        localStorage.setItem('sc:ultima-ruta', ruta);
      } catch {
        /* La navegación no depende de la caché. */
      }
    }
  });
  // Cada vista vuelve a donde se dejó su desplazamiento, también tras reiniciar.
  let principal = $state<HTMLElement | null>(null);
  $effect(() => {
    const nodo = principal;
    if (!nodo || !navegacionLista) return;
    const clave = `ruta:${page.url.pathname || '/'}`;
    const soltarRestaurar = restaurarDesplazamiento(nodo, clave);
    const soltarSeguir = seguirDesplazamiento(nodo, () => clave);
    return () => {
      soltarRestaurar();
      soltarSeguir();
    };
  });
  const sinPerfil = $derived(!!resumen.datos && !resumen.datos.perfil && !resumen.fallo);
</script>

<svelte:window
  onfocus={alRecuperarFoco}
  onkeydown={alPulsar}
  onresize={() => void pantalla.sincronizar()}
  oncontextmenu={(e) => {
    if (!editable(e.target)) e.preventDefault();
  }}
/>
{#if rapida}{#await import('./EntradaRapida.svelte') then modulo}<modulo.default
      oncerrar={() => (rapida = false)}
    />{/await}{/if}
{#if sinPerfil}
  <!-- Primera ejecución: el asistente a pantalla completa, sin barras vacías. -->
  <main id="contenido" class="primera-vez" tabindex="-1">
    {#await import('./Bienvenida.svelte')}
      <EstadoCarga cargando={true} fallo={null} reintentar={() => {}} />
    {:then m}<m.default />{/await}
  </main>
{:else}
  <a class="saltar" href="#contenido">{textos.ui.irContenido}</a>
  <div
    class="carcasa"
    class:compacta={aparienciaActual.barraLateralCompacta}
    data-ancho={clase}
    bind:clientWidth={ancho}
  >
    <aside class="lateral-contenedor" aria-label={textos.nav.principal}>
      <NavLateral estrecha={clase !== 'amplio'} />
    </aside>
    <div class="superior-contenedor">
      <BarraSuperior onregistrar={() => (rapida = !rapida)} registrando={rapida} />
    </div>
    <div class="lienzo">
      <!-- Ajustes desplaza sus dos columnas por separado: el contenido no se
         desplaza entero, para que el índice no comparta desplazamiento. -->
      <main
        bind:this={principal}
        id="contenido"
        class="contenido"
        class:vista-fijada={page.url.pathname === '/ajustes'}
        tabindex="-1"
      >
        <EstadoCarga
          cargando={resumen.cargando && !resumen.datos}
          fallo={resumen.fallo}
          reintentar={() => void actualizarResumen()}
        />
        {#if resumen.datos?.perfil}{@render children()}{/if}
      </main>
    </div>
  </div>
{/if}
<!-- Avisos: se cargan aparte, fuera del paquete de arranque. -->
{#await import('./Avisos.svelte') then m}<m.default />{/await}
{#if resumen.datos}{#await import('./escritorio/AutorizacionHub.svelte') then m}<m.default
    />{/await}{/if}

<style>
  .primera-vez {
    height: 100vh;
    overflow-y: auto;
    background: var(--m3c-surface-container-low);
  }
  /* Misma rejilla, lienzo y medidas que NB Sound (sin la fila del reproductor). */
  .carcasa {
    container: carcasa / inline-size;
    display: grid;
    grid-template-columns: var(--ns-ancho-lateral) minmax(0, 1fr);
    grid-template-rows: var(--ns-alto-superior) minmax(0, 1fr);
    grid-template-areas:
      'lateral superior'
      'lateral contenido';
    height: 100vh;
    overflow: hidden;
    background: var(--m3c-surface);
  }
  .lateral-contenedor {
    grid-area: lateral;
    /* La barra se mide a sí misma: con poca altura aprieta los destinos. */
    container: lateral / size;
    min-height: 0;
  }
  .superior-contenedor {
    grid-area: superior;
    min-width: 0;
  }
  .lienzo {
    grid-area: contenido;
    min-height: 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--m3c-surface-container-low);
    border-radius: var(--ns-radio-xl);
    margin: 0 var(--ns-espacio-4) var(--ns-espacio-2) 0;
    overflow: hidden;
    position: relative;
  }
  .contenido {
    flex: 1 1 auto;
    min-height: 0;
    min-width: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: var(--ns-espacio-2) var(--ns-espacio-5) var(--ns-espacio-6);
  }
  .contenido.vista-fijada {
    overflow: hidden;
    padding-bottom: 0;
  }
  .carcasa:not([data-ancho='amplio']),
  .carcasa.compacta {
    grid-template-columns: var(--ns-ancho-riel) minmax(0, 1fr);
  }
  .saltar {
    position: fixed;
    top: -10rem;
    left: 1rem;
    z-index: 100;
    padding: 1rem;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .saltar:focus {
    top: 1rem;
  }
</style>
