<!--
  @component
  Los trece indicadores de una báscula de bioimpedancia: se ven en tarjetas
  tonales y se anotan en un cajón, con solo lo que muestre la báscula.
-->
<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { diaLegible, numero } from '#lib/core/dia.ts';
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
  /** Tres bloques de lectura: lo que pesa el cuerpo, su grasa y su metabolismo. */
  const BLOQUES: readonly { titulo: 'masa' | 'grasa' | 'metabolismo'; claves: readonly Clave[] }[] =
    [
      { titulo: 'masa', claves: ['pesoKg', 'musculoKg', 'masaMagraKg', 'huesoKg', 'aguaPct'] },
      { titulo: 'grasa', claves: ['grasaPct', 'grasaVisceral', 'imc', 'proteinaPct'] },
      {
        titulo: 'metabolismo',
        claves: ['metabolismoBasal', 'edadMetabolica', 'puntuacion', 'impedancia']
      }
    ];
  const campo = (clave: Clave) =>
    CAMPOS.find((c) => c.clave === clave) ?? { clave, unidad: '', decimales: 1 };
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
    <Boton type="button" onclick={() => (abierto = true)}
      ><Icon nombre="mas" tamano={17} />{t.composicion.anotar}</Boton
    >
  </div>
  {#if ultima}
    <p class="ayuda">{t.composicion.ultima(diaLegible(ultima.dia))}</p>
    <div class="bloques">
      {#each BLOQUES as bloque (bloque.titulo)}
        {@const total = bloque.claves.length + (bloque.titulo === 'metabolismo' ? 1 : 0)}
        <div class="bloque">
          <h3>{t.espacios.bloquesComposicion[bloque.titulo]}</h3>
          <div class="indicadores" data-total={total}>
            {#each bloque.claves as clave (clave)}
              {@const c = campo(clave)}
              {@const v = ultima.composicion[clave]}
              <div class="indicador">
                <small>{t.composicion.campos[clave]}</small>
                <strong class="tabular"
                  >{v === null ? '—' : numero(v, c.decimales)} <span>{c.unidad}</span></strong
                >
              </div>
            {/each}
            {#if bloque.titulo === 'metabolismo'}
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
            {/if}
          </div>
        </div>
      {/each}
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
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{textos.comun.guardar}</Boton
      >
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
  .bloques {
    container: composicion / inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    margin-top: var(--sc-espacio-3);
  }
  .bloque h3 {
    margin: 0 0 var(--sc-espacio-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .indicadores {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--sc-espacio-2);
  }
  @container composicion (min-width: 18rem) {
    .indicadores {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .indicadores[data-total='5'] > :last-child {
      grid-column: 1 / -1;
    }
  }
  @container composicion (min-width: 24rem) {
    .indicadores[data-total='5'] {
      grid-template-columns: repeat(6, minmax(0, 1fr));
    }
    .indicadores[data-total='5'] > :nth-child(-n + 3) {
      grid-column: span 2;
    }
    .indicadores[data-total='5'] > :nth-child(n + 4),
    .indicadores[data-total='5'] > :last-child {
      grid-column: span 3;
    }
  }
  @container composicion (min-width: 34rem) {
    .indicadores[data-total='4'] {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
  .indicador {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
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
