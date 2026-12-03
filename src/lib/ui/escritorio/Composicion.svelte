<!--
  @component
  Los trece indicadores de una báscula de bioimpedancia: se ven en tarjetas
  tonales y se anotan en un cajón, con solo lo que muestre la báscula.
-->
<script lang="ts">
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { numero } from '#lib/core/dia.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  type Clave = Exclude<keyof ipc.Composicion, 'somatotipo'>;
  const CAMPOS: readonly { clave: Clave; unidad: string; decimales: number }[] = [
    { clave: 'pesoKg', unidad: 'kg', decimales: 1 },
    { clave: 'imc', unidad: '', decimales: 1 },
    { clave: 'grasaPct', unidad: '%', decimales: 1 },
    { clave: 'musculoKg', unidad: 'kg', decimales: 1 },
    { clave: 'aguaPct', unidad: '%', decimales: 1 },
    { clave: 'grasaVisceral', unidad: '', decimales: 0 },
    { clave: 'huesoKg', unidad: 'kg', decimales: 1 },
    { clave: 'proteinaPct', unidad: '%', decimales: 1 },
    { clave: 'metabolismoBasal', unidad: 'kcal', decimales: 0 },
    { clave: 'edadMetabolica', unidad: '', decimales: 0 },
    { clave: 'masaMagraKg', unidad: 'kg', decimales: 1 },
    { clave: 'puntuacion', unidad: '', decimales: 0 },
    { clave: 'impedancia', unidad: 'Ω', decimales: 0 }
  ];
  const acciones = new Acciones();
  const lista = new Recurso<ipc.ComposicionDia[]>();
  let abierto = $state(false);
  let borrador = $state<Record<string, string>>({});
  let somatotipo = $state<string>('');
  $effect(() => {
    void cambios.version;
    void lista.cargar(ipc.composiciones);
  });
  const ultima = $derived(lista.datos?.[0]);
  function guardar() {
    const n = (k: string) => {
      const v = borrador[k]?.trim().replace(',', '.');
      return v ? Number(v) : null;
    };
    const entero = (k: string) => {
      const v = n(k);
      return v === null ? null : Math.round(v);
    };
    const peso = n('pesoKg');
    if (peso === null) return;
    void acciones.hacer(async () => {
      await ipc.composicionGuardar({
        pesoKg: peso,
        imc: n('imc'),
        grasaPct: n('grasaPct'),
        musculoKg: n('musculoKg'),
        aguaPct: n('aguaPct'),
        grasaVisceral: entero('grasaVisceral'),
        huesoKg: n('huesoKg'),
        proteinaPct: n('proteinaPct'),
        metabolismoBasal: entero('metabolismoBasal'),
        edadMetabolica: entero('edadMetabolica'),
        masaMagraKg: n('masaMagraKg'),
        puntuacion: entero('puntuacion'),
        somatotipo: somatotipo || null,
        impedancia: entero('impedancia')
      });
      abierto = false;
      borrador = {};
    });
  }
</script>

<section class="panel">
  <div class="cabecera">
    <h2>{t.composicion.titulo}</h2>
    <button type="button" onclick={() => (abierto = true)}
      ><Icon nombre="mas" tamano={17} />{t.composicion.anotar}</button
    >
  </div>
  {#if ultima}
    <p class="ayuda">{t.composicion.ultima(ultima.dia)}</p>
    <div class="indicadores">
      {#each CAMPOS as c (c.clave)}
        {@const v = ultima.composicion[c.clave]}
        <div class="indicador">
          <small>{t.composicion.campos[c.clave]}</small>
          <strong class="tabular"
            >{v === null ? '—' : numero(v, c.decimales)} <span>{c.unidad}</span></strong
          >
        </div>
      {/each}
      <div class="indicador">
        <small>{t.composicion.somatotipo}</small>
        <strong
          >{ultima.composicion.somatotipo
            ? t.composicion.somatotipos[
                ultima.composicion.somatotipo as keyof typeof t.composicion.somatotipos
              ]
            : '—'}</strong
        >
      </div>
    </div>
  {:else}
    <p class="ayuda">{t.composicion.vacia}</p>
  {/if}
  <p class="ayuda">{textos.comun.estimacion}</p>
</section>

{#if abierto}
  <Cajon
    titulo={t.composicion.anotar}
    subtitulo={t.composicion.anotarSub}
    icono="cuerpo"
    oncerrar={() => (abierto = false)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        guardar();
      }}
    >
      <div class="campos">
        {#each CAMPOS as c (c.clave)}
          <label
            >{t.composicion.campos[c.clave]}{c.unidad ? ` (${c.unidad})` : ''}<input
              inputmode="decimal"
              class="tabular"
              required={c.clave === 'pesoKg'}
              value={borrador[c.clave] ?? ''}
              oninput={(e) => (borrador[c.clave] = e.currentTarget.value)}
            /></label
          >
        {/each}
      </div>
      <MenuSelector
        rotulo={t.composicion.somatotipo}
        bind:valor={somatotipo}
        opciones={[
          { valor: '', etiqueta: '—' },
          ...Object.entries(t.composicion.somatotipos).map(([valor, etiqueta]) => ({
            valor,
            etiqueta
          }))
        ]}
      />
      <button class="primario" disabled={acciones.ocupado}>{textos.comun.guardar}</button>
    </form>
  </Cajon>
{/if}

<style>
  .cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .cabecera h2 {
    margin: 0;
  }
  .indicadores {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9rem, 1fr));
    gap: var(--sc-espacio-2);
    margin-top: var(--sc-espacio-3);
  }
  .indicador {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container-high);
  }
  .indicador small,
  .indicador span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .indicador strong {
    font-size: var(--sc-texto-lg);
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
</style>
