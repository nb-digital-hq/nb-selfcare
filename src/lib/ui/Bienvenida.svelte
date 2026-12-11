<!--
  @component
  Primera ejecución: un asistente por pasos centrado, como la bienvenida de NB Sound
  y el alta de NB SelfCare Mobile. La carcasa no se pinta todavía: sin perfil no hay
  nada que navegar. Traer datos del teléfono o de una copia se ofrece al final, en
  un cajón aparte, en vez de apilar esos bloques bajo el formulario.
-->
<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import { perfilBienvenida, type Bienvenida } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import Logo from './Logo.svelte';

  const acciones = new Acciones();
  let b = $state<Bienvenida>({
    nombre: '',
    nacimiento: '',
    sexo: 'hombre',
    alturaCm: 170,
    pesoActualKg: 70,
    pesoMetaKg: 70,
    ritmoSemanalKg: 0,
    aguaMetaMl: 2000,
    pasosMeta: 6000,
    suenoMetaH: 8,
    antecedentesTca: false,
    tomaHipoglucemiantes: false,
    aparatos: []
  });

  const TOTAL = 4;
  let paso = $state(1);
  let traer = $state<'telefono' | 'copia' | null>(null);
  let formulario = $state<HTMLFormElement | null>(null);

  const titulos = $derived([
    [t.bienvenida.sobreTi, t.bienvenida.sobreTiSub],
    [t.bienvenida.cuerpo, t.bienvenida.cuerpoSub],
    [t.bienvenida.metas, t.bienvenida.metasSub],
    [t.bienvenida.empezar, t.bienvenida.empezarSub]
  ] as const);

  /** Solo se avanza con el paso actual válido: los avisos del navegador señalan qué falta. */
  function avanzar() {
    const campos = formulario?.querySelectorAll<HTMLInputElement>(`[data-paso='${paso}'] input`);
    for (const c of campos ?? []) if (!c.reportValidity()) return;
    paso = Math.min(TOTAL, paso + 1);
  }
</script>

