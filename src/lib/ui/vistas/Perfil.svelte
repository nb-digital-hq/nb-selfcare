<script lang="ts" module>
  /** La sección elegida sobrevive al remontaje que provoca un cambio de datos. */
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  // La pestaña sobrevive a navegar y a cerrar la aplicación (`sc:estado-vistas`).
  const memoria = {
    get vista(): string {
      const guardada = estadoVistas.pestanas['perfil'];
      // Semana, tendencias e historial se mudaron a Análisis.
      return guardada && !['semana', 'tendencias', 'historial'].includes(guardada)
        ? guardada
        : 'tu';
    },
    set vista(valor: string) {
      estadoVistas.recordarPestana('perfil', valor);
    }
  };
</script>

<script lang="ts">
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import PerfilTu from '#lib/ui/escritorio/PerfilTu.svelte';
  import IdentidadPerfil from '#lib/ui/escritorio/IdentidadPerfil.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import { untrack } from 'svelte';
  import { page } from '$app/state';
  import { textos } from '#lib/i18n/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { resumen } from '#lib/core/resumen.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { diaLocal, numero } from '#lib/core/dia.ts';
  import { mezclarBorrador } from '#lib/core/borrador.ts';
  import { pasoDe } from '#lib/core/paso.ts';
  import Secciones from '#lib/ui/Secciones.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  const acciones = new Acciones();
  const ciclo = new Recurso<ipc.Ciclo | null>();
  const anio = new Recurso<ipc.Anio>();
  $effect(() => {
    void cambios.version;
    void anio.cargar(() => ipc.anio(new Date().getFullYear()));
    return () => anio.cancelar();
  });
  const SECCIONES = ['tu', 'objetivos', 'salud', 'macros', 'ciclo', 'plan', 'importar'];
  const pedida = page.url.searchParams.get('vista') ?? page.url.searchParams.get('seccion');
  let vista = $state(pedida && SECCIONES.includes(pedida) ? pedida : memoria.vista);
  $effect(() => {
    memoria.vista = vista;
  });
  const secciones = $derived([
    { id: 'tu', titulo: x.perfil.tu },
    { id: 'objetivos', titulo: textos.ui.datosObjetivos },
    { id: 'salud', titulo: textos.ui.saludDispositivos },
    { id: 'macros', titulo: textos.ui.macrosManuales },
    ...(resumen.datos?.perfil?.cicloActivo ? [{ id: 'ciclo', titulo: textos.ui.ciclo }] : []),
    { id: 'plan', titulo: textos.ui.planSemanal },
    { id: 'importar', titulo: textos.nav.importar }
  ]);
  $effect(() => {
    if (vista === 'ciclo' && resumen.datos && !resumen.datos.perfil?.cicloActivo) vista = 'tu';
  });
  let cambio = $state<ipc.CambioPerfil>({});
  let inicio = $state(diaLocal());
  let largo = $state(28);
  let macros = $state({ kcal: 2000, proteina: 100, carbohidratos: 250, grasa: 65 });
  /** El perfil confirmado del que parte cada borrador; no se pinta. */
  let baseCambio: ipc.CambioPerfil | null = null;
  let baseMacros: typeof macros | null = null;
  /*
   * El formulario se rellena con el perfil confirmado y se vuelve a rellenar
   * cuando llega otro (un `datos:cambio` desde el teléfono, una restauración o el
   * propio guardado): cada lectura del resumen trae un objeto nuevo. No depende de
   * `cambios.version`, que llega antes que el resumen y repintaría un instante los
   * valores anteriores. El resumen también se relee al volver a la ventana, así que
   * solo se renuevan los campos sin tocar: reescribirlos todos borraba lo escrito.
   */
  $effect(() => {
    const p = resumen.datos?.perfil;
    const metas = resumen.datos?.metas;
    if (!p) return;
    untrack(() => {
      const confirmado: ipc.CambioPerfil = {
        aparatos: [...p.aparatos],
        nombre: p.nombre,
        alturaCm: p.alturaCm,
        pesoMetaKg: p.pesoMetaKg,
        ritmoSemanalKg: p.ritmoSemanalKg,
        aguaMetaMl: p.aguaMetaMl,
        pasosMeta: p.pasosMeta,
        suenoMetaH: p.suenoMetaH,
        arquetipo: p.arquetipo,
        fase: p.fase,
        antecedentesTca: p.antecedentesTca,
        tomaHipoglucemiantes: p.tomaHipoglucemiantes,
        avisosDiscretos: p.avisosDiscretos
      };
      cambio = mezclarBorrador($state.snapshot(cambio), baseCambio, confirmado);
      baseCambio = confirmado;
      // Lo fijado a mano; si no hay nada fijado, los objetivos calculados de hoy (sin el
      // ejercicio, que se suma cada día aparte).
      const vigentes = {
        kcal: p.kcalAMano ?? (metas ? metas.kcal - metas.ejercicio : macros.kcal),
        proteina: p.proteinaAMano ?? Math.round(metas?.proteinaG ?? macros.proteina),
        carbohidratos:
          p.carbohidratosAMano ?? Math.round(metas?.carbohidratosG ?? macros.carbohidratos),
        grasa: p.grasaAMano ?? Math.round(metas?.grasaG ?? macros.grasa)
      };
      macros = mezclarBorrador($state.snapshot(macros), baseMacros, vigentes);
      baseMacros = vigentes;
    });
  });
  $effect(() => {
    if (vista !== 'ciclo' || !resumen.datos?.perfil?.cicloActivo) return;
    void cambios.version;
    void ciclo.cargar(ipc.ciclo);
    return () => ciclo.cancelar();
  });
