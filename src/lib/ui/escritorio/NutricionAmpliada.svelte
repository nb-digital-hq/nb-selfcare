<!--
  @component
  La nutrición ampliada de Comida: el menú sugerido del día, el ayudante para
  completar lo que falta, el banco semanal de calorías y las vitaminas y
  minerales con el nivel de procesamiento (NOVA) del día.
-->
<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import type { Totales } from '#lib/core/ipc/index.ts';
  import { comidaRegistrar } from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textos, idioma } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import FilaMovimiento from '#lib/ui/FilaMovimiento.svelte';
  import { goto } from '$app/navigation';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import { REFERENCIAS_DIARIAS } from './referencias';

  let { totales, momento }: { totales: Totales; momento: string } = $props();
  const acciones = new Acciones();
  const menu = new Recurso<ipc.MenuSugerido>();
  const UNIDAD: Record<string, string> = $derived({
    proteina: textos.unidades.g,
    fibra: textos.unidades.g,
    potasio: textos.unidades.mg,
    magnesio: textos.unidades.mg
  });
  const ayuda = new Recurso<ipc.AyudaNutriente[]>();
  const banco = new Recurso<ipc.BancoSemanal>();
  $effect(() => {
    void cambios.version;
    void menu.cargar(ipc.cocinaMenu);
    void ayuda.cargar(ipc.cocinaAyudante);
    void banco.cargar(ipc.cocinaBanco);
  });
  const diaCorto = (d: string) =>
    new Intl.DateTimeFormat(idioma(), { weekday: 'narrow' }).format(new Date(`${d}T12:00:00`));
  const kcalTotal = $derived(totales.kcalPocoProcesado + totales.kcalUltraprocesado);
  const ultra = $derived(
    kcalTotal > 0 ? Math.round((totales.kcalUltraprocesado / kcalTotal) * 100) : 0
  );
</script>

