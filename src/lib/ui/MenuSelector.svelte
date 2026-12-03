<!--
  @component
  Selector desplegable con estética de app de escritorio (Material 3 Menu / Popover).
  Reemplaza el elemento nativo <select> con un botón interactivo y un menú flotante accesible.
-->
<script lang="ts" generics="T extends string | number">
  import { tick } from 'svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  interface Opcion {
    valor: T;
    etiqueta: string;
    icono?: NombreDeIcono;
  }

  interface Props {
    opciones: readonly Opcion[];
    valor: T;
    onchange?: (nuevoValor: T) => void;
    rotulo?: string;
    ariaLabel?: string;
    deshabilitado?: boolean;
    icono?: NombreDeIcono;
    compacto?: boolean;
    controlado?: boolean;
    /** Rótulo dentro de la cápsula («Momento: Almuerzo»), como en NB Sound. */
    prefijo?: string;
    /** Ocupa todo el ancho disponible (formularios en cajón o diálogo). */
    ancho?: boolean;
  }

  let {
    opciones,
    valor = $bindable(),
    onchange,
    rotulo,
    ariaLabel,
    deshabilitado = false,
    icono,
    compacto = false,
    controlado = false,
    prefijo,
    ancho = false
  }: Props = $props();
  /*
   * El rótulo ya no va apilado encima en letra grande: se integra como prefijo en
   * la cápsula, igual que los selectores de NB Sound y NB Books. El nombre
   * accesible sigue siendo el rótulo completo.
   */
  const textoPrefijo = $derived(prefijo ?? rotulo);

  let abierto = $state(false);
  let botonRef = $state<HTMLButtonElement | null>(null);
  let popoverRef = $state<HTMLDivElement | null>(null);

  const opcionSeleccionada = $derived(opciones.find((o) => o.valor === valor) ?? opciones[0]);

  /**
   * El menú va en la capa superior (popover) y se coloca midiendo la ventana: si
   * no cabe debajo y hay más sitio arriba, se voltea; si se sale por la derecha,
   * se alinea al borde; y su altura se acota con desplazamiento interno.
   */
  async function alternar() {
    if (deshabilitado || !popoverRef || !botonRef) return;
    if (abierto) {
      popoverRef.hidePopover();
      return;
    }
    const margen = 8;
    const r = botonRef.getBoundingClientRect();
    popoverRef.style.left = `${Math.max(margen, r.left)}px`;
    popoverRef.style.top = `${r.bottom + 4}px`;
    popoverRef.showPopover();
    await tick();
    const menu = popoverRef.querySelector<HTMLElement>('.menu-opciones');
    if (!menu) return;
    const anchoMenu = menu.offsetWidth || 180;
    const altoMenu = menu.offsetHeight || 220;
    const abajo = window.innerHeight - r.bottom - margen;
    const arriba = r.top - margen;
    if (altoMenu > abajo && arriba > abajo) {
      popoverRef.style.top = `${Math.max(margen, r.top - Math.min(altoMenu, arriba) - 4)}px`;
      menu.style.maxHeight = `${Math.max(120, arriba - 4)}px`;
    } else {
      menu.style.maxHeight = `${Math.max(120, Math.min(320, abajo - 4))}px`;
    }
    if (r.left + anchoMenu > window.innerWidth - margen) {
      popoverRef.style.left = `${Math.max(margen, Math.min(r.right - anchoMenu, window.innerWidth - anchoMenu - margen))}px`;
    }
  }

  function seleccionar(op: Opcion) {
    // Los ajustes remotos se muestran solo cuando su propietario los confirma.
    if (!controlado) valor = op.valor;
    onchange?.(op.valor);
    popoverRef?.hidePopover();
    botonRef?.focus();
  }

  function alPulsarTecla(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const idx = opciones.findIndex((o) => o.valor === valor);
      const siguiente =
        e.key === 'ArrowDown' ? Math.min(opciones.length - 1, idx + 1) : Math.max(0, idx - 1);
      if (opciones[siguiente]) {
        seleccionar(opciones[siguiente]);
      }
    }
  }
</script>

