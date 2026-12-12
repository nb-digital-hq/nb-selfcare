<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import { onDestroy } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { sesionCompletar } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import Anillo from './Anillo.svelte';
  import Icon from './Icon.svelte';
  import type { NombreDeIcono } from './iconos.ts';
  const ICONO: Record<'pausa' | 'vista' | 'respiracion' | 'pelvico', NombreDeIcono> = {
    pausa: 'pausa',
    vista: 'apariencia',
    respiracion: 'cuidado',
    pelvico: 'cuerpo'
  };
  let { tipo = 'pausa' }: { tipo?: 'pausa' | 'vista' | 'respiracion' | 'pelvico' } = $props();
  let inicio = $state<number | null>(null);
  let transcurrido = $state(0);
  let reloj: ReturnType<typeof setInterval> | undefined;
  const acciones = new Acciones();
  const duracion = $derived(tipo === 'vista' ? 20 : tipo === 'pelvico' ? 90 : 120);
  const titulo = $derived(
    tipo === 'vista'
      ? textos.ui.descansoVisual
      : tipo === 'respiracion'
        ? textos.ui.respiracion
        : tipo === 'pelvico'
          ? textos.ui.sueloPelvico
          : textos.ui.pausaActiva
  );
  const guia = $derived(
    tipo === 'vista'
      ? textos.ui.vistaGuia
      : tipo === 'respiracion'
        ? textos.ui.respiracionGuia
        : tipo === 'pelvico'
          ? textos.ui.pelvicoGuia
          : textos.ui.pausaGuia
  );
  function terminarReloj() {
    if (reloj !== undefined) clearInterval(reloj);
    reloj = undefined;
  }
  function empezar() {
    terminarReloj();
    inicio = performance.now();
    transcurrido = 0;
    reloj = setInterval(() => {
      if (inicio !== null)
        transcurrido = Math.min(duracion, Math.floor((performance.now() - inicio) / 1000));
      if (transcurrido >= duracion) terminarReloj();
    }, 250);
  }
  onDestroy(terminarReloj);
</script>

<div class="guia" class:activa={inicio !== null}>
  <div class="cabeza">
    <span class="icono" aria-hidden="true"><Icon nombre={ICONO[tipo]} tamano={22} /></span>
    <div>
      <h3>{titulo}</h3>
      <span class="duracion"><Icon nombre="reloj" tamano={14} />{duracion} s</span>
    </div>
  </div>
  <p class="ayuda">{guia}</p>
  {#if inicio === null}<Boton type="button" onclick={empezar}
      ><Icon nombre="temporizador" tamano={18} />{textos.comun.iniciar}</Boton
    >{:else}<div class="reloj" role="timer" aria-label={textos.ui.restante}>
      <Anillo
        valor={transcurrido}
        maximo={duracion}
        etiqueta={titulo}
        texto={String(Math.max(0, duracion - transcurrido))}
        unidad="s"
      />
    </div>
    {#if tipo === 'respiracion' && transcurrido < duracion}<p>
        {transcurrido % 10 < 4 ? textos.ui.inhalar : textos.ui.exhalar}
      </p>{/if}{#if transcurrido >= duracion}<p>{textos.ui.sesionCompleta}</p>
      <Boton
        type="button"
        disabled={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            await sesionCompletar(
              tipo === 'respiracion'
                ? 'breathing'
                : tipo === 'pelvico'
                  ? 'pelvic_floor'
                  : 'active_break',
              tipo === 'vista'
                ? 'eyes'
                : tipo === 'pelvico'
                  ? 'level_1'
                  : tipo === 'respiracion'
                    ? 'calm'
                    : 'desk',
              duracion
            );
            inicio = null;
            transcurrido = 0;
          })}>{textos.comun.guardar}</Boton
      >{/if}<Boton
      type="button"
      onclick={() => {
        terminarReloj();
        inicio = null;
      }}>{textos.comun.cancelar}</Boton
    >{/if}
</div>

<style>
  .guia {
    border-radius: var(--nb-radio-control);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-5);
    border-bottom: 1px solid var(--m3c-outline-variant);
    transition: background var(--sc-duracion-media) var(--sc-curva);
  }
  .guia:last-child {
    border-bottom: none;
  }
  .guia > p {
    flex: 1 1 14rem;
    margin: 0;
  }
  .guia.activa {
    background: color-mix(
      in srgb,
      var(--m3c-primary-container) 55%,
      var(--m3c-surface-container-high)
    );
  }
  .cabeza {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .icono {
    display: grid;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-primary);
  }
  .duracion {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .reloj {
    align-self: center;
    --anillo-tamano: 7rem;
  }
  h3 {
    margin: 0;
  }
  p {
    margin: 0;
  }
</style>
