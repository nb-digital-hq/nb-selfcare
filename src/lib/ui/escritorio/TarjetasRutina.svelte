<!--
  @component
  Las rutinas guardadas como tarjetas que se entienden de un vistazo (qué días, cuánto dura
  y cómo es el primer ejercicio) y se empiezan desde aquí. Debajo, listas para añadir.
-->
<script lang="ts">
  import type { Bloque } from '#lib/bindings/Bloque.ts';
  import { type Rutina, rutinaBorrar } from '#lib/core/ipc/escritorio.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { baseDeEjercicio } from '#lib/core/sesiones/ejercicios.ts';
  import {
    CLAVES_PLANTILLA,
    type ClavePlantilla,
    PLANTILLAS
  } from '#lib/core/sesiones/plantillas.ts';
  import { diaQueToca, diasDe, pasosDeRutina, type PasoRutina } from '#lib/core/sesiones/rutina.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import FiguraViva from '#lib/ui/experiencias/FiguraViva.svelte';
  import RutinaGuiada from '#lib/ui/experiencias/RutinaGuiada.svelte';
  import Icon from '#lib/ui/Icon.svelte';

  let {
    rutinas,
    oneditar,
    onanadir,
    ocupado
  }: {
    rutinas: readonly Rutina[];
    oneditar: (r: Rutina) => void;
    onanadir: (nombre: string, bloques: readonly Bloque[]) => void;
    ocupado: boolean;
  } = $props();

  const SEMANA = [1, 2, 3, 4, 5, 6, 7] as const;
  const nombreDia = (d: number) => textos.dias[String(d - 1) as keyof typeof textos.dias];
  /** 1 = lunes … 7 = domingo. */
  const hoy = $derived.by(() => {
    void cambios.version;
    return new Date().getDay() || 7;
  });
  let encima = $state<string | null>(null);
  let sesion = $state<{ titulo: string; pasos: PasoRutina[] } | null>(null);
  /** Una lista que ya se añadió con su nombre no se vuelve a ofrecer. */
  const porAnadir = $derived(
    CLAVES_PLANTILLA.filter((k) => !rutinas.some((r) => r.nombre === x.plantillas.n[k].titulo))
  );
  const retrato = (ids: readonly string[]) =>
    ids.map(baseDeEjercicio).find((b) => b !== null) ?? null;
</script>

{#snippet dibujo(ids: readonly string[], clave: string)}
  {@const base = retrato(ids)}
  <span class="dibujo" aria-hidden="true">
    {#if base}<FiguraViva {base} viva={encima === clave} />{:else}<Icon
        nombre="pesa"
        tamano={40}
      />{/if}
  </span>
{/snippet}
{#snippet semana(dias: readonly number[])}
  <span class="semana" role="img" aria-label={dias.map(nombreDia).join(', ')}>
    {#each SEMANA as d (d)}<span class:toca={dias.includes(d)}
        >{nombreDia(d).charAt(0).toUpperCase()}</span
      >{/each}
  </span>
{/snippet}

{#if rutinas.length}
  <div class="rejilla">
    {#each rutinas as r (r.id)}
      {@const dias = diasDe(r.bloques)}
      {@const dia = diaQueToca(dias, hoy) ?? 1}
      {@const delDia = r.bloques.filter((b) => b.bloque.dia === dia)}
      <article
        class="tarjeta"
        onpointerenter={() => (encima = `r${r.id}`)}
        onpointerleave={() => (encima = null)}
      >
        {@render dibujo(
          delDia.map((b) => b.bloque.ejercicio),
          `r${r.id}`
        )}
        <div class="datos">
          <h3>{r.nombre}</h3>
          <p class="cifras tabular">
            {nombreDia(dia)} · {x.movimiento.ejercicios(delDia.length)} · {x.movimiento.aprox(
              r.analisis.minutosPorDia[dia - 1] ?? 0
            )}
          </p>
          {@render semana(dias)}
          <p class="lista">{delDia.map((b) => b.nombre).join(' · ')}</p>
        </div>
        <div class="pie">
          <Boton
            variante="primario"
            disabled={delDia.length === 0}
            onclick={() =>
              (sesion = {
                titulo: `${r.nombre} · ${nombreDia(dia)}`,
                pasos: pasosDeRutina(r.bloques, dia)
              })}>{x.plantillas.empezar}</Boton
          >
          <Boton class="enlace-rutina" icono="editar" onclick={() => oneditar(r)}
            >{textos.comun.editar}</Boton
          >
          <span class="hueco"></span>
          <BotonEliminar eliminar={() => rutinaBorrar(r.id)} />
        </div>
      </article>
    {/each}
  </div>
{:else}
  <p class="ayuda">{t.rutinas.ningunaGuardada}</p>
{/if}

{#if porAnadir.length}
  <h2 class="titulo-listas">{x.plantillas.listas}</h2>
  <p class="ayuda">{x.plantillas.listasSub}</p>
  <div class="rejilla">
    {#each porAnadir as k (k)}
      {@const lista = PLANTILLAS[k as ClavePlantilla] as readonly Bloque[]}
      <article
        class="tarjeta"
        onpointerenter={() => (encima = k)}
        onpointerleave={() => (encima = null)}
      >
        {@render dibujo(
          lista.map((b) => b.ejercicio),
          k
        )}
        <div class="datos">
          <h3>{x.plantillas.n[k].titulo}</h3>
          <p class="cifras">{x.plantillas.n[k].texto}</p>
          {@render semana([...new Set(lista.map((b) => b.dia))])}
        </div>
        <div class="pie">
          <Boton
            icono="mas"
            disabled={ocupado}
            onclick={() => onanadir(x.plantillas.n[k].titulo, lista)}>{x.plantillas.anadir}</Boton
          >
        </div>
      </article>
    {/each}
  </div>
{/if}

{#if sesion}<RutinaGuiada
    titulo={sesion.titulo}
    pasos={sesion.pasos}
    oncerrar={() => (sesion = null)}
  />{/if}

<style>
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 23rem), 1fr));
    gap: var(--sc-espacio-3);
  }
  .tarjeta {
    display: grid;
    grid-template-columns: 7rem minmax(0, 1fr);
    grid-template-rows: 1fr auto;
    gap: var(--sc-espacio-3) var(--sc-espacio-4);
    padding: var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }
  .dibujo {
    display: grid;
    place-items: center;
    align-self: start;
    aspect-ratio: 1;
    padding: var(--sc-espacio-2);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
  }
  .datos {
    min-width: 0;
  }
  h3,
  .datos p {
    margin: 0 0 var(--sc-espacio-2);
  }
  h3 {
    font-size: var(--sc-texto-lg);
  }
  .cifras,
  .lista {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .datos .lista {
    margin: var(--sc-espacio-3) 0 0;
  }
  .semana {
    display: flex;
    gap: var(--sc-espacio-1);
  }
  .semana span {
    display: grid;
    place-items: center;
    width: 1.6rem;
    height: 1.6rem;
    border-radius: var(--sc-radio-pleno);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-weight: 650;
  }
  .semana .toca {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .pie {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .hueco {
    flex: 1;
  }
  .titulo-listas {
    margin-top: var(--sc-espacio-6);
  }
</style>
