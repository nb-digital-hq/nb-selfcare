<script lang="ts" module>
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  // La pestaña sobrevive a navegar y a cerrar la aplicación (`sc:estado-vistas`).
  const memoria = {
    get vista(): string {
      return estadoVistas.pestanas['cocina'] ?? 'recetas';
    },
    set vista(valor: string) {
      estadoVistas.recordarPestana('cocina', valor);
    }
  };
</script>

<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Secciones from '#lib/ui/Secciones.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import TarjetaReceta from '#lib/ui/escritorio/TarjetaReceta.svelte';

  const acciones = new Acciones();
  const recetas = new Recurso<ipc.RecetaCatalogo[]>();
  const ingredientes = new Recurso<ipc.IngredienteDespensa[]>();
  let vista = $state(memoria.vista);
  $effect(() => {
    memoria.vista = vista;
  });
  let consulta = $state('');
  let momento = $state<string>('todos');
  let maxMinutos = $state<number>(0);
  let maxDificultad = $state<number>(0);
  let maxCosto = $state<number>(0);
  let minProteina = $state<number>(0);
  let abierta = $state<ipc.DetalleReceta | null>(null);
  let escala = $state(1);
  let racionesComidas = $state(1);
  let momentoComido = $state('lunch');

  const filtro = $derived<ipc.FiltroRecetas>({
    consulta: consulta.trim() || null,
    momento: momento === 'todos' ? null : momento,
    maxMinutos: maxMinutos || null,
    minProteina: minProteina || null,
    maxKcal: null,
    maxDificultad: maxDificultad || null,
    maxCosto: maxCosto || null,
    porDespensa: vista === 'nevera'
  });

  $effect(() => {
    void cambios.version;
    const f = filtro;
    const espera = setTimeout(() => void recetas.cargar(() => ipc.cocinaRecetas(f)), 150);
    return () => clearTimeout(espera);
  });
  $effect(() => {
    void cambios.version;
    if (vista === 'nevera') void ingredientes.cargar(ipc.cocinaIngredientes);
  });

  async function abrir(id: string, nueva = escala) {
    await acciones.hacer(async () => {
      abierta = await ipc.cocinaReceta(id, nueva);
      escala = nueva;
      momentoComido = abierta.receta.momento;
    }, false);
  }

  // Temporizadores del modo cocina: uno por paso, corren en paralelo.
  interface Temporizador {
    restante: number;
    corriendo: boolean;
  }
  let temporizadores = $state<Record<number, Temporizador>>({});
  let reloj: ReturnType<typeof setInterval> | undefined;
  function asegurarReloj() {
    if (reloj) return;
    reloj = setInterval(() => {
      let alguno = false;
      for (const [k, v] of Object.entries(temporizadores)) {
        if (!v.corriendo) continue;
        alguno = true;
        v.restante -= 1;
        if (v.restante <= 0) {
          v.restante = 0;
          v.corriendo = false;
          notificar.informacion(t.cocina.temporizadorListo(Number(k) + 1));
        }
      }
      if (!alguno && reloj) {
        clearInterval(reloj);
        reloj = undefined;
      }
    }, 1000);
  }
  function alternarTemporizador(indice: number, minutos: number) {
    const actual = temporizadores[indice];
    if (!actual || actual.restante === 0) {
      temporizadores[indice] = { restante: minutos * 60, corriendo: true };
    } else {
      actual.corriendo = !actual.corriendo;
    }
    asegurarReloj();
  }
  const mmss = (s: number) =>
    `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
  onDestroy(() => {
    if (reloj) clearInterval(reloj);
    recetas.cancelar();
    ingredientes.cancelar();
  });

  const grupos = $derived(
    (ingredientes.datos ?? []).reduce<Record<string, ipc.IngredienteDespensa[]>>((g, i) => {
      (g[i.categoria] ??= []).push(i);
      return g;
    }, {})
  );
  const marcados = $derived((ingredientes.datos ?? []).filter((i) => i.enDespensa).length);
</script>

{#if abierta}
  {@const r = abierta.receta}
  <div class="modo-cocina">
    <div class="cabecera-vista">
      <div>
        <button
          type="button"
          class="volver"
          onclick={() => {
            abierta = null;
          }}><Icon nombre="izquierda" tamano={18} />{t.cocina.volver}</button
        >
        <h1>{r.nombre}</h1>
        <p class="subtitulo">
          {t.cocina.resumenReceta(r.minutos, r.raciones)} · {numero(r.kcal)}
          {textos.unidades.kcal} · {numero(r.proteina, 1)}
          {textos.unidades.g}
          {t.cocina.proteinaCorta}
          {t.cocina.porRacion}
        </p>
      </div>
      <Segmentado
        etiqueta={t.cocina.escala}
        valor={escala}
        opciones={[1, 2, 4].map((v) => ({ valor: v, etiqueta: t.cocina.veces(v) }))}
        deshabilitado={acciones.ocupado}
        onchange={(v) => void abrir(r.id, v)}
      />
    </div>
    <div class="cocina-cuerpo">
      <section class="panel ingredientes">
        <h2>{t.cocina.ingredientes}</h2>
        {#each abierta.ingredientes as i (i.clave)}
          <div class="ingrediente">
            <span class="marca" class:hay={i.enDespensa}
              ><Icon nombre={i.enDespensa ? 'comprobado' : 'compra'} tamano={16} /></span
            >
            <span class="nombre">{i.nombre}</span>
            <strong class="tabular">{numero(i.gramos)} {textos.unidades.g}</strong>
          </div>
        {/each}
        <div class="registrar">
          <h3>{t.cocina.comiEsto}</h3>
          <div class="acciones">
            <Segmentado
              etiqueta={t.cocina.raciones}
              valor={racionesComidas}
              opciones={[0.5, 1, 1.5, 2].map((v) => ({ valor: v, etiqueta: `${numero(v, 1)}` }))}
              onchange={(v) => (racionesComidas = v)}
            />
            <MenuSelector
              rotulo={textos.ui.momento}
              bind:valor={momentoComido}
              opciones={Object.entries(textos.comidas).map(([valor, etiqueta]) => ({
                valor,
                etiqueta
              }))}
            />
            <button
              type="button"
              class="primario"
              disabled={acciones.ocupado}
              onclick={() =>
                void acciones.hacer(() =>
                  ipc.cocinaRegistrar(r.id, racionesComidas, momentoComido)
                )}><Icon nombre="mas" tamano={18} />{t.cocina.registrar}</button
            >
          </div>
        </div>
      </section>
      <ol class="pasos">
        {#each abierta.pasos as paso, indice (indice)}
          {@const tm = temporizadores[indice]}
          <li class="paso">
            <span class="numero tabular">{indice + 1}</span>
            <p>{paso.texto}</p>
            {#if paso.minutos > 0}
              <button
                type="button"
                class="temporizador"
                class:corriendo={tm?.corriendo}
                aria-label={t.cocina.temporizador(indice + 1)}
                onclick={() => alternarTemporizador(indice, paso.minutos)}
                ><Icon nombre="temporizador" tamano={18} /><span class="tabular"
                  >{tm ? mmss(tm.restante) : mmss(paso.minutos * 60)}</span
                ></button
              >
            {/if}
          </li>
        {/each}
      </ol>
    </div>
  </div>
{:else}
  <div class="cabecera-vista">
    <div>
      <h1>{textos.nav.cocina}</h1>
    </div>
  </div>
  <Secciones
    clave="cocina"
    etiqueta={textos.nav.cocina}
    bind:actual={vista}
    opciones={[
      { id: 'recetas', titulo: t.cocina.recetas },
      { id: 'nevera', titulo: t.cocina.nevera }
    ]}
  />
  <div class="filtros">
    <label class="buscar"
      ><span class="sc-solo-lectores">{t.cocina.buscar}</span><Icon
        nombre="buscar"
        tamano={18}
      /><input
        type="search"
        bind:value={consulta}
        maxlength="120"
        placeholder={t.cocina.buscar}
      /></label
    >
    <MenuSelector
      rotulo={textos.ui.momento}
      bind:valor={momento}
      opciones={[
        { valor: 'todos', etiqueta: t.cocina.todos },
        ...Object.entries(textos.comidas).map(([valor, etiqueta]) => ({ valor, etiqueta }))
      ]}
    />
    <MenuSelector
      rotulo={t.cocina.tiempo}
      bind:valor={maxMinutos}
      opciones={[0, 10, 20, 30, 45].map((v) => ({
        valor: v,
        etiqueta: v ? t.cocina.hasta(v) : t.cocina.cualquiera
      }))}
    />
    <MenuSelector
      rotulo={t.cocina.proteina}
      bind:valor={minProteina}
      opciones={[0, 15, 25, 35].map((v) => ({
        valor: v,
        etiqueta: v ? t.cocina.alMenos(v) : t.cocina.cualquiera
      }))}
    />
    <MenuSelector
      rotulo={t.cocina.dificultad}
      bind:valor={maxDificultad}
      opciones={[
        { valor: 0, etiqueta: t.cocina.cualquiera },
        { valor: 1, etiqueta: t.cocina.facil },
        { valor: 2, etiqueta: t.cocina.media }
      ]}
    />
    <MenuSelector
      rotulo={t.cocina.presupuesto}
      bind:valor={maxCosto}
      opciones={[
        { valor: 0, etiqueta: t.cocina.cualquiera },
        { valor: 1, etiqueta: t.cocina.economica },
        { valor: 2, etiqueta: t.cocina.moderada }
      ]}
    />
  </div>
  {#if vista === 'nevera'}
    <section class="panel nevera">
      <div class="cabecera-panel">
        <h2><Icon nombre="nevera" tamano={20} />{t.cocina.queHay}</h2>
        <span class="ayuda">{t.cocina.marcados(marcados)}</span>
      </div>
      <p class="ayuda">{t.cocina.neveraSub}</p>
      <EstadoCarga
        cargando={ingredientes.cargando && !ingredientes.datos}
        fallo={ingredientes.fallo}
        reintentar={() => void ingredientes.cargar(ipc.cocinaIngredientes)}
      />
      {#each Object.entries(grupos) as [categoria, lista] (categoria)}
        <h3>{t.categorias[categoria as keyof typeof t.categorias]}</h3>
        <div class="chips">
          {#each lista as i (i.clave)}
            <button
              type="button"
              class="chip"
              class:activo={i.enDespensa}
              aria-pressed={i.enDespensa}
              disabled={acciones.ocupado}
              onclick={() =>
                void acciones.hacer(() => ipc.cocinaDespensa(i.clave, !i.enDespensa), false)}
              >{#if i.enDespensa}<Icon nombre="comprobado" tamano={14} />{/if}{i.nombre}</button
            >
          {/each}
        </div>
      {/each}
    </section>
  {/if}
  <EstadoCarga
    cargando={recetas.cargando && !recetas.datos}
    fallo={recetas.fallo}
    reintentar={() => void recetas.cargar(() => ipc.cocinaRecetas(filtro))}
  />
  {#if recetas.datos && !recetas.fallo}
    {#if recetas.datos.length === 0}
      <EstadoVacio titulo={t.cocina.sinRecetas} />
    {:else}
      <div class="rejilla">
        {#each recetas.datos as r (r.id)}
          <TarjetaReceta
            receta={r}
            nevera={vista === 'nevera'}
            onabrir={() => void abrir(r.id, 1)}
          />
        {/each}
      </div>
    {/if}
  {/if}
{/if}

<style>
  .filtros {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-5);
  }
  .buscar {
    flex: 1 1 16rem;
    flex-direction: row;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-height: 2.75rem;
    padding: 0 var(--sc-espacio-4);
    border-radius: var(--nb-radio-busqueda);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
  }
  .buscar input {
    flex: 1;
    border: 0;
    background: transparent;
    padding: 0;
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
    gap: var(--sc-espacio-3);
  }
  .cabecera-panel {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .cabecera-panel h2 {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin: 0;
  }
  .nevera h3 {
    margin: var(--sc-espacio-4) 0 var(--sc-espacio-2);
    font-size: var(--sc-texto-sm);
    color: var(--m3c-on-surface-variant);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    min-height: 2.25rem;
    padding: 0 var(--sc-espacio-3);
    background: var(--m3c-surface-container-high);
    font-weight: 500;
  }
  .chip.activo,
  .chip.activo:hover:not(:disabled) {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .volver {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-3);
    background: transparent;
    padding-left: var(--sc-espacio-2);
  }
  .cocina-cuerpo {
    display: grid;
    grid-template-columns: minmax(18rem, 1fr) minmax(0, 1.8fr);
    gap: var(--sc-espacio-5);
    align-items: start;
  }
  .ingrediente {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-2) 0;
  }
  .ingrediente .nombre {
    flex: 1;
    min-width: 0;
  }
  .marca {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
  }
  .marca.hay {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .registrar {
    margin-top: var(--sc-espacio-5);
  }
  .registrar h3 {
    margin: 0 0 var(--sc-espacio-3);
  }
  .pasos {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .paso {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: var(--sc-espacio-4);
    padding: var(--sc-espacio-5);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }
  .paso p {
    margin: 0;
    font-size: var(--sc-texto-lg);
    line-height: 1.5;
  }
  .numero {
    display: grid;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    font-weight: 700;
  }
  .temporizador {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-width: 6.5rem;
    justify-content: center;
    font-size: var(--sc-texto-md);
  }
  .temporizador.corriendo {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .cocina-cuerpo {
    grid-template-columns: 1fr;
  }
</style>
