<!--
  @component
  La pantalla de una sesión: ocupa toda la ventana, con el avance arriba, la escena en el
  centro y los mandos abajo. Es un `<dialog>` modal: el foco se queda dentro, lo de detrás
  queda inerte y Escape sale. Espacio pausa.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import { textos } from '#lib/i18n/index.ts';

  interface Props {
    titulo: string;
    /** De 0 a 1; sin él no hay barra. */
    avance?: number | null;
    izquierda?: string;
    derecha?: string;
    /** Los mandos y rótulos se retiran mientras no se mueve el puntero. */
    serena?: boolean;
    fondo?: Snippet;
    children: Snippet;
    mandos?: Snippet;
    oncerrar: () => void;
    onespacio?: () => void;
    onflecha?: (sentido: -1 | 1) => void;
  }
  let {
    titulo,
    avance = null,
    izquierda = '',
    derecha = '',
    serena = false,
    fondo,
    children,
    mandos,
    oncerrar,
    onespacio,
    onflecha
  }: Props = $props();

  let dialogo = $state<HTMLDialogElement>();
  let quieto = $state(false);
  let espera: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    const d = dialogo;
    if (!d) return;
    if (!d.open) d.showModal();
    return () => d.close();
  });
  function mover() {
    quieto = false;
    clearTimeout(espera);
    if (serena) espera = setTimeout(() => (quieto = true), 3500);
  }
  $effect(() => {
    void serena;
    mover();
    return () => clearTimeout(espera);
  });
  function teclas(e: KeyboardEvent) {
    mover();
    const enBoton = e.target instanceof HTMLElement && e.target.closest('button, input, [role]');
    if (e.key === ' ' && !enBoton && onespacio) {
      e.preventDefault();
      onespacio();
    } else if ((e.key === 'ArrowLeft' || e.key === 'ArrowRight') && !enBoton && onflecha) {
      e.preventDefault();
      onflecha(e.key === 'ArrowLeft' ? -1 : 1);
    }
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_autofocus -->
<dialog
  bind:this={dialogo}
  autofocus
  class="sesion"
  class:quieto={quieto && serena}
  class:con-fondo={!!fondo}
  aria-label={titulo}
  oncancel={(e) => {
    e.preventDefault();
    oncerrar();
  }}
  onkeydown={teclas}
  onpointermove={mover}
>
  {#if fondo}<div class="fondo">{@render fondo()}</div>{/if}
  <div class="marco">
    <header class="retirable">
      <Boton
        icono="cerrar"
        aria-label={textos.comun.cerrar}
        title={textos.comun.cerrar}
        onclick={oncerrar}
      />
      <h2>{titulo}</h2>
      <span class="hueco"></span>
    </header>
    {#if avance !== null}
      <div class="avance retirable">
        <div class="pista"><span style:transform={`scaleX(${avance})`}></span></div>
        <div class="rotulos tabular"><span>{izquierda}</span><span>{derecha}</span></div>
      </div>
    {/if}
    <div class="escena" role="group" aria-label={titulo}>
      {@render children()}
    </div>
    {#if mandos}<footer class="retirable">{@render mandos()}</footer>{/if}
  </div>
</dialog>

<style>
  .sesion {
    width: 100vw;
    max-width: none;
    height: 100vh;
    max-height: none;
    margin: 0;
    padding: 0;
    border: none;
    background: var(--m3c-surface);
    color: var(--m3c-on-surface);
    overflow: hidden;
  }
  .sesion::backdrop {
    background: var(--m3c-surface);
  }
  .fondo {
    position: absolute;
    inset: 0;
  }
  .marco {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
    height: 100%;
    padding: var(--sc-espacio-4) var(--sc-espacio-5) var(--sc-espacio-5);
  }
  header {
    display: grid;
    grid-template-columns: 2.375rem 1fr 2.375rem;
    align-items: center;
  }
  h2 {
    margin: 0;
    text-align: center;
    font-size: var(--sc-texto-lg);
  }
  .avance {
    width: min(100%, 48rem);
    margin: 0 auto;
  }
  .pista {
    height: 0.375rem;
    border-radius: var(--nb-radio-pleno);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }
  .pista span {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
    transform-origin: left;
  }
  .rotulos {
    display: flex;
    justify-content: space-between;
    margin-top: var(--sc-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .escena {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sc-espacio-3);
    min-height: 0;
    text-align: center;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--sc-espacio-3);
  }
  footer :global(button) {
    min-width: 9rem;
    min-height: 2.75rem;
  }
  footer :global(button.solo-icono) {
    min-width: 2.75rem;
    width: 2.75rem;
  }
  .retirable {
    transition: opacity 400ms var(--sc-curva);
  }
  .quieto {
    cursor: none;
  }
  .quieto .retirable:not(:focus-within) {
    opacity: 0;
  }
  .con-fondo {
    color: var(--sc-escena-tinta);
  }
  .con-fondo :is(h2, .rotulos) {
    color: var(--sc-escena-tinta);
    text-shadow: 0 1px 6px var(--sc-escena-sombra);
  }
  .con-fondo .pista {
    background: var(--sc-escena-pista);
  }
  .con-fondo .pista span {
    background: var(--sc-escena-tinta);
  }
  .con-fondo :is(header, footer) :global(button) {
    border-color: var(--sc-escena-linea);
    background: var(--sc-escena-velo);
    color: var(--sc-escena-tinta);
  }
</style>
