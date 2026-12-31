<!--
  @component
  «Libre»: lo que la persona está dejando. A la izquierda, cuánto lleva y lo que ya ganó;
  a la derecha, lo que recupera su cuerpo y los hitos. Empezar de nuevo no borra nada.
-->
<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { diaLegible, numero } from '#lib/core/dia.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { beneficiosDe, claveLibre, HITOS, partes, progreso, unidadDe } from '#lib/core/libre.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { localeActual } from '#lib/i18n/idioma.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Anillo from '#lib/ui/Anillo.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import EditorLibre from '#lib/ui/experiencias/EditorLibre.svelte';
  import { escribirCorto, escribirFalta, escribirLapso } from '#lib/ui/experiencias/lapsos.ts';
  import OlaDeGanas from '#lib/ui/experiencias/OlaDeGanas.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';

  const recurso = new Recurso<ipc.ResumenCuidado>();
  const acciones = new Acciones();
  let elegido = $state<number | null>(null);
  let editor = $state<'nuevo' | 'editar' | null>(null);
  let ola = $state(false);
  let reiniciar = $state(false);
  let ahora = $state(new Date());

  $effect(() => {
    void cambios.version;
    void recurso.cargar(ipc.cuidadoResumen);
  });
  // Un contador recién creado o reiniciado se mide contra este momento, no contra el último latido.
  $effect(() => {
    if (recurso.datos) ahora = new Date();
  });
  onMount(() => {
    const cada = setInterval(() => (ahora = new Date()), 15_000);
    return () => clearInterval(cada);
  });
  onDestroy(() => recurso.cancelar());

  const contadores = $derived(recurso.datos?.contadores ?? []);
  const c = $derived(contadores.find((x) => x.id === elegido) ?? contadores[0] ?? null);
  const p = $derived(c ? progreso(c, ahora) : null);
  const nombreDe = (x: ipc.Contador) => x.nombre ?? textos.libres[claveLibre(x.clave)];
  const beneficios = $derived(c ? beneficiosDe(c.clave) : []);

  // Un hito se celebra una vez, al verlo: el motor recuerda cuáles ya se dijeron.
  const celebrando = new Set<number>();
  $effect(() => {
    if (!c || !p || p.hitos <= c.hitosCelebrados || celebrando.has(c.id)) return;
    const id = c.id;
    celebrando.add(id);
    void ipc
      .libreCelebrar(id)
      .then((dias) => {
        if (dias !== null) notificar.exito(t.libre.hito(escribirLapso(dias * 86_400)));
      })
      .catch(() => {})
      .finally(() => celebrando.delete(id));
  });
  /** Sin moneda, que la persona no dice cuál usa; con céntimos solo si son cifras pequeñas. */
  const dinero = (n: number) =>
    new Intl.NumberFormat(localeActual(), {
      minimumFractionDigits: n < 1000 ? 2 : 0,
      maximumFractionDigits: n < 1000 ? 2 : 0
    }).format(n);
</script>

