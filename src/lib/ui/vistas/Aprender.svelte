<script lang="ts">
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { baseDeEjercicio } from '#lib/core/sesiones/ejercicios.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import FiguraViva from '#lib/ui/experiencias/FiguraViva.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import MapaCorporal from '#lib/ui/escritorio/MapaCorporal.svelte';

  let zona = $state<ipc.Zona>('espalda');
  const recomendados = new Recurso<ipc.Ejercicio[]>();
  function cargar(z: ipc.Zona) {
    return recomendados.cargar(
      () => ipc.ejercicios({ consulta: null, zona: z, nivel: 'beginner', soloCasa: true }),
      z
    );
  }
  $effect(() => {
    void cargar(zona);
    return () => recomendados.reiniciar();
  });
  const nombres = $derived(t.zonas as Record<ipc.Zona, string>);
  const guia = $derived(t.aprender.guias[zona]);
  /** Primero los que la figura sabe enseñar y no necesitan nada; ninguno más de seis. */
  const elegidos = $derived.by(() => {
    const peso = (e: ipc.Ejercicio) =>
      (baseDeEjercicio(e.id) ? 0 : 4) +
      // Colgarse de una barra no es para empezar, por mucho que el catálogo lo diga.
      (baseDeEjercicio(e.id) === 'dominada' ? 6 : 0) +
      (e.categoria === 'strength' ? 0 : 1) +
      (e.equipo === null || e.equipo === 'body only' ? 0 : 1);
    return [...(recomendados.datos ?? [])].sort((a, b) => peso(a) - peso(b)).slice(0, 6);
  });
  let visto = $state<string | null>(null);
  const actual = $derived(elegidos.find((e) => e.id === visto) ?? elegidos[0]);
  const base = $derived(actual ? baseDeEjercicio(actual.id) : null);
</script>

<div class="explorador">
  <section class="panel mapa">
    <p class="ayuda">{t.aprender.toca}</p>
    <MenuSelector
      rotulo={t.aprender.cuerpo}
      bind:valor={zona}
      opciones={Object.entries(nombres).map(([valor, etiqueta]) => ({
        valor: valor as ipc.Zona,
        etiqueta
      }))}
    />
    <MapaCorporal
      etiqueta={t.aprender.cuerpo}
      {nombres}
      seleccion={zona}
      intensidad={{ [zona]: 1 }}
      onelegir={(z) => (zona = z)}
    />
  </section>
  <section class="panel">
    <h2>{nombres[zona]}</h2>
    <p>{guia.para}</p>
    <h3>{t.aprender.claves}</h3>
    <ul class="claves">
      {#each guia.claves as c (c)}<li><Icon nombre="comprobado" tamano={16} />{c}</li>{/each}
    </ul>
    <h3>{t.aprender.empieza}</h3>
    <EstadoCarga
      cargando={recomendados.cargando && !recomendados.datos}
      fallo={recomendados.fallo}
      reintentar={() => void cargar(zona)}
    />
    {#if recomendados.datos?.length === 0}<p class="ayuda">{t.aprender.sinEjercicios}</p>{/if}
    <div class="demostracion">
      {#if actual}
        <figure class="escenario">
          <div class="dibujo">
            {#if base}<FiguraViva {base} />{:else}<Icon nombre="pesa" tamano={64} />{/if}
          </div>
          <figcaption aria-live="polite">
            <strong>{actual.nombre}</strong>
            <small>{actual.zonas.map((z) => nombres[z]).join(' · ')}</small>
          </figcaption>
        </figure>
      {/if}
      <ul class="ejercicios">
        {#each elegidos as e (e.id)}<li>
            <Boton
              class={e.id === actual?.id ? 'ejercicio activo' : 'ejercicio'}
              aria-pressed={e.id === actual?.id}
              title={x.guia.ver(e.nombre)}
              onclick={() => (visto = e.id)}>{e.nombre}</Boton
            >
          </li>{/each}
      </ul>
    </div>
    <a class="enlace-discreto" href="/cuerpo?vista=rutinas"
      >{t.aprender.armaRutina}<Icon nombre="derecha" tamano={16} /></a
    >
  </section>
</div>
<section class="comida-limpia" aria-labelledby="titulo-comida-limpia">
  <h2 id="titulo-comida-limpia">{t.aprender.comida}</h2>
  <div class="fichas">
    {#each t.aprender.fichas as f (f.titulo)}
      <article class="ficha tarjeta-dato">
        <h2>{f.titulo}</h2>
        <p>{f.texto}</p>
        <p class="mito"><strong>{t.aprender.mito}</strong> {f.mito}</p>
      </article>
    {/each}
  </div>
</section>
<p class="ayuda">{t.comun.noEsDiagnostico}</p>

<style>
  .explorador {
    align-items: stretch;
    display: grid;
    grid-template-columns: minmax(0, 20rem) minmax(0, 1fr);
    gap: var(--sc-espacio-5);
  }
  .explorador > :global(.panel) {
    margin-bottom: 0;
  }
  .mapa {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .claves {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .claves li {
    display: flex;
    gap: var(--sc-espacio-2);
    align-items: flex-start;
    line-height: 1.5;
  }
  .claves :global(svg) {
    flex-shrink: 0;
    margin-top: 0.2rem;
    color: var(--m3c-primary);
  }
  .demostracion {
    display: grid;
    grid-template-columns: minmax(0, 15rem) minmax(0, 1fr);
    gap: var(--sc-espacio-4);
    align-items: stretch;
    margin-bottom: var(--sc-espacio-4);
  }
  .escenario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    margin: 0;
    padding: var(--sc-espacio-3);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    text-align: center;
  }
  .dibujo {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    color: var(--m3c-on-surface-variant);
  }
  figcaption {
    display: grid;
  }
  figcaption small {
    color: var(--m3c-on-surface-variant);
  }
  .ejercicios {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    align-content: start;
    gap: var(--sc-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .ejercicios :global(.ejercicio) {
    justify-content: flex-start;
    width: 100%;
    height: auto;
    min-height: 3rem;
    background: var(--m3c-surface-container);
    text-align: left;
    white-space: normal;
  }
  .ejercicios :global(.ejercicio.activo) {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  :global(.carcasa[data-ancho='compacto']) .demostracion {
    grid-template-columns: minmax(0, 1fr);
  }
  .comida-limpia {
    container: fichas / inline-size;
    margin-top: var(--sc-espacio-5);
  }
  .fichas {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--sc-espacio-3);
  }
  .ficha h2 {
    margin-top: 0;
    font-size: var(--sc-texto-md);
  }
  .ficha {
    padding: var(--sc-espacio-5);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
  }
  .ficha p {
    line-height: 1.6;
  }
  .mito {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .explorador {
    grid-template-columns: 1fr;
  }
  :global(.carcasa:not([data-ancho='compacto'])) .fichas {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  @container fichas (min-width: 64rem) {
    :global(.carcasa[data-ancho='amplio']) .fichas {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
</style>
