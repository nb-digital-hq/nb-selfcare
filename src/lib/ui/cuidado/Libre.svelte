<script lang="ts">
  import { goto } from '$app/navigation';
  import { claveLibre, progreso } from '#lib/core/libre.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import { escribirCorto, escribirLapso } from '#lib/ui/experiencias/lapsos.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import { textos } from '#lib/i18n/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { diaLegible, numero } from '#lib/core/dia.ts';
  import BotonEliminar from '../BotonEliminar.svelte';
  let { datos }: { datos: ipc.ResumenCuidado } = $props();
  const acciones = new Acciones();
  let sustancia = $state('beer');
  let unidades = $state(1);
  import Cajon from '#lib/ui/Cajon.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  // Cada cajón lo cierra su propio guardado: con `cambios` se cerraban también al
  // sincronizar el teléfono o al volver a la ventana, y se perdía lo escrito.
  let cajon0 = $state(false);
</script>

{#if datos.modulos.includes('substances')}<section class="panel">
    <h2>{textos.ui.consumo}</h2>
    <div class="pie-seccion">
      <Boton type="button" variante="primario" onclick={() => (cajon0 = true)}
        ><Icon nombre="mas" tamano={16} />{textos.comun.nuevoRegistro}</Boton
      >
    </div>
    {#if cajon0}<Cajon titulo={textos.ui.consumo} icono="mas" oncerrar={() => (cajon0 = false)}
        ><form
          onsubmit={(e) => {
            e.preventDefault();
            void acciones.hacer(async () => {
              await ipc.sustanciaConsumir(sustancia, unidades);
              cajon0 = false;
            });
          }}
        >
          <div class="campos">
            <MenuSelector
              rotulo={textos.ui.tipo}
              bind:valor={sustancia}
              opciones={(['beer', 'wine', 'spirit', 'cocktail', 'cigarette', 'vape'] as const).map(
                (k) => ({ valor: k as typeof sustancia, etiqueta: textos.ui[k] })
              )}
            /><label
              >{textos.ui.unidades}<input
                type="number"
                bind:value={unidades}
                min="1"
                max="40"
                required
              /></label
            >
          </div>
          <Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.registrar}</Boton
          >
        </form></Cajon
      >{/if}
    <p class="ayuda">
      {textos.ui.semana}: {numero(datos.consumo.tragosSemana, 1)} · {textos.sustancias.alcohol} / {datos
        .consumo.tabacoSemana} · {textos.sustancias.tobacco}
    </p>
    {#each datos.consumo.ultimos as c (c.id)}<div class="fila">
        <span
          >{textos.ui[c.clave as 'beer' | 'wine' | 'spirit' | 'cocktail' | 'cigarette' | 'vape'] ??
            textos.ui.tipo} · {c.unidades} · {diaLegible(c.dia)}</span
        ><BotonEliminar eliminar={() => ipc.sustanciaBorrar(c.id)} />
      </div>{/each}
  </section>
{/if}
{#if datos.modulos.includes('quit')}<section class="panel" aria-labelledby="titulo-libre">
    <div class="cabecera-panel">
      <h2 id="titulo-libre">{t.libre.titulo}</h2>
      <Boton variante="texto" onclick={() => void goto('/libre')}>{textos.comun.abrir}</Boton>
    </div>
    {#each datos.contadores as c (c.id)}
      {@const p = progreso(c)}
      <div class="fila">
        <span
          ><strong>{c.nombre ?? textos.libres[claveLibre(c.clave)]}</strong><span class="detalle"
            >{p.proximo === null
              ? t.libre.todos
              : t.libre.proximo(escribirLapso(p.proximo), escribirCorto(p.proximo - p.racha))}</span
          ></span
        >
        <strong class="tabular">{escribirCorto(p.racha)}</strong>
      </div>
    {:else}<p class="ayuda">{t.libre.vacio}</p>{/each}
  </section>
{/if}

<style>
  .cabecera-panel {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .cabecera-panel h2 {
    margin: 0;
  }
  .detalle {
    display: block;
  }
</style>
