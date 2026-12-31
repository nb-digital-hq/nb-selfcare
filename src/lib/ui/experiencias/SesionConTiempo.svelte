<!--
  @component
  Una sesión que avanza sola: pausas activas, descanso visual y suelo pélvico. Se guarda
  al terminar, o al salir antes si duró lo suficiente (el motor descarta lo de menos de
  veinte segundos).
-->
<script lang="ts" generics="T extends string">
  import { onDestroy, onMount } from 'svelte';
  import type { Snippet } from 'svelte';
  import {
    inicioDe,
    type Momento,
    momentoDe,
    type Paso,
    reloj,
    totalDe
  } from '#lib/core/sesiones/secuencia.ts';
  import { RelojDeSesion } from '#lib/core/sesiones/reloj.svelte.ts';
  import { sesionCompletar } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import PantallaSesion from './PantallaSesion.svelte';
  import SesionHecha from './SesionHecha.svelte';

  interface Props {
    titulo: string;
    tipo: 'active_break' | 'pelvic_floor';
    variante: string;
    pasos: readonly Paso<T>[];
    rotulo: (i: T) => string;
    pista?: string;
    escena: Snippet<[Momento<T>, number]>;
    oncerrar: () => void;
  }
  let { titulo, tipo, variante, pasos, rotulo, pista = '', escena, oncerrar }: Props = $props();

  const acciones = new Acciones();
  let hecha = $state(false);
  let hechos = $state(0);
  /** Por debajo de esto el motor no anota la sesión. */
  const MINIMO = 20;
  const total = $derived(totalDe(pasos));
  const tiempo = new RelojDeSesion(
    () => total,
    () => {
      hecha = true;
      hechos = Math.round(tiempo.hechos);
      if (hechos >= MINIMO) void guardar(hechos);
    }
  );
  const m = $derived(momentoDe(pasos, tiempo.transcurrido));
  const siguiente = $derived(pasos[m.indice + 1]);
  const enPaso = $derived(tiempo.transcurrido - inicioDe(pasos, m.indice));

  const guardar = (segundos: number) =>
    acciones.hacer(() => sesionCompletar(tipo, variante, Math.round(segundos)), false);
  onMount(() => tiempo.empezar());
  onDestroy(() => tiempo.pausar());

  async function salir() {
    tiempo.pausar();
    if (!hecha && tiempo.hechos >= MINIMO) await guardar(tiempo.hechos);
    oncerrar();
  }
  const saltar = (s: -1 | 1) => {
    if (hecha) return;
    if (s === 1 && m.indice === pasos.length - 1) return;
    // Hacia atrás, primero al principio del paso en curso, como en un reproductor.
    tiempo.ir(inicioDe(pasos, s === 1 ? m.indice + 1 : enPaso > 2 ? m.indice : m.indice - 1));
  };
</script>

<PantallaSesion
  {titulo}
  avance={hecha ? null : m.avance}
  izquierda={t.sesion.pasoDe(m.indice + 1, pasos.length)}
  derecha={t.sesion.restantes(reloj(m.quedan))}
  oncerrar={() => void salir()}
  onespacio={() => !hecha && tiempo.alternar()}
  onflecha={saltar}
>
  {#if hecha}
    <SesionHecha
      resumen={`${titulo} · ${reloj(hechos)}`}
      nota={hechos >= MINIMO ? t.sesion.guardada : t.sesion.corta}
    />
  {:else}
    <div class="visual">{@render escena(m, enPaso)}</div>
    <p class="indicacion" aria-live="polite">{rotulo(m.paso.indicacion)}</p>
    <p class="cuenta tabular" aria-hidden="true">{m.quedanPaso}</p>
    <p class="apoyo">{siguiente ? t.sesion.luego(rotulo(siguiente.indicacion)) : '\u00a0'}</p>
    {#if pista}<p class="apoyo pista">{pista}</p>{/if}
  {/if}
  {#snippet mandos()}
    {#if hecha}
      <Boton variante="primario" onclick={oncerrar}>{t.sesion.volver}</Boton>
      <Boton
        onclick={() => {
          hecha = false;
          tiempo.empezar();
        }}>{t.sesion.otraVez}</Boton
      >
    {:else}
      <Boton
        icono="izquierda"
        aria-label={t.movimiento.anterior}
        title={t.movimiento.anterior}
        onclick={() => saltar(-1)}
      />
      <Boton variante="primario" onclick={() => tiempo.alternar()}
        >{tiempo.corriendo ? t.sesion.pausar : t.sesion.seguir}</Boton
      >
      <Boton
        icono="derecha"
        aria-label={t.movimiento.siguiente}
        title={t.movimiento.siguiente}
        onclick={() => saltar(1)}
      />
    {/if}
  {/snippet}
</PantallaSesion>

<style>
  .visual {
    position: relative;
    display: grid;
    place-items: center;
    flex: 1 1 auto;
    width: min(100%, 44rem);
    min-height: 0;
  }
  p {
    margin: 0;
  }
  .indicacion {
    max-width: 40ch;
    font-size: clamp(1.25rem, 3.2vh, 2rem);
    font-weight: 700;
    text-wrap: balance;
  }
  .cuenta {
    color: var(--m3c-primary);
    font-size: clamp(2.5rem, 8vh, 4.5rem);
    font-weight: 700;
    line-height: 1;
  }
  .apoyo {
    color: var(--m3c-on-surface-variant);
  }
  .pista {
    max-width: 60ch;
  }
</style>
