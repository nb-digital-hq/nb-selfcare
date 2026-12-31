<!--
  @component
  Primera ejecución: una portada que enseña qué se puede hacer y, después, tres pasos
  cortos. La carcasa no se pinta todavía: sin perfil no hay nada que navegar. Quien ya usa
  la aplicación en el teléfono o tiene una copia trae sus datos desde la misma portada.
-->
<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import { perfilBienvenida, type Bienvenida } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { menosMovimiento } from '#lib/core/sesiones/reloj.svelte.ts';
  import FiguraViva from './experiencias/FiguraViva.svelte';
  import Paisaje from './experiencias/Paisaje.svelte';
  import Icon from './Icon.svelte';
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

  const TOTAL = 3;
  /** 0 es la portada. */
  let paso = $state(0);
  let traer = $state<'telefono' | 'copia' | null>(null);
  let formulario = $state<HTMLFormElement | null>(null);

  const titulos = $derived([
    [t.bienvenida.sobreTi, t.bienvenida.sobreTiSub],
    [t.bienvenida.cuerpo, t.bienvenida.cuerpoSub],
    [t.bienvenida.metas, t.bienvenida.metasSub]
  ] as const);

  /** El paisaje respira despacio, seis veces por minuto. */
  const quieto = menosMovimiento();
  let segundos = $state(0);
  $effect(() => {
    if (quieto) return;
    const inicio = performance.now();
    let marco = requestAnimationFrame(function mover(ahora) {
      segundos = (ahora - inicio) / 1000;
      marco = requestAnimationFrame(mover);
    });
    return () => cancelAnimationFrame(marco);
  });
  const aire = $derived(0.5 - 0.5 * Math.cos((segundos / 10) * Math.PI * 2));

  /** Solo se avanza con el paso actual válido: los avisos del navegador señalan qué falta. */
  function avanzar() {
    const campos = formulario?.querySelectorAll<HTMLInputElement>(`[data-paso='${paso}'] input`);
    for (const c of campos ?? []) if (!c.reportValidity()) return;
    paso = Math.min(TOTAL, paso + 1);
  }
</script>

