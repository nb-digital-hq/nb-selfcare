<!--
  @component
  La Sala de calma: el paisaje vivo a la izquierda, tal como se verá, y a su lado el ritmo,
  la duración, el lugar y el sonido. Lo elegido se recuerda en este equipo.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { calma } from '#lib/core/sesiones/calma.svelte.ts';
  import { PAISAJES } from '#lib/core/sesiones/paisajes.ts';
  import { menosMovimiento } from '#lib/core/sesiones/reloj.svelte.ts';
  import {
    MINUTOS,
    PATRONES,
    patronDe,
    pulmon,
    ritmoDe,
    segundosDeCiclo
  } from '#lib/core/sesiones/respiracion.ts';
  import { momentoDe } from '#lib/core/sesiones/secuencia.ts';
  import { SONIDOS } from '#lib/core/sesiones/sonido.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Paisaje from '#lib/ui/experiencias/Paisaje.svelte';
  import RespiracionGuiada from '#lib/ui/experiencias/RespiracionGuiada.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';

  let respirando = $state(false);
  let segundos = $state(0);
  const quieto = menosMovimiento();
  const g = $derived(calma.gustos);
  const patron = $derived(patronDe(g.patron));
  const m = $derived(momentoDe(patron.fases, segundos % segundosDeCiclo(patron)));
  const aire = $derived(pulmon(m.paso.indicacion, m.avancePaso));

  onMount(() => {
    if (quieto) return;
    let cuadro = 0;
    let previo = 0;
    const latir = (ahora: number) => {
      // Treinta por segundo: es un adorno, y con la sesión abierta no hace falta ninguno.
      if (ahora - previo >= 32 && !respirando && !document.hidden) {
        segundos += Math.min(0.1, (ahora - previo) / 1000);
        previo = ahora;
      } else if (respirando || document.hidden) previo = ahora;
      cuadro = requestAnimationFrame(latir);
    };
    cuadro = requestAnimationFrame(latir);
    return () => cancelAnimationFrame(cuadro);
  });
</script>

<div class="cabecera-vista">
  <div>
    <h1>{t.calma.titulo}</h1>
    <p class="subtitulo">{t.calma.sub}</p>
  </div>
</div>

<div class="sala">
  <div class="ventana">
    <Paisaje clave={g.paisaje} {aire} tiempo={segundos} {quieto} />
    <div class="encima">
      <strong>{t.respiracion.patrones[patron.clave].nombre}</strong>
      <span class="tabular">{ritmoDe(patron)}</span>
      <Boton variante="texto" class="respirar" onclick={() => (respirando = true)}
        >{t.calma.empezar}</Boton
      >
    </div>
  </div>

  <section class="panel mandos" aria-label={t.calma.titulo}>
    <div>
      <h2>{t.calma.ritmo}</h2>
      <div class="ritmos" role="group" aria-label={t.calma.ritmo}>
        {#each PATRONES as p (p.clave)}
          <Boton
            class={g.patron === p.clave ? 'ritmo activo' : 'ritmo'}
            aria-pressed={g.patron === p.clave}
            onclick={() => calma.poner({ patron: p.clave })}
          >
            <span class="nombre"
              ><strong>{t.respiracion.patrones[p.clave].nombre}</strong><span class="tabular"
                >{ritmoDe(p)}</span
              ></span
            >
            <small>{t.respiracion.patrones[p.clave].pista}</small>
          </Boton>
        {/each}
      </div>
    </div>
    <div class="grupo">
      <span class="rotulo">{t.calma.duracion}</span>
      <Segmentado
        etiqueta={t.calma.duracion}
        valor={g.minutos}
        opciones={MINUTOS.map((v) => ({ valor: v, etiqueta: t.sesion.minutos(String(v)) }))}
        onchange={(minutos) => calma.poner({ minutos })}
      />
    </div>
    <div class="grupo">
      <span class="rotulo">{t.calma.paisaje}</span>
      <Segmentado
        etiqueta={t.calma.paisaje}
        valor={g.paisaje}
        opciones={PAISAJES.map((v) => ({ valor: v, etiqueta: t.calma.paisajes[v] }))}
        onchange={(paisaje) => calma.poner({ paisaje })}
      />
    </div>
    <div class="grupo">
      <span class="rotulo">{t.calma.sonido}</span>
      <Segmentado
        etiqueta={t.calma.sonido}
        valor={g.sonido}
        opciones={SONIDOS.map((v) => ({ valor: v, etiqueta: t.calma.sonidos[v] }))}
        onchange={(sonido) => calma.poner({ sonido })}
      />
    </div>
    {#if g.sonido !== 'ninguno'}
      <label class="grupo"
        ><span class="rotulo">{t.calma.volumen}</span><input
          type="range"
          min="0"
          max="1"
          step="0.05"
          value={g.volumen}
          oninput={(e) => calma.poner({ volumen: Number(e.currentTarget.value) })}
        /></label
      >
    {/if}
    <p class="ayuda">{t.calma.nota}</p>
  </section>
</div>

{#if respirando}<RespiracionGuiada gustos={g} oncerrar={() => (respirando = false)} />{/if}

<style>
  .sala {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(20rem, 1fr);
    gap: var(--sc-espacio-4);
    align-items: stretch;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .sala {
    grid-template-columns: minmax(0, 1fr);
  }
  .ventana {
    position: relative;
    min-height: 26rem;
    border-radius: var(--nb-radio-hero);
    overflow: hidden;
    isolation: isolate;
  }
  .encima {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sc-espacio-2);
    color: var(--sc-escena-tinta);
    text-shadow: 0 1px 8px var(--sc-escena-sombra);
  }
  .encima strong {
    font-size: var(--sc-texto-2xl);
  }
  .encima :global(button.respirar) {
    border: 1px solid;
    min-height: 3rem;
    margin-top: var(--sc-espacio-3);
    padding-inline: var(--sc-espacio-6);
    border-color: var(--sc-escena-linea);
    background: var(--sc-escena-velo);
    color: var(--sc-escena-tinta);
    font-size: var(--sc-texto-md);
  }
  .encima :global(button.respirar:hover:not(:disabled)) {
    border-color: var(--sc-escena-tinta);
    background: var(--sc-escena-sombra);
  }
  .mandos {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    margin: 0;
  }
  .mandos h2 {
    margin-bottom: var(--sc-espacio-3);
  }
  .ritmos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    gap: var(--sc-espacio-2);
  }
  .ritmos :global(.ritmo) {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    justify-content: flex-start;
    gap: var(--sc-espacio-1);
    height: auto;
    padding: var(--sc-espacio-3);
    border-radius: var(--nb-radio-tarjeta);
    text-align: left;
    white-space: normal;
  }
  .ritmos :global(.ritmo.activo) {
    border-color: var(--m3c-primary);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .nombre {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-2);
  }
  small {
    font-weight: 400;
    line-height: 1.4;
  }
  .grupo {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sc-espacio-2);
  }
  .rotulo {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  input[type='range'] {
    width: 100%;
    padding: 0;
    accent-color: var(--m3c-primary);
  }
  .ayuda {
    margin: 0;
  }
</style>