<div class="bienvenida">
  <header class="presentacion">
    <Logo />
    <p class="ceja">{textos.app.nombre}</p>
    <h1>{textos.ui.bienvenida}</h1>
    <p class="subtitulo">{textos.ui.bienvenidaSub}</p>
  </header>

  <form
    class="panel asistente"
    bind:this={formulario}
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      if (paso < TOTAL) return avanzar();
      void acciones.hacer(() => perfilBienvenida($state.snapshot(b)));
    }}
  >
    <div class="progreso" aria-hidden="true">
      {#each { length: TOTAL } as _, i (i)}<span class:hecho={i < paso}></span>{/each}
    </div>
    <p class="paso" aria-live="polite">{t.bienvenida.pasoDe(paso, TOTAL)}</p>
    <h2>{titulos[paso - 1]?.[0]}</h2>
    <p class="ayuda">{titulos[paso - 1]?.[1]}</p>

    <div class="campos" data-paso="1" hidden={paso !== 1}>
      <label
        >{textos.ui.nombre}<input
          bind:value={b.nombre}
          required
          maxlength="60"
          autocomplete="nickname"
        /></label
      >
      <label>{textos.ui.nacimiento}<input type="date" bind:value={b.nacimiento} required /></label>
      <MenuSelector
        ancho
        rotulo={textos.ui.sexo}
        bind:valor={b.sexo}
        opciones={[
          { valor: 'hombre' as typeof b.sexo, etiqueta: textos.ui.hombre },
          { valor: 'mujer' as typeof b.sexo, etiqueta: textos.ui.mujer }
        ]}
      />
    </div>

    <div class="campos" data-paso="2" hidden={paso !== 2}>
      <label
        >{textos.ui.altura}<input
          type="number"
          bind:value={b.alturaCm}
          min="100"
          max="250"
          step="0.1"
          required
        /></label
      >
      <label
        >{textos.ui.peso}<input
          type="number"
          bind:value={b.pesoActualKg}
          min="25"
          max="350"
          step="0.1"
          required
        /></label
      >
      <label
        >{textos.ui.pesoMeta}<input
          type="number"
          bind:value={b.pesoMetaKg}
          min="25"
          max="350"
          step="0.1"
          required
        /></label
      >
    </div>

    <div class="campos" data-paso="3" hidden={paso !== 3}>
      <label
        >{textos.ui.aguaMeta}<input
          type="number"
          bind:value={b.aguaMetaMl}
          min="500"
          max="6000"
          step="100"
          required
        /></label
      >
      <label
        >{textos.ui.suenoMeta}<input
          type="number"
          bind:value={b.suenoMetaH}
          min="3"
          max="14"
          step="0.5"
          required
        /></label
      >
      <label class="check ancho-completo"
        ><input type="checkbox" bind:checked={b.antecedentesTca} />{textos.ui.tca}</label
      >
      <label class="check ancho-completo"
        ><input type="checkbox" bind:checked={b.tomaHipoglucemiantes} />{textos.ui
          .hipoglucemiantes}</label
      >
      <p class="ayuda ancho-completo">{textos.comun.estimacion}</p>
    </div>

    <div class="traer" hidden={paso !== 4}>
      <p class="ayuda">{textos.ui.vincularAlEmpezar}</p>
      <div class="opciones-traer">
        <Boton type="button" icono="telefono" onclick={() => (traer = 'telefono')}
          >{t.bienvenida.telefono}</Boton
        >
        <Boton type="button" icono="importar" onclick={() => (traer = 'copia')}
          >{t.bienvenida.copia}</Boton
        >
      </div>
    </div>

    <div class="navegacion">
      {#if paso > 1}<Boton type="button" variante="texto" onclick={() => (paso -= 1)}
          >{t.bienvenida.atras}</Boton
        >{/if}
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{paso < TOTAL ? t.bienvenida.siguiente : textos.ui.crearPerfil}</Boton
      >
    </div>
  </form>
</div>

{#if traer}<Cajon
    titulo={traer === 'telefono' ? t.bienvenida.telefono : t.bienvenida.copia}
    icono={traer === 'telefono' ? 'telefono' : 'importar'}
    oncerrar={() => (traer = null)}
  >
    {#if traer === 'telefono'}{#await import('./BloqueTelefono.svelte') then m}<m.default
        />{/await}{:else}{#await import('./BloqueCopia.svelte') then m}<m.default />{/await}{/if}
  </Cajon>{/if}

<style>
  .bienvenida {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sc-espacio-5);
    min-height: 100%;
    width: min(36rem, 100%);
    margin: 0 auto;
    padding: var(--sc-espacio-6) var(--sc-espacio-4);
  }
  .presentacion {
    text-align: center;
    --logo-tamano: 4rem;
  }
  .presentacion :global(.logo) {
    margin-inline: auto;
  }
  .presentacion h1 {
    margin: var(--sc-espacio-2) 0;
  }
  .ceja {
    color: var(--m3c-primary);
    font-weight: 650;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    font-size: var(--sc-texto-xs);
  }
  .asistente {
    width: 100%;
    margin: 0;
  }
  .asistente h2 {
    margin: var(--sc-espacio-1) 0;
  }
  .progreso {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-3);
  }
  .progreso span {
    height: 0.3rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-highest);
  }
  .progreso span.hecho {
    background: var(--m3c-primary);
  }
  .paso {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .campos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr));
    gap: var(--sc-espacio-3) var(--sc-espacio-4);
    margin: var(--sc-espacio-4) 0;
  }
  .campos[hidden],
  .traer[hidden] {
    display: none;
  }
  .campos label:not(.check) {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  /* Dentro del asistente los números ocupan su columna entera: el límite global
     de 9rem descuadraba las filas. */
  .campos input:not([type='checkbox']) {
    width: 100%;
    max-width: none;
  }
  .ancho-completo {
    grid-column: 1 / -1;
  }
  .traer {
    margin: var(--sc-espacio-4) 0;
  }
  .opciones-traer {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-3);
  }
  .navegacion {
    display: flex;
    justify-content: flex-end;
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-4);
  }
</style>
