<!--
  @component
  Movimiento: pausas cortas con la figura haciéndolas, el suelo pélvico si la persona lo
  usa, y las rutinas propias listas para seguir paso a paso.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { goto } from '$app/navigation';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { rutinas, type Rutina } from '#lib/core/ipc/escritorio.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { resumen } from '#lib/core/resumen.svelte.ts';
  import { deFrente } from '#lib/core/sesiones/figura.ts';
  import { type ClavePausa, movimientoDe, PAUSAS } from '#lib/core/sesiones/pausas.ts';
  import { nivelSugerido } from '#lib/core/sesiones/pelvico.ts';
  import { diaQueToca, diasDe, pasosDeRutina, type PasoRutina } from '#lib/core/sesiones/rutina.ts';
  import { reloj, totalDe } from '#lib/core/sesiones/secuencia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Figura from '#lib/ui/experiencias/Figura.svelte';
  import PausaGuiada from '#lib/ui/experiencias/PausaGuiada.svelte';
  import PelvicoGuiado from '#lib/ui/experiencias/PelvicoGuiado.svelte';
  import RutinaGuiada from '#lib/ui/experiencias/RutinaGuiada.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';

  /** El movimiento que mejor representa a cada pausa en su tarjeta. */
  const RETRATO: Record<ClavePausa, Parameters<typeof movimientoDe>[0]> = {
    neck_shoulders: 'neckTiltRight',
    back: 'sideBendRight',
    wrists: 'wristExtensionRight',
    hips_legs: 'quadStretchRight',
    eyes: 'palming'
  };
  const claves = Object.keys(PAUSAS) as ClavePausa[];

  const mias = new Recurso<Rutina[]>();
  const cuidado = new Recurso<ipc.ResumenCuidado>();
  const pelvico = $derived((resumen.datos?.perfil?.modulos ?? []).includes('pelvic_floor'));
  let pausa = $state<ClavePausa | null>(null);
  let suelo = $state<{ nivel: number | null } | null>(null);
  let rutina = $state<{ titulo: string; pasos: PasoRutina[] } | null>(null);
  let elegidos = $state<Record<number, number>>({});

  $effect(() => {
    void cambios.version;
    void mias.cargar(rutinas);
    if (pelvico) void cuidado.cargar(ipc.cuidadoResumen);
  });
  onDestroy(() => {
    mias.cancelar();
    cuidado.cancelar();
  });
  /** 1 = lunes … 7 = domingo. */
  const hoy = $derived.by(() => {
    void cambios.version;
    return new Date().getDay() || 7;
  });
  const nombreDia = (d: number) => textos.dias[String(d - 1) as keyof typeof textos.dias];
  const nivel = $derived(cuidado.datos?.sesiones.nivelPelvico ?? 1);
  const enNivel = $derived(cuidado.datos?.sesiones.sesionesEnNivel ?? 0);
  const subir = $derived(nivelSugerido(nivel, enNivel));
</script>

<div class="cabecera-vista">
  <div>
    <h1>{t.movimiento.titulo}</h1>
    <p class="subtitulo">{t.movimiento.sub}</p>
  </div>
</div>

