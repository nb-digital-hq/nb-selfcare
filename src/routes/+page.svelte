<script lang="ts">
  import TarjetasHoy from '#lib/ui/evolucion/TarjetasHoy.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import { textos, idioma } from '#lib/i18n/index.ts';
  import { resumen } from '#lib/core/resumen.svelte.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { comidaBeber } from '#lib/core/ipc/index.ts';
  import Metrica from '#lib/ui/Metrica.svelte';
  import BarraMacro from '#lib/ui/BarraMacro.svelte';
  import Anillo from '#lib/ui/Anillo.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import { numero } from '#lib/core/dia.ts';

  const acciones = new Acciones();
  let registro = $state<'diario' | 'descanso' | 'cafeina' | 'peso' | null>(null);
  let registrosSolicitados = $state(false);
  function abrirRegistro(tipo: NonNullable<typeof registro>) {
    registrosSolicitados = true;
    registro = tipo;
  }
  const datos = $derived(resumen.datos);
  // Igual que en el teléfono: de madrugada (antes de las 5) sigue siendo noche.
  const saludo = $derived.by(() => {
    const hora = datos?.hora ?? 12;
    if (hora >= 5 && hora < 12) return textos.ui.saludoManana;
    if (hora >= 12 && hora < 19) return textos.ui.saludoTarde;
    return textos.ui.saludoNoche;
  });
  const fecha = $derived(
    datos
      ? new Intl.DateTimeFormat(idioma(), {
          weekday: 'long',
          day: 'numeric',
          month: 'long'
        })
          .format(new Date(`${datos.dia}T12:00:00`))
          .replace(/^\p{L}/u, (l) => l.toLocaleUpperCase(idioma()))
      : ''
  );
  const tonoDisposicion = $derived<'ok' | 'aviso' | 'alerta'>(
    datos?.disposicion?.categoria === 'optimal'
      ? 'ok'
      : datos?.disposicion?.categoria === 'recoveryNeeded'
        ? 'alerta'
        : 'aviso'
  );
</script>