</script>

<IdentidadPerfil dias={anio.datos?.dias.length ?? 0} />
<Secciones clave="perfil" opciones={secciones} bind:actual={vista} etiqueta={textos.nav.perfil} />
<div id="perfil-contenido" role="tabpanel" aria-labelledby={`perfil-${vista}`}>
  {#if vista === 'tu'}<PerfilTu
      totales={anio.datos?.totales ?? []}
    />{:else if vista === 'importar'}{#await import('./Importar.svelte')}<EstadoCarga
        cargando
        fallo={null}
        reintentar={() => {}}
      />{:then modulo}<modulo.default />{/await}
  {:else if vista === 'objetivos' || vista === 'salud'}<form
      class="panel"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(() => ipc.perfilCambiar($state.snapshot(cambio)));
      }}
    >
      {#if vista === 'objetivos'}
        <div class="campos campos-objetivos">
          <label
            >{textos.ui.nombre}<input bind:value={cambio.nombre} maxlength="60" required /></label
          ><label
            >{textos.ui.altura}<input
              type="number"
              bind:value={cambio.alturaCm}
              min="100"
              max="250"
              step={pasoDe(cambio.alturaCm, 0.1, 100)}
              required
            /></label
          ><label
            >{textos.ui.pesoMeta}<input
              type="number"
              bind:value={cambio.pesoMetaKg}
              min="25"
              max="350"
              step={pasoDe(cambio.pesoMetaKg, 0.1, 25)}
              required
            /></label
          ><label
            >{textos.ui.ritmo}<input
              type="number"
              bind:value={cambio.ritmoSemanalKg}
              min="-1.5"
              max="1"
              step={pasoDe(cambio.ritmoSemanalKg, 0.1, -1.5)}
              required
            /></label
          ><label
            >{textos.ui.aguaMeta}<input
              type="number"
              bind:value={cambio.aguaMetaMl}
              min="500"
              max="6000"
              step={pasoDe(cambio.aguaMetaMl, 100, 500, 1)}
              required
            /></label
          ><label
            >{textos.ui.pasosMeta}<input
              type="number"
              bind:value={cambio.pasosMeta}
              min="0"
              max="60000"
              required
            /></label
          ><label
            >{textos.ui.suenoMeta}<input
              type="number"
              bind:value={cambio.suenoMetaH}
              min="3"
              max="14"
              step={pasoDe(cambio.suenoMetaH, 0.5, 3)}
              required
            /></label
          >
          <!-- Los dos selectores ocupan su propia fila: en una celda de la rejilla el rótulo
               largo dejaba el valor elegido recortado. -->
          <div class="selectores">
            <MenuSelector
              rotulo={textos.ui.fase}
              valor={cambio.fase ?? 'deficit'}
              onchange={(v) => (cambio.fase = v)}
              opciones={Object.entries(textos.fases).map(([valor, etiqueta]) => ({
                valor: valor as NonNullable<typeof cambio.fase>,
                etiqueta
              }))}
            /><MenuSelector
              rotulo={textos.ui.arquetipo}
              valor={cambio.arquetipo ?? 'flexible'}
              onchange={(v) => (cambio.arquetipo = v)}
              opciones={Object.entries(textos.estilos).map(([valor, etiqueta]) => ({
                valor: valor as NonNullable<typeof cambio.arquetipo>,
                etiqueta
              }))}
            />
          </div>
        </div>
      {:else}
        {#each [['antecedentesTca', 'tca'], ['tomaHipoglucemiantes', 'hipoglucemiantes'], ['avisosDiscretos', 'discretos']] as [campo, etiqueta]}<label
            class="check"
            ><input
              type="checkbox"
              bind:checked={
                cambio[campo as 'antecedentesTca' | 'tomaHipoglucemiantes' | 'avisosDiscretos']
              }
            />{textos.ui[etiqueta as 'tca' | 'hipoglucemiantes' | 'discretos']}</label
          >{/each}
        <fieldset class="bloque-campo">
          <legend>{textos.ui.aparatos}</legend>
          <div class="opciones-salud">
            {#each Object.entries(textos.vitales) as [clave, rotulo]}<label class="check"
                ><input
                  type="checkbox"
                  checked={cambio.aparatos?.includes(clave) ?? false}
                  onchange={(e) => {
                    const resto = (cambio.aparatos ?? []).filter((k) => k !== clave);
                    cambio.aparatos = e.currentTarget.checked ? [...resto, clave] : resto;
                  }}
                />{rotulo}</label
              >{/each}
          </div>
        </fieldset>
      {/if}
      <p class="ayuda">{textos.comun.estimacion}</p>
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.guardar}</Boton
      >
    </form>{:else if vista === 'macros'}<section class="panel">
      <h2>{textos.ui.macrosManuales}</h2>
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void acciones.hacer(() =>
            ipc.perfilCambiar({
              macrosAMano: {
                kcal: macros.kcal,
                proteinaG: macros.proteina,
                carbohidratosG: macros.carbohidratos,
                grasaG: macros.grasa
              }
            })
          );
        }}
      >
        <div class="campos">
          <label
            >{textos.ui.kcal}<input
              type="number"
              bind:value={macros.kcal}
              min="800"
              max="6000"
              required
            /></label
          ><label
            >{textos.ui.proteina}<input
              type="number"
              bind:value={macros.proteina}
              min="0"
              max="1000"
              required
            /></label
          ><label
            >{textos.ui.carbohidratos}<input
              type="number"
              bind:value={macros.carbohidratos}
              min="0"
              max="2000"
              required
            /></label
          ><label
            >{textos.ui.grasa}<input
              type="number"
              bind:value={macros.grasa}
              min="0"
              max="1000"
              required
            /></label
          >
        </div>
        <div class="acciones">
          <Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.guardar}</Boton
          ><Boton
            type="button"
            disabled={acciones.ocupado}
            onclick={() => void acciones.hacer(() => ipc.perfilCambiar({ macrosAMano: null }))}
            >{textos.ui.macrosAutomaticos}</Boton
          >
        </div>
      </form>
    </section>{:else if vista === 'ciclo'}{#if resumen.datos?.perfil?.cicloActivo}<section
        class="panel"
      >
        <h2>{textos.ui.ciclo}</h2>
        <p class="ayuda">{textos.ui.cicloAyuda}</p>
        <EstadoCarga
          cargando={ciclo.cargando}
          fallo={ciclo.fallo}
          reintentar={() => void ciclo.cargar(ipc.ciclo)}
        />{#if ciclo.datos}<p>{ciclo.datos.inicio} / {ciclo.datos.proximo}</p>{/if}
        <form
          onsubmit={(e) => {
            e.preventDefault();
            void acciones.hacer(() => ipc.cicloEmpezar(inicio, largo));
          }}
        >
          <div class="campos">
            <label
              >{textos.ui.inicioCiclo}<input
                type="date"
                bind:value={inicio}
                max={diaLocal()}
                required
              /></label
            ><label
              >{textos.ui.duracionCiclo}<input
                type="number"
                bind:value={largo}
                min="15"
                max="60"
                required
              /></label
            >
          </div>
          <Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.guardar}</Boton
          >
        </form>
      </section>{/if}
  {:else if vista === 'plan'}<section class="panel informe">
      <h2>{textos.ui.planSemanal}</h2>
      <p class="ayuda">{textos.comun.estimacion}</p>
      <div class="tabla-contenedor">
        <table class="tabla">
          <thead
            ><tr
              ><th>{textos.ui.fecha}</th><th>{textos.ui.kcal}</th><th>{textos.ui.proteina}</th><th
                >{textos.ui.agua}</th
              ></tr
            ></thead
          ><tbody
            >{#each Object.values(textos.dias) as dia}<tr
                ><td>{dia}</td><td>{numero(resumen.datos?.metas?.kcal)}</td><td
                  >{numero(resumen.datos?.metas?.proteinaG)} {textos.unidades.g}</td
                ><td>{numero(resumen.datos?.perfil?.aguaMetaMl)} {textos.unidades.ml}</td></tr
              >{/each}</tbody
          >
        </table>
      </div>
      <p class="ayuda">{textos.ui.informePrivado}</p>
      <Boton type="button" onclick={() => window.print()}>{textos.ui.informe}</Boton>
    </section>
  {/if}
</div>

<style>
  :global(.carcasa[data-ancho='amplio']) .campos-objetivos {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  :global(.carcasa[data-ancho='amplio']) .campos-objetivos > label:first-child {
    grid-column: span 2;
  }
  .selectores {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-3);
  }
  .bloque-campo {
    min-width: 0;
    background: var(--m3c-surface-container);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
  }
  .opciones-salud {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    gap: var(--sc-espacio-2);
  }
</style>
