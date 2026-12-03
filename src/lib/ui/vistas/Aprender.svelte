<script lang="ts">
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import MapaCorporal from '#lib/ui/escritorio/MapaCorporal.svelte';

  let vista = $state(estadoVistas.pestanas['aprender'] ?? 'cuerpo');
  $effect(() => estadoVistas.recordarPestana('aprender', vista));
  let zona = $state<ipc.Zona>('espalda');
  const recomendados = new Recurso<ipc.Ejercicio[]>();
  $effect(() => {
    const z = zona;
    void recomendados.cargar(() =>
      ipc.ejercicios({ consulta: null, zona: z, nivel: 'beginner', soloCasa: true })
    );
  });
  const nombres = $derived(t.zonas as Record<ipc.Zona, string>);
  const guia = $derived(t.aprender.guias[zona]);
</script>

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.aprender}</h1>
  </div>
</div>
<Secciones
  clave="aprender"
  etiqueta={textos.nav.aprender}
  bind:actual={vista}
  opciones={[
    { id: 'cuerpo', titulo: t.aprender.cuerpo },
    { id: 'comida', titulo: t.aprender.comida }
  ]}
/>

{#if vista === 'cuerpo'}
  <div class="explorador">
    <section class="panel mapa">
      <p class="ayuda">{t.aprender.toca}</p>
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
        reintentar={() => (zona = zona)}
      />
      <ul class="ejercicios">
        {#each (recomendados.datos ?? []).slice(0, 6) as e (e.id)}<li>
            <span class="icono-ej" aria-hidden="true"><Icon nombre="pesa" tamano={16} /></span
            >{e.nombre}
          </li>{/each}
      </ul>
      <a class="enlace-discreto" href="/rutinas"
        >{t.aprender.armaRutina}<Icon nombre="derecha" tamano={16} /></a
      >
    </section>
  </div>
{:else}
  <div class="fichas">
    {#each t.aprender.fichas as f (f.titulo)}
      <article class="ficha tarjeta-dato">
        <h2>{f.titulo}</h2>
        <p>{f.texto}</p>
        <p class="mito"><strong>{t.aprender.mito}</strong> {f.mito}</p>
      </article>
    {/each}
  </div>
{/if}
<p class="ayuda">{t.comun.noEsDiagnostico}</p>

<style>
  .explorador {
    display: grid;
    grid-template-columns: minmax(16rem, 1fr) minmax(0, 1.6fr);
    gap: var(--sc-espacio-5);
    align-items: start;
  }
  .mapa {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .claves,
  .ejercicios {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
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
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 13rem), 1fr));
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
  .fichas {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr));
    gap: var(--sc-espacio-3);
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
</style>
