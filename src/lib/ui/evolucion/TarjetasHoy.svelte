<script lang="ts">
  import { onDestroy } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { textosExtra } from '#lib/i18n/sincronizacion.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { hoyVivo } from '#lib/core/hoy-vivo.svelte.ts';
  import { tituloMovimiento, valorMovimiento } from '#lib/core/movimiento.ts';
  import EstadoCarga from '../EstadoCarga.svelte';
  import Icon from '../Icon.svelte';

  const extra = $derived(textosExtra());
  const deHoy = new Recurso<ipc.Movimiento[]>();
  // Vivo: con la aplicación abierta de un día para otro, «Lo de hoy» enseñaba lo de ayer.
  const hoy = $derived(hoyVivo());
  $effect(() => {
    void cambios.version;
    const dia = hoy;
    void deHoy.cargar(() => ipc.historial(dia, dia), dia);
  });
  onDestroy(() => {
    deHoy.cancelar();
  });

  const ICONO: Record<ipc.TipoDeMovimiento, 'comida' | 'cuerpo' | 'cuidado' | 'editar' | 'mas'> = {
    comida: 'comida',
    agua: 'mas',
    peso: 'cuerpo',
    entreno: 'cuerpo',
    diario: 'editar',
    cafeina: 'mas',
    sintoma: 'cuidado',
    signo: 'cuidado',
    digestion: 'cuidado',
    sesion: 'cuidado'
  };
</script>

<section class="panel hoy-lista">
  <div class="cabecera-panel">
    <div class="rotulo-dato"><Icon nombre="reloj" tamano={18} />{extra.evolucion.loDeHoy}</div>
    <a class="enlace-discreto" href="/causas?vista=tendencias"
      >{textos.ui.historial}<Icon nombre="derecha" tamano={16} /></a
    >
  </div>
  <EstadoCarga
    cargando={deHoy.cargando && !deHoy.datos}
    fallo={deHoy.fallo}
    reintentar={() => void deHoy.cargar(() => ipc.historial(hoy, hoy), hoy)}
  />
  {#if deHoy.datos?.length === 0}<p class="ayuda">{extra.evolucion.sinHoy}</p>{/if}
  <ol>
    {#each (deHoy.datos ?? []).slice(0, 7) as m (m.tipo + m.id)}
      <li>
        <time>{m.instante.slice(11, 16)}</time>
        <Icon nombre={ICONO[m.tipo]} tamano={16} />
        <span>{extra.evolucion[m.tipo]}{m.titulo ? ` · ${tituloMovimiento(m)}` : ''}</span>
        <small class="tabular">{valorMovimiento(m)}</small>
      </li>
    {/each}
  </ol>
</section>

<style>
  .cabecera-panel {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .hoy-lista {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    min-width: 0;
    margin-bottom: 0;
  }
  .hoy-lista > .ayuda {
    margin-block: auto;
  }
  .hoy-lista ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.125rem;
  }
  .hoy-lista li {
    display: grid;
    grid-template-columns: 3rem 1.25rem minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-2) 0;
    border-bottom: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 45%, transparent);
  }
  .hoy-lista li:last-child {
    border-bottom: none;
  }
  .hoy-lista time,
  .hoy-lista small {
    color: var(--m3c-on-surface-variant);
    font-variant-numeric: tabular-nums;
    font-size: var(--sc-texto-sm);
  }
  .hoy-lista span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