<section class="panel" aria-labelledby="titulo-mis-rutinas">
  <h2 id="titulo-mis-rutinas">{t.movimiento.tusRutinas}</h2>
  <EstadoCarga
    cargando={mias.cargando && !mias.datos}
    fallo={mias.fallo}
    reintentar={() => void mias.cargar(rutinas)}
  />
  {#if mias.datos}
    <div class="rutinas">
      {#each mias.datos.filter((r) => r.bloques.length > 0) as r (r.id)}
        {@const dias = diasDe(r.bloques)}
        {@const dia = elegidos[r.id] ?? diaQueToca(dias, hoy) ?? 1}
        {@const delDia = r.bloques.filter((b) => b.bloque.dia === dia)}
        <article class="rutina">
          <div class="rutina-cabeza">
            <h3>{r.nombre}</h3>
            <span class="detalle"
              >{t.movimiento.ejercicios(delDia.length)} · {t.movimiento.aprox(
                r.analisis.minutosPorDia[dia - 1] ?? 0
              )}</span
            >
          </div>
          {#if dias.length > 1}
            <Segmentado
              etiqueta={t.movimiento.dia}
              valor={dia}
              opciones={dias.map((d) => ({ valor: d, etiqueta: nombreDia(d) }))}
              onchange={(d) => (elegidos[r.id] = d)}
            />
          {/if}
          <p class="ayuda lista">{delDia.map((b) => b.nombre).join(' · ')}</p>
          <div class="acciones">
            <Boton
              variante="primario"
              onclick={() =>
                (rutina = {
                  titulo: `${r.nombre} · ${nombreDia(dia)}`,
                  pasos: pasosDeRutina(r.bloques, dia)
                })}>{t.movimiento.empezarRutina}</Boton
            >
            <Boton variante="texto" onclick={() => void goto('/cuerpo?vista=rutinas')}
              >{t.movimiento.editar}</Boton
            >
          </div>
        </article>
      {:else}
        <div class="sin-rutinas">
          <EstadoVacio titulo={t.movimiento.crear} texto={t.movimiento.sinRutinas} icono="pesa" />
          <Boton icono="mas" onclick={() => void goto('/cuerpo?vista=rutinas')}
            >{t.movimiento.crear}</Boton
          >
        </div>
      {/each}
    </div>
  {/if}
</section>

<section class="panel" aria-labelledby="titulo-pausas-cortas">
  <h2 id="titulo-pausas-cortas">{t.movimiento.pausas}</h2>
  <div class="tarjetas">
    {#each claves as clave (clave)}
      {@const mov = movimientoDe(RETRATO[clave])}
      <Boton class="tarjeta" onclick={() => (pausa = clave)}>
        <span class="retrato"><Figura a={deFrente(mov.ida)} sentada={!!mov.ida.sentada} /></span>
        <strong>{t.rutinas[clave]}</strong>
        <small class="tabular"
          >{t.movimiento.movimientos(PAUSAS[clave].length)} · {reloj(totalDe(PAUSAS[clave]))}</small
        >
      </Boton>
    {/each}
  </div>
</section>

{#if pelvico}
  <section class="panel" aria-labelledby="titulo-pelvico">
    <h2 id="titulo-pelvico">{t.pelvico.titulo}</h2>
    <p class="ayuda">
      {subir === null ? t.pelvico.pista : t.pelvico.subir(enNivel, nivel, subir)}
    </p>
    <div class="acciones">
      {#each [1, 2, 3, 4, 5] as n (n)}
        <Boton
          variante={n === (subir ?? nivel) ? 'primario' : 'contorno'}
          onclick={() => (suelo = { nivel: n })}>{t.pelvico.nivel(n)}</Boton
        >
      {/each}
      <Boton onclick={() => (suelo = { nivel: null })}>{t.pelvico.soloRelajar}</Boton>
    </div>
  </section>
{/if}

{#if pausa}<PausaGuiada {pausa} oncerrar={() => (pausa = null)} />{/if}
{#if suelo}<PelvicoGuiado nivel={suelo.nivel} oncerrar={() => (suelo = null)} />{/if}
{#if rutina}<RutinaGuiada
    titulo={rutina.titulo}
    pasos={rutina.pasos}
    oncerrar={() => (rutina = null)}
  />{/if}

<style>
  .tarjetas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
    gap: var(--sc-espacio-3);
  }
  .tarjetas :global(.tarjeta) {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sc-espacio-1);
    height: auto;
    padding: var(--sc-espacio-3);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    white-space: normal;
  }
  .retrato {
    width: 100%;
    max-width: 9rem;
    aspect-ratio: 1;
  }
  small,
  .detalle {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
    font-weight: 400;
  }
  .rutinas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
    gap: var(--sc-espacio-3);
  }
  .rutina {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }
  .rutina h3 {
    margin: 0;
    font-size: var(--sc-texto-lg);
  }
  .lista {
    flex: 1;
    margin: 0;
  }
  .sin-rutinas {
    display: flex;
    grid-column: 1 / -1;
    flex-direction: column;
    align-items: center;
  }
</style>
