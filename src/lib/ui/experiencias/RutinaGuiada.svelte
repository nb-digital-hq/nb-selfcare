<!--
  @component
  «Empezar rutina»: un día de una rutina de principio a fin. Las series por repeticiones
  esperan a que digas «Hecha»; las que se sostienen y los descansos cuentan solos. Al
  terminar se anota como entrenamiento con el tiempo real.
-->
<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { cuerpoEntrenar } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { baseDe, baseDeEjercicio } from '#lib/core/sesiones/ejercicios.ts';
  import { deApoyos, entreApoyos } from '#lib/core/sesiones/figura.ts';
  import { vaiven } from '#lib/core/sesiones/pausas.ts';
  import { menosMovimiento, RelojDeSesion } from '#lib/core/sesiones/reloj.svelte.ts';
  import type { PasoRutina } from '#lib/core/sesiones/rutina.ts';
  import { reloj } from '#lib/core/sesiones/secuencia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as e } from '#lib/i18n/escritorio/index.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import MapaCorporal from '#lib/ui/escritorio/MapaCorporal.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import type { Intensidad } from '#lib/bindings/index.ts';
  import Figura from './Figura.svelte';
  import PantallaSesion from './PantallaSesion.svelte';
  import SesionHecha from './SesionHecha.svelte';

  let {
    titulo,
    pasos,
    oncerrar
  }: { titulo: string; pasos: readonly PasoRutina[]; oncerrar: () => void } = $props();

  const acciones = new Acciones();
  const quieta = menosMovimiento();
  let indice = $state(0);
  let hecha = $state(false);
  let intensidad = $state<Intensidad>('moderada');
  /** Segundos de reloj de toda la rutina: las pausas no cuentan. */
  let activos = $state(0);
  const paso = $derived(pasos[indice]);
  const siguiente = $derived(pasos.slice(indice + 1).find((p) => p.tipo === 'serie'));
  const cuentaSola = $derived(paso?.tipo === 'descanso' || !!paso?.porTiempo);
  const limite = $derived(
    paso?.tipo === 'descanso' ? paso.segundos : paso?.porTiempo ? paso.cantidad : 3600
  );
  const tiempo = new RelojDeSesion(
    () => limite,
    () => avanzar(1)
  );
  const minutos = $derived(Math.max(1, Math.round(activos / 60)));
  const base = $derived(paso?.tipo === 'serie' ? baseDeEjercicio(paso.ejercicio) : null);

  onMount(() => tiempo.empezar());
  onDestroy(() => tiempo.pausar());

  function avanzar(s: -1 | 1) {
    if (hecha) return;
    activos += tiempo.hechos;
    tiempo.pausar();
    if (indice + s >= pasos.length) {
      hecha = true;
      return;
    }
    indice = Math.max(0, indice + s);
    tiempo.empezar();
  }
  const guardar = () =>
    acciones.hacer(async () => {
      await cuerpoEntrenar('calistenia', intensidad, minutos);
      oncerrar();
    });
</script>

<PantallaSesion
  {titulo}
  avance={hecha ? null : indice / Math.max(1, pasos.length)}
  izquierda={t.sesion.pasoDe(indice + 1, pasos.length)}
  derecha={reloj(activos + tiempo.transcurrido)}
  {oncerrar}
  onespacio={() => (hecha ? undefined : cuentaSola ? tiempo.alternar() : avanzar(1))}
  onflecha={avanzar}
>
  {#if hecha}
    <SesionHecha
      resumen={`${titulo} · ${t.sesion.minutos(String(minutos))}`}
      nota={t.movimiento.comoFue}
    />
    <Segmentado
      etiqueta={textos.ui.intensidad}
      valor={intensidad}
      opciones={(['suave', 'moderada', 'intensa'] as const).map((v) => ({
        valor: v,
        etiqueta: textos.intensidades[v]
      }))}
      onchange={(v) => (intensidad = v)}
    />
  {:else if paso?.tipo === 'serie'}
    <div class="visual">
      {#if base}
        {@const b = baseDe(base)}
        {@const v = quieta ? 1 : vaiven(b, tiempo.transcurrido)}
        <Figura a={deApoyos(entreApoyos(b.vuelta, b.ida, v), b)} objeto={b.objeto} />
      {:else}
        <div class="mapa">
          <MapaCorporal
            etiqueta={e.rutinas.mapa}
            nombres={e.zonas}
            intensidad={Object.fromEntries(paso.zonas.map((z) => [z, 1]))}
          />
        </div>
      {/if}
    </div>
    <p class="nombre" aria-live="polite">{paso.nombre}</p>
    <p class="cuenta tabular">
      {paso.porTiempo
        ? Math.max(0, Math.ceil(limite - tiempo.transcurrido))
        : t.movimiento.repeticiones(paso.cantidad)}
    </p>
    <p class="apoyo">{t.movimiento.serie(paso.serie, paso.series)}</p>
  {:else if paso}
    <p class="nombre" aria-live="polite">{t.movimiento.descanso}</p>
    <p class="cuenta tabular">{Math.max(0, Math.ceil(limite - tiempo.transcurrido))}</p>
    <p class="apoyo">{siguiente ? t.sesion.luego(siguiente.nombre) : ''}</p>
  {/if}
  {#snippet mandos()}
    {#if hecha}
      <Boton variante="primario" disabled={acciones.ocupado} onclick={() => void guardar()}
        >{t.movimiento.anotar}</Boton
      >
      <Boton onclick={oncerrar}>{t.movimiento.sinAnotar}</Boton>
    {:else}
      <Boton
        icono="izquierda"
        aria-label={t.movimiento.anterior}
        title={t.movimiento.anterior}
        disabled={indice === 0}
        onclick={() => avanzar(-1)}
      />
      {#if cuentaSola}
        <Boton variante="primario" onclick={() => tiempo.alternar()}
          >{tiempo.corriendo ? t.sesion.pausar : t.sesion.seguir}</Boton
        >
      {:else}
        <Boton variante="primario" icono="comprobado" onclick={() => avanzar(1)}
          >{t.movimiento.listo}</Boton
        >
      {/if}
      <Boton
        icono="derecha"
        aria-label={t.movimiento.siguiente}
        title={t.movimiento.siguiente}
        onclick={() => avanzar(1)}
      />
    {/if}
  {/snippet}
</PantallaSesion>

<style>
  .visual {
    display: grid;
    place-items: center;
    flex: 1 1 auto;
    width: min(100%, 44rem);
    min-height: 0;
  }
  .mapa {
    height: 100%;
    min-height: 0;
    overflow: hidden;
  }
  p {
    margin: 0;
  }
  .nombre {
    max-width: 40ch;
    font-size: clamp(1.25rem, 3.4vh, 2.25rem);
    font-weight: 700;
    text-wrap: balance;
  }
  .cuenta {
    color: var(--m3c-primary);
    font-size: clamp(2rem, 7vh, 4rem);
    font-weight: 700;
    line-height: 1.1;
  }
  .apoyo {
    color: var(--m3c-on-surface-variant);
  }
</style>