{#if datos?.perfil}
  <div class="cabecera-vista cabecera-hoy">
    <div>
      <p class="fecha">{fecha}</p>
      <h1>{saludo}, {datos.perfil.nombre}.</h1>
      <p class="subtitulo">{textos.ui.hoySub}</p>
    </div>
    {#if datos.horasDeAyuno !== null}
      <a class="pildora-ayuno" href="/cuerpo?vista=ayuno">
        <Icon nombre="reloj" tamano={16} />
        <span class="tabular"
          >{textos.nav.ayuno} · {numero(datos.horasDeAyuno, 1)} {textos.unidades.h}</span
        >
      </a>
    {/if}
  </div>

  <div class="tablero-hoy">
    <section class="panel protagonista" data-tono={tonoDisposicion}>
      <div class="cabecera-tarjeta">
        <div class="rotulo-dato">
          <Icon nombre="cuidado" tamano={18} />{textos.ui.disposicion}
        </div>
        {#if datos.disposicion}
          <a class="enlace-discreto" href="/cuidado"
            >{textos.ui.verCuidado}<Icon nombre="derecha" tamano={16} /></a
          >
        {/if}
      </div>
      {#if datos.disposicion}
        <div class="disposicion">
          <Anillo
            valor={datos.disposicion.total}
            etiqueta={textos.ui.disposicion}
            tono={tonoDisposicion}
          />
          <div class="estado-texto">
            <span class="insignia-estado" data-tono={tonoDisposicion}>
              {textos.ui[datos.disposicion.categoria as 'optimal' | 'favorable' | 'recoveryNeeded']}
            </span>
            <p class="ayuda">{textos.ui.disposicionSub}</p>
          </div>
        </div>
        <div class="componentes-disposicion">
          {#each [[textos.ui.aporteSueno, datos.disposicion.sueno, 40, 'ok'], [textos.ui.aportePulso, datos.disposicion.pulso, 35, 'ayuno'], [textos.ui.aporteCarga, datos.disposicion.carga, 25, 'aviso']] as [etiqueta, val, max, tono]}
            <BarraMacro
              titulo={String(etiqueta)}
              valor={Number(val)}
              meta={Number(max)}
              tono={tono as 'ok' | 'ayuno' | 'aviso'}
            />
          {/each}
        </div>
      {:else}
        <div class="sin-disposicion">
          <Icon nombre="cuidado" tamano={36} />
          <h2>{textos.ui.tuDia}</h2>
          <p class="ayuda">{textos.ui.sinDisposicion}</p>
          <Boton type="button" variante="primario" onclick={() => abrirRegistro('descanso')}
            >{textos.ui.registrarDescanso}</Boton
          >
        </div>
      {/if}
    </section>

    <section class="panel balance">
      <div class="cabecera-tarjeta">
        <div class="rotulo-dato"><Icon nombre="comida" tamano={18} />{textos.ui.energia}</div>
        <a class="enlace-discreto" href="/comida?vista=nutricion"
          >{textos.ui.verNutrientes}<Icon nombre="derecha" tamano={16} /></a
        >
      </div>
      <div class="energia-cuerpo">
        <div class="balance-datos">
          <Anillo
            valor={datos.totales.kcal}
            maximo={datos.metas?.kcal ?? 1}
            etiqueta={textos.ui.energia}
            unidad={textos.unidades.kcal}
            tono="ok"
          />
          <div>
            <p class="ayuda">{textos.ui.objetivo}</p>
            <strong class="tabular"
              >{numero(datos.metas?.kcal ?? 0)} <small>{textos.unidades.kcal}</small></strong
            >
            <p class="ayuda">
              {textos.ui.restoDia}: {numero(
                Math.max(0, (datos.metas?.kcal ?? 0) - datos.totales.kcal)
              )}
              {textos.unidades.kcal}
            </p>
          </div>
        </div>
        <div class="macros-lista">
          <BarraMacro
            titulo={textos.ui.proteina}
            valor={datos.totales.proteina}
            meta={datos.metas?.proteinaG}
            unidad={textos.unidades.g}
            tono="proteina"
          />
          <BarraMacro
            titulo={textos.ui.carbohidratos}
            valor={datos.totales.carbohidratos}
            meta={datos.metas?.carbohidratosG}
            unidad={textos.unidades.g}
            tono="carbo"
          />
          <BarraMacro
            titulo={textos.ui.grasa}
            valor={datos.totales.grasa}
            meta={datos.metas?.grasaG}
            unidad={textos.unidades.g}
            tono="grasa"
          />
        </div>
      </div>
    </section>

    <div class="metricas secundarias">
      <Metrica
        titulo={textos.ui.agua}
        valor={datos.aguaMl}
        meta={datos.perfil.aguaMetaMl}
        unidad={textos.unidades.ml}
        tono="agua"
      />
      <Metrica
        titulo={textos.ui.habitos}
        valor={datos.habitosHechos}
        meta={datos.habitosDelDia}
        textoMeta={textos.ui.habitosMeta.replace('{n}', String(datos.habitosDelDia))}
        tono="ok"
      />
      <Metrica titulo={textos.ui.peso} valor={datos.peso} unidad={textos.unidades.kg} tono="info" />
    </div>

    <section class="panel cuidados-rapidos">
      <div class="rotulo-dato"><Icon nombre="mas" tamano={18} />{textos.ui.accionesHoy}</div>
      <div class="atajos">
        <Boton
          type="button"
          disabled={acciones.ocupado}
          onclick={() => void acciones.hacer(() => comidaBeber(250))}
          ><Icon nombre="mas" tamano={18} /><span>{textos.ui.agua} +250</span></Boton
        >
        <Boton
          type="button"
          disabled={acciones.ocupado}
          onclick={() => void acciones.hacer(() => comidaBeber(500))}
          ><Icon nombre="mas" tamano={18} /><span>{textos.ui.agua} +500</span></Boton
        >
        <Boton type="button" onclick={() => abrirRegistro('peso')}
          ><Icon nombre="cuerpo" tamano={18} /><span>{textos.ui.pesoRapido}</span></Boton
        >
        <Boton type="button" onclick={() => abrirRegistro('cafeina')}
          ><Icon nombre="mas" tamano={18} /><span>{textos.ui.cafeina}</span></Boton
        >
        <Boton type="button" onclick={() => abrirRegistro('diario')}
          ><Icon nombre="editar" tamano={18} /><span>{textos.ui.escribirDiario}</span></Boton
        >
        <Boton type="button" onclick={() => abrirRegistro('descanso')}
          ><Icon nombre="reloj" tamano={18} /><span>{textos.ui.registrarDescanso}</span></Boton
        >
      </div>
    </section>

    <TarjetasHoy />
  </div>

  {#if registrosSolicitados}{#await import('#lib/ui/evolucion/RegistrosHoy.svelte')}
      <EstadoCarga cargando={true} fallo={null} reintentar={() => {}} />
    {:then m}<m.default {datos} bind:registro />{/await}{/if}
{/if}

<style>
  .cabecera-hoy {
    flex-wrap: wrap;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--sc-espacio-4);
    margin-bottom: var(--sc-espacio-4);
  }
  .fecha {
    margin: 0 0 var(--sc-espacio-1);
    font-size: var(--sc-texto-sm);
    font-weight: 600;
    color: var(--m3c-primary);
  }
  h1 {
    font-size: var(--sc-texto-2xl);
    letter-spacing: -0.035em;
  }
  .cabecera-hoy .subtitulo {
    margin: var(--sc-espacio-1) 0 0;
  }
  .pildora-ayuno {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: 0.45rem 0.9rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-ayuno-fondo);
    color: var(--sc-ayuno);
    font-size: var(--sc-texto-sm);
    font-weight: 650;
    text-decoration: none;
    white-space: nowrap;
  }
  .tablero-hoy {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sc-espacio-4);
    align-items: stretch;
  }
  .tablero-hoy .panel {
    margin-bottom: 0;
  }
  .cabecera-tarjeta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .protagonista {
    --anillo-tamano: 6.5rem;
    background: linear-gradient(
      125deg,
      color-mix(
        in srgb,
        var(--estado-tono, var(--m3c-primary)) 12%,
        var(--m3c-surface-container-high)
      ),
      var(--m3c-surface-container-high) 70%
    );
  }
  .protagonista[data-tono='ok'] {
    --estado-tono: var(--sc-ok);
  }
  .protagonista[data-tono='aviso'] {
    --estado-tono: var(--sc-aviso);
  }
  .protagonista[data-tono='alerta'] {
    --estado-tono: var(--sc-alerta);
  }
  .disposicion {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-4);
    margin: var(--sc-espacio-3) 0;
  }
  .estado-texto {
    min-width: 0;
  }
  .insignia-estado {
    display: inline-block;
    padding: 0.25rem 0.7rem;
    border-radius: var(--sc-radio-pleno);
    font-size: var(--sc-texto-sm);
    font-weight: 700;
    background: var(--sc-ok-fondo);
    color: var(--sc-ok);
  }
  .insignia-estado[data-tono='aviso'] {
    background: var(--sc-aviso-fondo);
    color: var(--sc-aviso);
  }
  .insignia-estado[data-tono='alerta'] {
    background: var(--sc-alerta-fondo);
    color: var(--sc-alerta);
  }
  .ayuda {
    margin: var(--sc-espacio-2) 0 0;
  }
  .componentes-disposicion {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-2);
  }
  .sin-disposicion {
    padding: var(--sc-espacio-2) 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sc-espacio-2);
  }
  .energia-cuerpo {
    display: grid;
    grid-template-columns: minmax(0, 0.95fr) minmax(0, 1.05fr);
    gap: var(--sc-espacio-4);
    align-items: center;
    margin-top: var(--sc-espacio-3);
    --anillo-tamano: 6.25rem;
  }
  .balance-datos {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .balance-datos strong {
    font-size: var(--sc-texto-lg);
  }
  .balance-datos small {
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
  .macros-lista {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    min-width: 0;
  }
  .secundarias {
    grid-column: 1 / -1;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin-bottom: 0;
  }
  .atajos {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sc-espacio-2);
    margin-top: var(--sc-espacio-3);
  }
  .cuidados-rapidos {
    display: flex;
    flex-direction: column;
  }
  /* Los atajos arrancan bajo el título, alineados con las tarjetas de al lado,
     en vez de flotar centrados en el hueco que deja la columna más alta. */
  .cuidados-rapidos .atajos {
    align-content: start;
  }
  .cuidados-rapidos:last-child {
    grid-column: 1 / -1;
  }
  .atajos :global(button) {
    justify-content: flex-start;
    gap: var(--sc-espacio-2);
    padding: 0 var(--sc-espacio-3);
    border: none;
    border-radius: var(--sc-radio-md);
    min-height: 2.75rem;
    min-width: 0;
    background: var(--m3c-surface-container);
  }
  .atajos :global(button span) {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .atajos :global(button):hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }
  .atajos :global(svg) {
    flex-shrink: 0;
    color: var(--m3c-primary);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .tablero-hoy,
  :global(.carcasa:not([data-ancho='amplio'])) .energia-cuerpo {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.carcasa[data-ancho='compacto']) .componentes-disposicion,
  :global(.carcasa[data-ancho='compacto']) .secundarias,
  :global(.carcasa[data-ancho='compacto']) .atajos {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(:root[data-paper='true']) .protagonista {
    background: var(--m3c-surface-container);
  }
  .protagonista,
  .balance {
    container-type: inline-size;
  }
  @container (width < 26rem) {
    .energia-cuerpo {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (width < 23rem) {
    .componentes-disposicion {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
