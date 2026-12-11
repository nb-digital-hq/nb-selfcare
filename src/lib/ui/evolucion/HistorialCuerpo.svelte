<script lang="ts">
  import { textos } from '#lib/i18n/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { diaLegible, numero } from '#lib/core/dia.ts';
  import ListaPaginada from '#lib/ui/ListaPaginada.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  let { entrenos, historial }: Pick<ipc.ResumenCuerpo, 'entrenos' | 'historial'> = $props();
</script>

<section class="panel">
  <h2>{textos.ui.pesajes}</h2>
  <ListaPaginada
    elementos={historial.toSorted(
      (a, b) => b.dia.localeCompare(a.dia) || b.hora.localeCompare(a.hora) || b.id - a.id
    )}
    >{#snippet contenido(filas)}
      {#if filas.length}<div class="tabla-contenedor">
          <table class="tabla">
            <thead
              ><tr
                ><th>{textos.ui.fecha}</th><th>{textos.ui.peso}</th><th>{textos.ui.tendencia}</th
                ><th><span class="sr-only">{textos.comun.borrar}</span></th></tr
              ></thead
            ><tbody
              >{#each filas as p (p.id)}<tr
                  ><td>{diaLegible(p.dia)} {p.hora}</td><td>{numero(p.pesoKg, 1)}</td><td
                    >{numero(p.tendenciaKg, 1)}</td
                  ><td><BotonEliminar eliminar={() => ipc.cuerpoBorrar(p.id)} /></td></tr
                >{/each}</tbody
            >
          </table>
        </div>{:else}<EstadoVacio titulo={textos.comun.vacio} />{/if}{/snippet}</ListaPaginada
  >
</section>
<section class="panel">
  <h2>{textos.ui.entrenamiento}</h2>

  <ListaPaginada elementos={entrenos.toSorted((a, b) => b.dia.localeCompare(a.dia) || b.id - a.id)}
    >{#snippet contenido(filas)}{#each filas as e (e.id)}<div class="fila">
          <span
            >{textos.categorias[e.categoria]} · {textos.intensidades[e.intensidad]} · {e.minutos}
            {textos.unidades.min} · {numero(e.kcal)}
            {textos.unidades.kcal}</span
          ><BotonEliminar eliminar={() => ipc.cuerpoBorrarEntreno(e.id)} />
        </div>{:else}<EstadoVacio titulo={textos.comun.vacio} />{/each}{/snippet}</ListaPaginada
  >
</section>
