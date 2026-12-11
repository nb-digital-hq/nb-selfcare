<!--
  @component
  Espacio Análisis: patrones y simuladores, tendencias con el historial completo y
  la guía del cuerpo y la comida. La subvista vive en `?vista=`; dentro de
  tendencias, un selector rápido elige semana, tendencias, historial o diario.
-->
<script lang="ts">
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Secciones from '#lib/ui/Secciones.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';

  const sub = subvista('causas', 'patrones');
  $effect(() => sub.recordar());
  const vista = $derived(sub.actual);
  const secciones = $derived([
    { id: 'patrones', titulo: t.espacios.patrones },
    { id: 'tendencias', titulo: t.espacios.tendencias },
    { id: 'guia', titulo: t.espacios.guia }
  ]);
  type Filtro = 'semana' | 'tendencias' | 'historial' | 'diario';
  const FILTROS: readonly Filtro[] = ['semana', 'tendencias', 'historial', 'diario'];
  const guardado = estadoVistas.pestanas['analisis-filtro'];
  let filtro = $state<Filtro>(
    FILTROS.includes(guardado as Filtro) ? (guardado as Filtro) : 'semana'
  );
  $effect(() => estadoVistas.recordarPestana('analisis-filtro', filtro));
</script>

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.analisis}</h1>
  </div>
  {#if vista === 'tendencias'}
    <Segmentado
      etiqueta={t.espacios.tendencias}
      valor={filtro}
      opciones={[
        { valor: 'semana', etiqueta: textos.ui.tuSemana },
        { valor: 'tendencias', etiqueta: textos.ui.tendencias },
        { valor: 'historial', etiqueta: textos.ui.historial },
        { valor: 'diario', etiqueta: t.espacios.diarioPersonal }
      ]}
      onchange={(v) => (filtro = v)}
    />
  {/if}
</div>
<Secciones
  clave="causas"
  opciones={secciones}
  bind:actual={() => vista, (v) => (sub.actual = v as typeof vista)}
  etiqueta={textos.nav.analisis}
/>
<div id="causas-contenido" role="tabpanel" aria-labelledby={`causas-${vista}`}>
  {#if vista === 'tendencias'}
    {#if filtro === 'diario'}{#await import('#lib/ui/evolucion/HistorialDiario.svelte')}<EstadoCarga
          cargando={true}
          fallo={null}
          reintentar={() => {}}
        />{:then m}<section class="panel">
          <h2>{t.espacios.diarioPersonal}</h2>
          <m.default />
        </section>{/await}
    {:else}{#await import('#lib/ui/evolucion/Evolucion.svelte')}<EstadoCarga
          cargando={true}
          fallo={null}
          reintentar={() => {}}
        />{:then m}<m.default vista={filtro} />{/await}{/if}
  {:else if vista === 'guia'}{#await import('./Aprender.svelte')}<EstadoCarga
        cargando={true}
        fallo={null}
        reintentar={() => {}}
      />{:then m}<m.default />{/await}
  {:else}{#await import('./Causas.svelte')}<EstadoCarga
        cargando={true}
        fallo={null}
        reintentar={() => {}}
      />{:then m}<m.default />{/await}
  {/if}
</div>