<div class="marco">
  <div class="bienvenida">
    <div class="escena">
      <Paisaje clave="mar" {aire} tiempo={segundos} {quieto} />
      <header class="presentacion">
        <Logo />
        <p class="ceja">{textos.app.nombre}</p>
        <h1>{x.bienvenida.titulo}</h1>
        <p class="subtitulo">{x.bienvenida.sub}</p>
      </header>
    </div>

    <form
      class="asistente"
      bind:this={formulario}
      novalidate
      onsubmit={(e) => {
        e.preventDefault();
        if (paso < TOTAL) return avanzar();
        void acciones.hacer(() => perfilBienvenida($state.snapshot(b)));
      }}
    >
      {#if paso === 0}
        <ul class="ofrece">
          <li>
            <span class="muestra"><Icon nombre="comida" tamano={34} /></span>
            <div>
              <h2>{x.bienvenida.a.titulo}</h2>
              <p>{x.bienvenida.a.texto}</p>
            </div>
          </li>
          <li>
            <span class="muestra figura"><FiguraViva base="sentadilla" /></span>
            <div>
              <h2>{x.bienvenida.b.titulo}</h2>
              <p>{x.bienvenida.b.texto}</p>
            </div>
          </li>
          <li>
            <span class="muestra"><Icon nombre="privacidad" tamano={34} /></span>
            <div>
              <h2>{x.bienvenida.c.titulo}</h2>
              <p>{x.bienvenida.c.texto}</p>
            </div>
          </li>
        </ul>
        <Boton type="submit" variante="primario" class="empezar">{x.bienvenida.empezar}</Boton>
        <div class="traer">
          <p id="ya-uso">{x.bienvenida.traer}</p>
          <div class="acciones" role="group" aria-labelledby="ya-uso">
            <Boton type="button" icono="telefono" onclick={() => (traer = 'telefono')}
              >{t.bienvenida.telefono}</Boton
            >
            <Boton type="button" icono="importar" onclick={() => (traer = 'copia')}
              >{t.bienvenida.copia}</Boton
            >
          </div>
        </div>
      {:else}
        <div class="progreso" aria-hidden="true">
          {#each { length: TOTAL } as _, i (i)}<span class:hecho={i < paso}></span>{/each}
        </div>
        <p class="paso" aria-live="polite">{t.bienvenida.pasoDe(paso, TOTAL)}</p>
        <h2>{titulos[paso - 1]?.[0]}</h2>
        <p class="ayuda">{titulos[paso - 1]?.[1]}</p>
      {/if}

      <div class="campos" data-paso="1" hidden={paso !== 1}>
        <label
          >{textos.ui.nombre}<input
            bind:value={b.nombre}
            required
            maxlength="60"
            autocomplete="nickname"
          /></label
        >
        <label>{textos.ui.nacimiento}<input type="date" bind:value={b.nacimiento} required /></label
        >
        <div class="campo">
          <span aria-hidden="true">{textos.ui.sexo}</span>
          <MenuSelector
            ariaLabel={textos.ui.sexo}
            ancho
            bind:valor={b.sexo}
            opciones={[
              { valor: 'hombre' as typeof b.sexo, etiqueta: textos.ui.hombre },
              { valor: 'mujer' as typeof b.sexo, etiqueta: textos.ui.mujer }
            ]}
          />
        </div>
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

      <div class="navegacion" hidden={paso === 0}>
        {#if paso > 0}<Boton type="button" variante="texto" onclick={() => (paso -= 1)}
            >{t.bienvenida.atras}</Boton
          ><Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{paso < TOTAL ? t.bienvenida.siguiente : textos.ui.crearPerfil}</Boton
          >{/if}
      </div>
    </form>
  </div>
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
  .marco {
    container: bienvenida / inline-size;
    height: 100%;
  }
  .bienvenida {
    display: grid;
    grid-template-columns: minmax(0, 1.15fr) minmax(24rem, 1fr);
    min-height: 100%;
  }
  .escena {
    position: relative;
    display: grid;
    align-items: end;
    overflow: hidden;
    min-height: 16rem;
    color: var(--sc-escena-tinta);
  }
  .presentacion {
    position: relative;
    padding: var(--sc-espacio-6);
    text-shadow: 0 1px 1.5rem var(--sc-escena-sombra);
    --logo-tamano: 4rem;
  }
  .presentacion h1 {
    max-width: 18ch;
    margin: var(--sc-espacio-2) 0;
    font-size: clamp(2rem, 4vw, 3.25rem);
    line-height: 1.08;
  }
  .presentacion .subtitulo {
    max-width: 40ch;
    margin: 0;
    color: inherit;
    font-size: var(--sc-texto-lg);
  }
  .ceja {
    margin: var(--sc-espacio-4) 0 0;
    font-weight: 650;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    font-size: var(--sc-texto-xs);
  }
  .asistente {
    align-self: center;
    width: min(100%, 34rem);
    margin: 0 auto;
    padding: var(--sc-espacio-6);
  }
  .asistente h2 {
    margin: var(--sc-espacio-1) 0;
  }
  .ofrece {
    display: grid;
    gap: var(--sc-espacio-5);
    margin: 0 0 var(--sc-espacio-6);
    padding: 0;
    list-style: none;
  }
  .ofrece li {
    display: grid;
    grid-template-columns: 5rem minmax(0, 1fr);
    align-items: center;
    gap: var(--sc-espacio-4);
  }
  .ofrece h2 {
    font-size: var(--sc-texto-lg);
  }
  .ofrece p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
  }
  .muestra {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .muestra.figura {
    padding: var(--sc-espacio-2);
    background: var(--m3c-surface-container-highest);
  }
  .asistente :global(.empezar) {
    width: 100%;
    justify-content: center;
  }
  .traer {
    margin-top: var(--sc-espacio-5);
  }
  .traer p {
    margin: 0 0 var(--sc-espacio-2);
    color: var(--m3c-on-surface-variant);
  }
  @container bienvenida (max-width: 52rem) {
    .bienvenida {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto 1fr;
    }
    .asistente {
      align-self: start;
    }
  }
  .progreso {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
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
  .navegacion[hidden] {
    display: none;
  }
  .campos .campo,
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
  .navegacion {
    display: flex;
    justify-content: flex-end;
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-4);
  }
</style>
