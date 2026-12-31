<!--
  @component
  Espacio Cuidado: los cuidados diarios en una rejilla adaptable (medicación, hábitos y
  digestión a la izquierda; pausas guiadas, signos y consumo a la derecha) y la
  carpeta médica con la revisión de bienestar. La subvista vive en `?vista=`.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { resumen } from '#lib/core/resumen.svelte.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import DiasSemana from '#lib/ui/DiasSemana.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import { calma } from '#lib/core/sesiones/calma.svelte.ts';
  import { type ClavePausa, PAUSAS } from '#lib/core/sesiones/pausas.ts';
  import { textosExperiencias as e } from '#lib/i18n/experiencias/index.ts';
  import PausaGuiada from '#lib/ui/experiencias/PausaGuiada.svelte';
  import PelvicoGuiado from '#lib/ui/experiencias/PelvicoGuiado.svelte';
  import RespiracionGuiada from '#lib/ui/experiencias/RespiracionGuiada.svelte';
  import Tratamientos from '#lib/ui/cuidado/Tratamientos.svelte';
  import RegistrosSalud from '#lib/ui/cuidado/RegistrosSalud.svelte';
  import Libre from '#lib/ui/cuidado/Libre.svelte';
  import Digestion from '#lib/ui/escritorio/Digestion.svelte';

  const sub = subvista('cuidado', 'cuidados');
  $effect(() => sub.recordar());
  const vista = $derived(sub.actual);
  const secciones = $derived([
    { id: 'cuidados', titulo: t.espacios.cuidadosDiarios },
    { id: 'carpeta', titulo: t.espacios.carpetaYBienestar }
  ]);

  const recurso = new Recurso<ipc.ResumenCuidado>();
  const acciones = new Acciones();
  const PAUSAS_CLAVES = Object.keys(PAUSAS) as ClavePausa[];
  let sesion = $state<ClavePausa | 'respirar' | 'pelvico' | null>(null);
  let nombre = $state('');
  let nuevoHabito = $state(false);
  let dias = $state(127);
  const modulos = $derived(resumen.datos?.perfil?.modulos ?? []);
  const cargar = () => recurso.cargar(ipc.cuidadoResumen);
  $effect(() => {
    if (vista !== 'cuidados') return;
    void cambios.version;
    void cargar();
    return () => recurso.cancelar();
  });
  onDestroy(() => recurso.cancelar());
  const habitos = $derived(
    (recurso.datos?.habitos ?? []).toSorted(
      (a, b) => Number(b.tocaHoy && !b.hechoHoy) - Number(a.tocaHoy && !a.hechoHoy)
    )
  );
</script>

<div class="cabecera-vista">
  <div>
    <h1>{textos.nav.cuidado}</h1>
  </div>
</div>
<Secciones
  clave="cuidado"
  opciones={secciones}
  bind:actual={() => vista, (v) => (sub.actual = v as typeof vista)}
  etiqueta={textos.nav.cuidado}