<div class="menu-selector" class:compacto class:ancho>
  <button
    type="button"
    class="gatillo"
    bind:this={botonRef}
    onclick={() => void alternar()}
    onkeydown={alPulsarTecla}
    disabled={deshabilitado}
    aria-haspopup="listbox"
    aria-expanded={abierto}
    aria-label={ariaLabel ?? rotulo ?? prefijo}
  >
    {#if icono || opcionSeleccionada?.icono}
      <Icon nombre={opcionSeleccionada?.icono ?? icono!} tamano={16} />
    {/if}
    {#if textoPrefijo}
      <span class="prefijo">{textoPrefijo}:</span>
    {/if}
    <span class="texto-seleccion">{opcionSeleccionada?.etiqueta ?? ''}</span>
    <span class="flecha"><Icon nombre="abajo" tamano={14} /></span>
  </button>

  <div
    class="capa-popover"
    popover="auto"
    bind:this={popoverRef}
    ontoggle={(e) => (abierto = e.newState === 'open')}
  >
    {#if abierto}
      <div class="menu-opciones" role="listbox" tabindex="-1">
        {#each opciones as op (op.valor)}
          {@const esActivo = op.valor === valor}
          <button
            type="button"
            class="opcion"
            class:activa={esActivo}
            role="option"
            aria-selected={esActivo}
            onclick={() => seleccionar(op)}
          >
            {#if op.icono}
              <Icon nombre={op.icono} tamano={16} />
            {/if}
            <span class="etiqueta-opcion">{op.etiqueta}</span>
            {#if esActivo}
              <span class="marca-check">
                <Icon nombre="comprobado" tamano={14} />
              </span>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .menu-selector {
    position: relative;
    display: inline-flex;
    align-items: center;
    min-width: 0;
    font-size: var(--sc-texto-sm);
    line-height: 1.4;
  }
  .menu-selector.ancho {
    display: flex;
    width: 100%;
  }
  .menu-selector.ancho .gatillo {
    width: 100%;
  }

  .gatillo {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-width: 0;
    max-width: 100%;
    min-height: 2.25rem;
    padding: 0 var(--nb-espacio-4, 1rem);
    border: var(--nb-borde-control);
    border-radius: var(--nb-radio-select);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--sc-texto-sm);
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background var(--sc-duracion-corta) var(--sc-curva),
      border-color var(--sc-duracion-corta) var(--sc-curva);
  }

  .gatillo:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
    border-color: var(--m3c-outline);
  }

  .gatillo[aria-expanded='true'] {
    border-color: var(--m3c-primary);
  }

  .gatillo:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
    border-radius: var(--nb-radio-select);
  }

  .gatillo:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .prefijo {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }

  .texto-seleccion {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .flecha {
    display: inline-flex;
    margin-inline-start: auto;
    color: var(--m3c-on-surface-variant);
  }

  .capa-popover {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: 0;
    border: none;
    background: none;
    overflow: visible;
  }

  .capa-popover:popover-open {
    display: block;
  }

  .menu-opciones {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    min-width: 11rem;
    max-height: 20rem;
    overflow-x: hidden;
    overflow-y: auto;
    padding: var(--sc-espacio-2);
    border: var(--nb-borde-flotante);
    border-radius: var(--nb-radio-popover);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-flotante);
  }

  .opcion {
    position: relative;
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: var(--sc-espacio-2);
    width: 100%;
    min-height: 2.125rem;
    overflow: hidden;
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
    border: none;
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--sc-texto-sm);
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    transition: background var(--sc-duracion-corta) var(--sc-curva);
  }

  /* El foco se dibuja dentro de la cápsula: ni el anillo ni el hover invaden el
     redondeado de la opción ni del menú cuando otra está seleccionada. */
  .opcion:focus-visible {
    border-radius: var(--nb-radio-control);
    outline: 2px solid var(--m3c-primary);
    outline-offset: -2px;
  }

  .opcion:hover {
    background: var(--m3c-surface-container-highest);
  }

  .opcion.activa {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }

  .opcion.activa:hover {
    background: color-mix(
      in srgb,
      var(--m3c-on-secondary-container) 8%,
      var(--m3c-secondary-container)
    );
  }

  .etiqueta-opcion {
    flex: 1;
    white-space: nowrap;
  }

  .marca-check {
    display: inline-flex;
    align-items: center;
    color: var(--m3c-primary);
  }

  .compacto .gatillo {
    min-height: 1.875rem;
    padding: 0 var(--sc-espacio-3);
    font-size: var(--sc-texto-xs);
  }
</style>
