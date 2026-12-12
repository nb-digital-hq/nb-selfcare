<script lang="ts">
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Icon from '#lib/ui/Icon.svelte';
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
    <ul class="ejercicios">
      {#each (recomendados.datos ?? []).slice(0, 6) as e (e.id)}<li>
          <span class="icono-ej" aria-hidden="true"><Icon nombre="pesa" tamano={16} /></span
          >{e.nombre}
        </li>{/each}
    </ul>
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
  .ejercicios {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
    gap: var(--sc-espacio-2);
  }
  .ejercicios li {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
    font-weight: 600;
  }
  .icono-ej {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 2rem;
    height: 2rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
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
  .claves {
    display: flex;
    flex-direction: column;
  }
  .explorador > :global(.panel) {
    margin-bottom: 0;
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