/>
<div id="cuidado-contenido" role="tabpanel" aria-labelledby={`cuidado-${vista}`}>
  {#if vista === 'carpeta'}{#await import('./Carpeta.svelte')}<EstadoCarga
        cargando={true}
        fallo={null}
        reintentar={() => {}}
      />{:then m}<m.default />{/await}
  {:else}
    <EstadoCarga
      cargando={recurso.cargando && !recurso.datos}
      fallo={recurso.fallo}
      reintentar={() => void cargar()}
    />
    {#if recurso.datos && !recurso.fallo}
      {@const datos = recurso.datos}
      <div class="cuidados">
        <div class="col-cuidados">
          {#if datos.modulos.includes('treatments')}<Tratamientos {datos} />{/if}
          <RegistrosSalud {datos} parte="chequeos" />
        </div>
        <div class="col-cuidados">
          {#if datos.modulos.includes('habits')}
            <section class="panel" aria-labelledby="titulo-habitos">
              <div class="cabecera-panel">
                <h2 id="titulo-habitos">{textos.ui.habitos}</h2>
                <Boton
                  icono="mas"
                  aria-label={textos.ui.nuevoHabito}
                  title={textos.ui.nuevoHabito}
                  onclick={() => (nuevoHabito = true)}
                />
              </div>
              <div class="habitos">
                {#if recurso.datos?.lecturaBooks}
                  {@const l = recurso.datos.lecturaBooks}
                  {@const ayuda = textos.ui.leerDesdeBooks
                    .replace('{min}', String(l.minutosHoy))
                    .replace('{meta}', String(l.metaMinutos > 0 ? l.metaMinutos : 10))}
                  <!-- «Leer» no se marca a mano: lo marca NB Books con lo leído hoy. -->
                  <div class="habito automatico" class:hecho={l.hecho} title={ayuda}>
                    <span class="marca-auto" role="img" aria-label={`${textos.ui.leer}. ${ayuda}`}
                      ><Icon nombre={l.hecho ? 'comprobado' : 'aprender'} tamano={16} /><span
                        aria-hidden="true">{textos.ui.leer}</span
                      ></span
                    >
                  </div>
                {/if}
                {#each habitos as h (h.id)}
                  <div class="habito" class:hecho={h.hechoHoy} class:libre={!h.tocaHoy}>
                    <Boton
                      class="marcar"
                      aria-pressed={h.hechoHoy}
                      disabled={acciones.ocupado || !h.tocaHoy}
                      onclick={() =>
                        void acciones.hacer(() => ipc.habitoMarcar(h.id, !h.hechoHoy), false)}
                      ><Icon nombre={h.hechoHoy ? 'comprobado' : 'mas'} tamano={16} /><span
                        >{h.nombre}</span
                      ></Boton
                    >
                    <BotonEliminar
                      tamano="fila"
                      eliminar={() => ipc.habitoQuitar(h.id, true)}
                      archivar={() => ipc.habitoQuitar(h.id, false)}
                    />
                  </div>
                {:else}
                  {#if !recurso.datos?.lecturaBooks}<p class="ayuda">{textos.comun.vacio}</p>{/if}
                {/each}
              </div>
            </section>
          {/if}
          <section class="panel" aria-labelledby="titulo-pausas">
            <h2 id="titulo-pausas">{textos.ui.pausas}</h2>
            <div class="sesiones">
              {#if modulos.includes('active_breaks')}
                {#each PAUSAS_CLAVES as clave (clave)}
                  <Boton icono="movimiento" onclick={() => (sesion = clave)}
                    >{e.rutinas[clave]}</Boton
                  >
                {/each}
              {/if}
              <Boton icono="calma" onclick={() => (sesion = 'respirar')}
                >{textos.ui.respiracion}</Boton
              >
              {#if modulos.includes('pelvic_floor')}
                <Boton icono="cuerpo" onclick={() => (sesion = 'pelvico')}
                  >{e.pelvico.titulo} · {e.pelvico.nivel(datos.sesiones.nivelPelvico)}</Boton
                >
              {/if}
            </div>
            {#if datos.sesiones.minutos > 0}<p class="ayuda">
                {e.sesion.hoy(datos.sesiones.minutos)}
              </p>{/if}
          </section>
          <Libre {datos} />
          <Digestion />
          <RegistrosSalud {datos} parte="registros" />
        </div>
      </div>
    {/if}
  {/if}
</div>

{#if sesion === 'respirar'}<RespiracionGuiada
    gustos={calma.gustos}
    oncerrar={() => (sesion = null)}
  />
{:else if sesion === 'pelvico'}<PelvicoGuiado
    nivel={recurso.datos?.sesiones.nivelPelvico ?? 1}
    oncerrar={() => (sesion = null)}
  />
{:else if sesion}<PausaGuiada pausa={sesion} oncerrar={() => (sesion = null)} />{/if}
{#if nuevoHabito}<Cajon
    titulo={textos.ui.nuevoHabito}
    icono="mas"
    oncerrar={() => (nuevoHabito = false)}
  >
    <form
      onsubmit={(evento) => {
        evento.preventDefault();
        void acciones.hacer(async () => {
          await ipc.habitoCrear(nombre, 'spark', dias);
          nombre = '';
          nuevoHabito = false;
        });
      }}
    >
      <label>{textos.ui.nombre}<input bind:value={nombre} maxlength="40" required /></label
      ><DiasSemana bind:valor={dias} /><Boton
        type="submit"
        variante="primario"
        disabled={acciones.ocupado}>{textos.comun.guardar}</Boton
      >
    </form></Cajon
  >{/if}

<style>
  .cuidados {
    align-items: start;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    display: grid;
    gap: var(--sc-espacio-4);
  }
  .col-cuidados {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    min-width: 0;
  }
  .col-cuidados > :global(.panel) {
    min-width: 0;
    margin-bottom: 0;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .cuidados {
    grid-template-columns: minmax(0, 1fr);
  }
  .cabecera-panel {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-2);
  }
  .cabecera-panel h2 {
    margin: 0;
  }
  .habitos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
    margin-top: var(--sc-espacio-3);
  }
  .habito {
    display: inline-flex;
    align-items: center;
    gap: 0.125rem;
    max-width: 100%;
    padding-right: 0.25rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container);
  }
  .habito.hecho {
    background: color-mix(in srgb, var(--sc-ok) 20%, var(--m3c-surface-container-high));
  }
  .habito.automatico .marca-auto {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-height: 2.25rem;
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
  }
  .habito.libre {
    color: var(--m3c-on-surface-variant);
  }
  .habito :global(.marcar) {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-width: 0;
    min-height: 2.25rem;
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
    border: none;
    border-radius: var(--sc-radio-pleno);
    background: transparent;
    font-weight: 500;
    white-space: normal;
    text-align: left;
  }
  .sesiones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
</style>