<div class="nutricion">
  <section class="panel menu">
    <h2><Icon nombre="cocina" tamano={20} />{t.nutricion.menu}</h2>
    <EstadoCarga
      cargando={menu.cargando && !menu.datos}
      fallo={menu.fallo}
      reintentar={() => void menu.cargar(ipc.cocinaMenu)}
    />
    {#if menu.datos}
      <p class="ayuda tabular">
        {t.nutricion.menuSub(
          numero(menu.datos.kcal),
          numero(menu.datos.metaKcal),
          numero(menu.datos.proteina)
        )}
      </p>
      {#each menu.datos.comidas as r (r.id)}
        <FilaMovimiento
          titulo={r.nombre}
          subtitulo={textos.comidas[r.momento as keyof typeof textos.comidas]}
          valor={`${numero(r.kcal)} ${textos.unidades.kcal}`}
          metaDerecha={`${numero(r.proteina, 1)} ${textos.unidades.g}`}
          onClick={() => void goto('/comida?vista=cocina')}
        >
          {#snippet icono()}<Icon nombre="cocina" tamano={18} />{/snippet}
        </FilaMovimiento>
      {/each}
    {/if}
  </section>

  <section class="panel falta">
    <h2><Icon nombre="metas" tamano={20} />{t.nutricion.ayudante}</h2>
    <EstadoCarga
      cargando={ayuda.cargando && !ayuda.datos}
      fallo={ayuda.fallo}
      reintentar={() => void ayuda.cargar(ipc.cocinaAyudante)}
    />
    {#if ayuda.datos}
      <div class="grupos">
        {#each ayuda.datos as a (a.nutriente)}
          <div class="grupo">
            <h3>
              {t.nutricion.falta(
                t.nutrientes[a.nutriente as keyof typeof t.nutrientes].replace(/ \(.*\)$/, ''),
                `${numero(a.falta)} ${UNIDAD[a.nutriente] ?? ''}`.trim()
              )}
            </h3>
            {#each a.opciones as o (o.alimentoId)}
              <div class="fila">
                <span
                  >{o.nombre}
                  <small class="tabular"
                    >· {numero(o.gramos)}
                    {textos.unidades.g} · {numero(o.kcal)}
                    {textos.unidades.kcal} · {t.nutricion.cubre(numero(o.parte))}</small
                  ></span
                >
                <Boton
                  type="button"
                  disabled={acciones.ocupado}
                  onclick={() =>
                    void acciones.hacer(() => comidaRegistrar(o.alimentoId, o.gramos, momento))}
                  >{textos.comun.registrar}</Boton
                >
              </div>
            {/each}
          </div>
        {:else}
          <p class="ayuda">{t.nutricion.todoCubierto}</p>
        {/each}
      </div>
    {/if}
  </section>

  <section class="panel banco">
    <h2><Icon nombre="plan" tamano={20} />{t.nutricion.banco}</h2>
    <EstadoCarga
      cargando={banco.cargando && !banco.datos}
      fallo={banco.fallo}
      reintentar={() => void banco.cargar(ipc.cocinaBanco)}
    />
    {#if banco.datos}
      {@const b = banco.datos}
      {@const maximo = Math.max(...b.dias.map((d) => Math.max(d.meta, d.consumido)), 1)}
      <p class="ayuda tabular">
        {t.nutricion.bancoSub(numero(b.consumido), numero(b.metaSemana), numero(b.porDiaRestante))}
      </p>
      <div class="barras" role="img" aria-label={t.nutricion.banco}>
        {#each b.dias as d (d.dia)}
          <div
            class="barra"
            title={`${d.dia}: ${numero(d.consumido)} / ${numero(d.meta)} ${textos.unidades.kcal}`}
          >
            <div class="pista-v">
              <span class="meta" style:bottom={`${(d.meta / maximo) * 100}%`}></span>
              <span
                class="relleno"
                class:pasado={d.pasado}
                style:height={`${(d.consumido / maximo) * 100}%`}
              ></span>
            </div>
            <small>{diaCorto(d.dia)}</small>
          </div>
        {/each}
      </div>
    {/if}
  </section>

  <section class="panel vitaminas">
    <h2><Icon nombre="lista" tamano={20} />{t.nutricion.micros}</h2>
    {#each REFERENCIAS_DIARIAS as r (r.clave)}
      {@const valor = totales[r.clave]}
      <div class="micro">
        <span>{t.nutrientes[r.clave]}</span>
        <span class="tabular">{numero(valor, 1)} / {numero(r.referencia)} {r.unidad}</span>
        <div class="pista">
          <span
            class="relleno-h"
            class:limite={r.maximo}
            style:width={`${Math.min(100, (valor / r.referencia) * 100)}%`}
          ></span>
        </div>
      </div>
    {/each}
    <h3>{t.nutricion.nova}</h3>
    <p class="ayuda tabular">{kcalTotal > 0 ? t.nutricion.novaSub(ultra) : t.nutricion.sinNova}</p>
    <p class="ayuda">{t.nutricion.referencias}</p>
  </section>
</div>

<style>
  /* Un rectángulo partido en tarjetas: el menú y el banco a la izquierda, las
     vitaminas a su lado con el mismo alto, y lo que falta a todo el ancho, con
     un nutriente por columna.
     Como lista en media pantalla dejaba la otra mitad vacía. */
  .nutricion {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    grid-template-areas:
      'menu vitaminas'
      'banco vitaminas'
      'falta falta';
    gap: var(--sc-espacio-4);
  }
  .menu {
    grid-area: menu;
  }
  .banco {
    grid-area: banco;
  }
  .vitaminas {
    grid-area: vitaminas;
  }
  .falta {
    grid-area: falta;
  }
  .grupo .fila {
    flex-wrap: nowrap;
  }
  .grupos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(24rem, 1fr));
    gap: 0 var(--sc-espacio-5);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  h3 {
    font-size: var(--sc-texto-sm);
    margin: var(--sc-espacio-3) 0 var(--sc-espacio-1);
  }
  small {
    color: var(--m3c-on-surface-variant);
  }
  .barras {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: var(--sc-espacio-2);
    height: 9rem;
  }
  .barra {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sc-espacio-1);
  }
  .pista-v {
    position: relative;
    flex: 1;
    width: 100%;
    max-width: 1.75rem;
  }
  .pista-v .relleno {
    position: absolute;
    bottom: 0;
    left: 0;
    right: 0;
    border-radius: var(--nb-radio-xs) var(--nb-radio-xs) 0 0;
    background: color-mix(in srgb, var(--m3c-primary) 45%, transparent);
  }
  .pista-v .relleno.pasado {
    background: var(--m3c-primary);
  }
  .pista-v .meta {
    position: absolute;
    left: -2px;
    right: -2px;
    border-top: 2px dashed var(--m3c-on-surface-variant);
  }
  .micro {
    grid-template-columns: minmax(0, 1fr) auto;
    display: grid;
    gap: 0.25rem var(--sc-espacio-3);
    padding: var(--sc-espacio-1) 0;
    font-size: var(--sc-texto-sm);
  }
  .pista {
    grid-column: 1 / -1;
    height: 0.3rem;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-surface) 10%, transparent);
    overflow: hidden;
  }
  .relleno-h {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
  }
  .relleno-h.limite {
    background: var(--m3c-tertiary);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .nutricion {
    grid-template-columns: 1fr;
    grid-template-areas: 'menu' 'falta' 'banco' 'vitaminas';
  }
  .nutricion > :global(.panel) {
    margin-bottom: 0;
  }
</style>
