<script lang="ts">
  import { onDestroy } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { diarioEntradas, diarioBorrar, type Entrada } from '#lib/core/ipc/index.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import ListaPaginada from '#lib/ui/ListaPaginada.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';

  const diario = new Recurso<Entrada[]>();
  let fotoVisible = $state<number | null>(null);
  const cargar = () => diario.cargar(() => diarioEntradas(30));
  $effect(() => {
    void cambios.version;
    void cargar();
  });
  onDestroy(() => diario.cancelar());
</script>

<EstadoCarga
  cargando={diario.cargando}
  fallo={diario.fallo}
  reintentar={() => void cargar()}
/>{#if diario.datos && !diario.fallo}<ListaPaginada elementos={diario.datos}
    >{#snippet contenido(filas)}{#each filas as entrada (entrada.id)}<div class="fila">
          <div>
            <p class="detalle">{entrada.dia} · {entrada.hora}</p>
            <p class="nota">{entrada.texto}</p>
            {#if fotoVisible === entrada.id}<Boton onclick={() => (fotoVisible = null)}
                >{textos.comun.cerrar}</Boton
              >{#await import('#lib/ui/escritorio/FotoDiario.svelte') then m}<m.default
                  entrada={entrada.id}
                  tiene={entrada.foto}
                />{/await}{:else}<Boton onclick={() => (fotoVisible = entrada.id)}
                >{textos.ui.fotoDiario}</Boton
              >{/if}
          </div>
          <BotonEliminar eliminar={() => diarioBorrar(entrada.id)} />
        </div>{:else}<EstadoVacio titulo={textos.comun.vacio} />{/each}{/snippet}</ListaPaginada
  >{/if}

<style>
  .nota {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .fila > div {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
