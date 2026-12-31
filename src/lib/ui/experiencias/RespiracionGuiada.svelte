<!--
  @component
  La respiración a pantalla completa: el paisaje se abre al inhalar y se recoge al
  exhalar, y el sonido va con él. Se guarda al terminar, o al salir si duró lo suficiente.
-->
<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { sesionCompletar } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import type { GustosDeCalma } from '#lib/core/sesiones/calma.svelte.ts';
  import { menosMovimiento, RelojDeSesion } from '#lib/core/sesiones/reloj.svelte.ts';
  import {
    ciclosDe,
    pasosDeRespiracion,
    patronDe,
    pulmon,
    segundosDeCiclo
  } from '#lib/core/sesiones/respiracion.ts';
  import { momentoDe, reloj, totalDe } from '#lib/core/sesiones/secuencia.ts';
  import { SonidoDeCalma } from '#lib/core/sesiones/sonido.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Paisaje from './Paisaje.svelte';
  import PantallaSesion from './PantallaSesion.svelte';
  import SesionHecha from './SesionHecha.svelte';

  let { gustos, oncerrar }: { gustos: GustosDeCalma; oncerrar: () => void } = $props();

  const acciones = new Acciones();
  const sonido = new SonidoDeCalma();
  const quieto = menosMovimiento();
  let hecha = $state(false);
  const patron = $derived(patronDe(gustos.patron));
  const pasos = $derived(pasosDeRespiracion(patron, gustos.minutos));
  const total = $derived(totalDe(pasos));
  const ciclos = $derived(ciclosDe(patron, gustos.minutos));
  const tiempo = new RelojDeSesion(
    () => total,
    () => {
      hecha = true;
      sonido.parar();
      void guardar(total);
    }
  );
  const m = $derived(momentoDe(pasos, tiempo.transcurrido));
  const aire = $derived(hecha ? 0.5 : pulmon(m.paso.indicacion, m.avancePaso));
  const ciclo = $derived(
    Math.min(ciclos, Math.floor(tiempo.transcurrido / segundosDeCiclo(patron)) + 1)
  );

  const guardar = (s: number) =>
    acciones.hacer(() => sesionCompletar('breathing', patron.clave, Math.round(s)), false);
  async function sonar() {
    if (!(await sonido.empezar(gustos.sonido, gustos.volumen)))
      notificar.informacion(t.calma.sinSonido);
  }
  function empezar() {
    hecha = false;
    tiempo.empezar();
    void sonar();
  }
  onMount(empezar);
  onDestroy(() => {
    tiempo.pausar();
    sonido.parar();
  });
  // Cuatro veces por segundo bastan: el propio audio suaviza entre un valor y el siguiente.
  const cuarto = $derived(Math.floor(tiempo.transcurrido * 4));
  $effect(() => {
    void cuarto;
    sonido.respirar(aire);
  });
  function alternar() {
    if (hecha) return;
    tiempo.alternar();
    if (tiempo.corriendo) sonido.seguir();
    else sonido.pausar();
  }
  async function salir() {
    tiempo.pausar();
    sonido.parar();
    if (!hecha && tiempo.transcurrido >= 20) await guardar(tiempo.transcurrido);
    oncerrar();
  }
</script>

<PantallaSesion
  titulo={t.respiracion.patrones[patron.clave].nombre}
  avance={hecha ? null : m.avance}
  izquierda={t.respiracion.de(ciclo, ciclos)}
  derecha={t.sesion.restantes(reloj(m.quedan))}
  serena={tiempo.corriendo}
  oncerrar={() => void salir()}
  onespacio={alternar}
>
  {#snippet fondo()}<Paisaje
      clave={gustos.paisaje}
      {aire}
      tiempo={tiempo.transcurrido}
      {quieto}
    />{/snippet}
  {#if hecha}
    <SesionHecha resumen={t.respiracion.resumen(ciclos, reloj(total))} />
  {:else}
    <div class="aro">
      <span class="aire" style:transform={`scale(${quieto ? 0.8 : 0.45 + aire * 0.55})`}></span>
      <div class="centro">
        <p class="fase" aria-live="polite">{t.respiracion[m.paso.indicacion]}</p>
        <p class="cuenta tabular" aria-hidden="true">{m.quedanPaso}</p>
      </div>
    </div>
  {/if}
  {#snippet mandos()}
    {#if hecha}
      <Boton onclick={oncerrar}>{t.sesion.volver}</Boton>
      <Boton onclick={empezar}>{t.sesion.otraVez}</Boton>
    {:else}
      <Boton onclick={alternar}>{tiempo.corriendo ? t.sesion.pausar : t.sesion.seguir}</Boton>
    {/if}
  {/snippet}
</PantallaSesion>

<style>
  .aro {
    position: relative;
    display: grid;
    place-items: center;
    width: min(46vh, 70vw);
    aspect-ratio: 1;
  }
  .aire {
    position: absolute;
    inset: 0;
    border: 2px solid var(--sc-escena-linea);
    border-radius: 50%;
    background: var(--sc-escena-pista);
    will-change: transform;
  }
  .centro {
    position: relative;
    text-shadow: 0 1px 10px var(--sc-escena-sombra);
  }
  p {
    margin: 0;
  }
  .fase {
    font-size: clamp(1.75rem, 5vh, 3rem);
    font-weight: 700;
  }
  .cuenta {
    font-size: clamp(1.5rem, 4vh, 2.25rem);
    font-weight: 600;
  }
</style>