<div class="cabecera-vista">
  <div>
    <h1>{t.libre.titulo}</h1>
    <p class="subtitulo">{t.libre.sub}</p>
  </div>
  {#if contadores.length}<Boton icono="mas" onclick={() => (editor = 'nuevo')}
      >{t.libre.nuevo}</Boton
    >{/if}
</div>

<EstadoCarga
  cargando={recurso.cargando && !recurso.datos}
  fallo={recurso.fallo}
  reintentar={() => void recurso.cargar(ipc.cuidadoResumen)}
/>
{#if recurso.datos && (!c || !p)}
  <section class="panel vacio">
    <EstadoVacio titulo={t.libre.vacioTitulo} texto={t.libre.vacio} icono="libre" />
    <Boton variante="primario" icono="mas" onclick={() => (editor = 'nuevo')}>{t.libre.nuevo}</Boton
    >
  </section>
{:else if c && p}
  {@const va = partes(p.racha)}
  {#if contadores.length > 1}
    <div class="selector">
      <Segmentado
        etiqueta={t.libre.contadores}
        valor={c.id}
        opciones={contadores.map((x) => ({ valor: x.id, etiqueta: nombreDe(x) }))}
        onchange={(id) => (elegido = id)}
      />
    </div>
  {/if}
  <div class="libre">
    <div class="columna">
      <section class="panel principal" aria-labelledby="titulo-contador">
        <div class="cabeza">
          <h2 id="titulo-contador">{nombreDe(c)}</h2>
          <div class="acciones">
            <Boton
              icono="editar"
              aria-label={t.libre.editar}
              title={t.libre.editar}
              onclick={() => (editor = 'editar')}
            />
            <BotonEliminar
              eliminar={() => ipc.libreQuitar(c.id, true)}
              archivar={() => ipc.libreQuitar(c.id, false)}
            />
          </div>
        </div>
        <div class="racha">
          <div class="anillo">
            <Anillo
              valor={p.avance * 100}
              etiqueta={p.proximo === null
                ? t.libre.todos
                : t.libre.proximo(escribirLapso(p.proximo), escribirCorto(p.proximo - p.racha))}
              texto={numero(va.dias)}
              unidad={t.libre.dias(va.dias)}
            />
          </div>
          <div class="textos">
            <p class="tabular reloj">{escribirCorto(p.racha)}</p>
            <p>
              {p.proximo === null
                ? t.libre.todos
                : t.libre.proximo(escribirLapso(p.proximo), escribirCorto(p.proximo - p.racha))}
            </p>
            <p class="ayuda">{t.libre.rachaDesde(diaLegible(c.inicio.slice(0, 10)))}</p>
          </div>
        </div>
        {#if c.motivo}<blockquote>{t.libre.cita(c.motivo)}</blockquote>{/if}
        <div class="acciones">
          <Boton variante="primario" onclick={() => (ola = true)}>{t.libre.tengoGanas}</Boton>
          <Boton onclick={() => (reiniciar = true)}>{t.libre.empiezaDeNuevo}</Boton>
        </div>
      </section>

      <section class="panel" aria-labelledby="titulo-ganado">
        <h2 id="titulo-ganado">{t.libre.ganado}</h2>
        <dl class="logros">
          {#if p.dinero !== null}<div>
              <dt>{t.libre.dinero}</dt>
              <dd class="tabular">{dinero(p.dinero)}</dd>
            </div>{/if}
          {#if p.unidades !== null}<div>
              <dt>{t.libre.evitado}</dt>
              <dd class="tabular">
                {t.libre.evitados[unidadDe(c.clave)](numero(Math.floor(p.unidades)))}
              </dd>
            </div>{/if}
          {#if p.minutos !== null}<div>
              <dt>{t.libre.tiempo}</dt>
              <dd class="tabular">{escribirCorto(p.minutos * 60)}</dd>
            </div>{/if}
          <div>
            <dt>{t.libre.mejor}</dt>
            <dd class="tabular">{escribirCorto(p.mejor)}</dd>
          </div>
          <div>
            <dt>{t.libre.total}</dt>
            <dd class="tabular">{escribirCorto(p.total)}</dd>
          </div>
          <div>
            <dt>{t.libre.ganas}</dt>
            <dd class="tabular">{numero(c.ganasSuperadas)}</dd>
          </div>
        </dl>
      </section>
    </div>

    <div class="columna">
      {#if beneficios.length}
        <section class="panel" aria-labelledby="titulo-cuerpo">
          <h2 id="titulo-cuerpo">{t.libre.cuerpo}</h2>
          <p class="ayuda">{t.libre.cuerpoSub}</p>
          <ol class="beneficios">
            {#each beneficios as [cuando, clave] (clave)}
              {@const ya = p.racha >= cuando}
              <li class:ya>
                <span class="marca" aria-hidden="true"
                  >{#if ya}<Icon nombre="comprobado" tamano={14} />{/if}</span
                >
                <div>
                  <strong>{escribirLapso(cuando)}</strong>
                  <small
                    >{ya
                      ? t.libre.alcanzado
                      : t.libre.faltan(escribirFalta(cuando - p.racha))}</small
                  >
                  <p>{t.libre.beneficios[clave]}</p>
                </div>
              </li>
            {/each}
          </ol>
          <p class="ayuda">{t.libre.fuentes}</p>
        </section>
      {/if}
      <section class="panel" aria-labelledby="titulo-hitos">
        <h2 id="titulo-hitos">{t.libre.hitos}</h2>
        <p class="ayuda">{t.libre.hitosSub(p.hitos, HITOS.length)}</p>
        <ul class="hitos">
          {#each HITOS as h (h)}
            <li class:ya={p.racha >= h}>
              {#if p.racha >= h}<Icon nombre="comprobado" tamano={14} />{/if}{escribirLapso(h)}
            </li>
          {/each}
        </ul>
      </section>
    </div>
  </div>

  {#if ola}<OlaDeGanas
      id={c.id}
      nombre={c.nombre ?? nombreDe(c).toLocaleLowerCase()}
      motivo={c.motivo}
      oncerrar={() => (ola = false)}
    />{/if}
  <DialogoConfirmar
    abierto={reiniciar}
    titulo={t.libre.empiezaDeNuevo}
    mensaje={t.libre.reiniciarCuerpo}
    textoConfirmar={t.libre.empiezaDeNuevo}
    ocupado={acciones.ocupado}
    oncerrar={() => (reiniciar = false)}
    onconfirmar={() =>
      void acciones.hacer(async () => {
        await ipc.libreReiniciar(c.id);
        reiniciar = false;
      })}
  />
{/if}
{#if editor}<EditorLibre
    contador={editor === 'editar' ? c : null}
    oncerrar={() => (editor = null)}
    onguardado={(id) => (elegido = id)}
  />{/if}

<style>
  .vacio {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding-block: var(--sc-espacio-7);
  }
  .selector {
    margin-bottom: var(--sc-espacio-4);
  }
  .libre {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sc-espacio-4);
    align-items: start;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .libre {
    grid-template-columns: minmax(0, 1fr);
  }
  .columna {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    min-width: 0;
  }
  .columna .panel {
    margin: 0;
  }
  .principal {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .cabeza {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .cabeza h2 {
    margin: 0;
    font-size: var(--sc-texto-xl);
  }
  .racha {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-5);
  }
  .anillo {
    --anillo-tamano: 10rem;
  }
  .textos {
    flex: 1 1 14rem;
  }
  .textos p {
    margin: 0 0 var(--sc-espacio-1);
  }
  .reloj {
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
  }
  blockquote {
    margin: 0;
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
    font-weight: 500;
  }
  .logros {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
    gap: var(--sc-espacio-2);
    margin: 0;
  }
  .logros div {
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  dt {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  dd {
    margin: var(--sc-espacio-1) 0 0;
    font-size: var(--sc-texto-lg);
    font-weight: 650;
  }
  ol,
  .hitos {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .beneficios li {
    display: grid;
    grid-template-columns: 1.5rem 1fr;
    gap: var(--sc-espacio-3);
    padding-bottom: var(--sc-espacio-4);
    color: var(--m3c-on-surface-variant);
  }
  .beneficios li.ya {
    color: var(--m3c-on-surface);
  }
  .beneficios p {
    margin: var(--sc-espacio-1) 0 0;
    line-height: 1.5;
  }
  .beneficios small {
    margin-left: var(--sc-espacio-2);
    color: var(--m3c-on-surface-variant);
  }
  .marca {
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    border: 2px solid var(--m3c-outline-variant);
    border-radius: 50%;
  }
  .ya .marca {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .hitos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .hitos li {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--nb-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .hitos li.ya {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }
</style>
