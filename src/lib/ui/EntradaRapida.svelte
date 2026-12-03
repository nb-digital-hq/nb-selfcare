<script lang="ts">
  import { onMount } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { textosExtra } from '#lib/i18n/sincronizacion.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { numero } from '#lib/core/dia.ts';
  import Icon from './Icon.svelte';
  import Cajon from './Cajon.svelte';
  import Segmentado from './Segmentado.svelte';
  /**
   * Registro desde cualquier vista en el cajón lateral de la suite (Arquetipo 8):
   * tres modos —Comida, Agua, Peso— y la frase libre de siempre en Comida
   * («agua 500» o «peso 72,4» también se reconocen escritos ahí).
   */
  let { oncerrar }: { oncerrar: () => void } = $props();
  const t = $derived(textosExtra().rapida);
  const acciones = new Acciones();
  let modo = $state<'comida' | 'agua' | 'peso'>('comida');
  let cantidad = $state('');
  let texto = $state('');
  let propuestas = $state<ipc.Propuesta[]>([]);
  const hora = new Date().getHours();
  let comida = $state<keyof typeof textos.comidas>(
    hora < 11 ? 'breakfast' : hora < 16 ? 'lunch' : hora < 21 ? 'dinner' : 'snack'
  );
  const numeroDe = (s: string) => Number(s.replace(',', '.'));
  const tipo = $derived.by(() => {
    if (modo !== 'comida') {
      const valor = numeroDe(cantidad.trim());
      return Number.isFinite(valor) && valor > 0 ? { clase: modo, valor } : null;
    }
    const limpio = texto.trim().toLowerCase();
    const agua = limpio.match(/^(?:agua|water|água)\s+(\d{2,4})\s*(?:ml)?$/u);
    if (agua?.[1]) return { clase: 'agua' as const, valor: numeroDe(agua[1]) };
    const peso = limpio.match(/^(?:peso|weight)\s+(\d{2,3}(?:[.,]\d{1,2})?)\s*(?:kg)?$/u);
    if (peso?.[1]) return { clase: 'peso' as const, valor: numeroDe(peso[1]) };
    return limpio.length > 1 ? { clase: 'comida' as const, valor: 0 } : null;
  });
  let pedido = 0;
  $effect(() => {
    const frase = texto.trim();
    if (tipo?.clase !== 'comida') {
      propuestas = [];
      return;
    }
    const este = ++pedido;
    const espera = setTimeout(() => {
      void ipc
        .comidaProponer(frase)
        .then((p) => {
          if (este === pedido) propuestas = p;
        })
        .catch(() => {
          if (este === pedido) propuestas = [];
        });
    }, 220);
    return () => clearTimeout(espera);
  });
  const total = $derived(propuestas.reduce((s, p) => s + p.kcal, 0));
  let campo: HTMLInputElement | undefined = $state();
  onMount(() => campo?.focus());
  async function guardar() {
    const actual = tipo;
    if (!actual) return;
    await acciones.hacer(async () => {
      if (actual.clase === 'agua') await ipc.comidaBeber(actual.valor);
      else if (actual.clase === 'peso') await ipc.cuerpoPesar(actual.valor);
      else await ipc.comidaRegistrarFrase(texto.trim(), comida);
      oncerrar();
    });
  }
</script>

<Cajon titulo={t.titulo} icono="mas" {oncerrar}>
  <form
    onsubmit={(e) => {
      e.preventDefault();
      void guardar();
    }}
  >
    <Segmentado
      opciones={[
        { valor: 'comida', etiqueta: textos.nav.comida },
        { valor: 'agua', etiqueta: textos.ui.agua },
        { valor: 'peso', etiqueta: textos.ui.peso }
      ]}
      valor={modo}
      onchange={(v) => (modo = v)}
      etiqueta={t.titulo}
    />
    {#if modo === 'comida'}
      <label class="campo-frase">
        <span class="sr-only">{t.titulo}</span>
        <input
          bind:this={campo}
          bind:value={texto}
          maxlength="200"
          placeholder={t.marcador}
          autocomplete="off"
        />
      </label>
    {:else}
      <label class="campo-cantidad">
        <span>{modo === 'agua' ? textos.ui.agua : textos.ui.peso}</span>
        <span class="con-unidad">
          <input
            bind:this={campo}
            bind:value={cantidad}
            inputmode="decimal"
            maxlength="7"
            autocomplete="off"
          />
          <small>{modo === 'agua' ? textos.unidades.ml : textos.unidades.kg}</small>
        </span>
      </label>
    {/if}
    {#if tipo?.clase === 'comida'}
      <div class="momentos" role="group" aria-label={textos.ui.momento}>
        {#each Object.entries(textos.comidas) as [clave, nombre]}<button
            type="button"
            class:seleccionado={comida === clave}
            aria-pressed={comida === clave}
            onclick={() => (comida = clave as keyof typeof textos.comidas)}>{nombre}</button
          >{/each}
      </div>
      <ul class="propuestas" aria-live="polite">
        {#each propuestas as p}
          <li>
            <span>{p.alimento?.nombre ?? p.leido.termino}</span>
            <small
              >{numero(p.leido.gramos)}
              {textos.unidades.g} · {numero(p.kcal)}
              {textos.unidades.kcal}</small
            >
          </li>
        {/each}
        {#if propuestas.some((p) => !p.alimento)}<li class="nota">{t.sinCoincidencia}</li>{/if}
      </ul>
    {:else if tipo && modo === 'comida'}
      <p class="resumen" aria-live="polite">
        {(tipo.clase === 'agua' ? t.agua : t.peso).replace('{n}', numero(tipo.valor, 1))}
      </p>
    {/if}
    <footer>
      {#if modo === 'comida'}<small>{t.ayuda}</small>{:else}<span class="hueco"></span>{/if}
      {#if tipo?.clase === 'comida' && total > 0}<strong
          >{numero(total)} {textos.unidades.kcal}</strong
        >{/if}
      <button type="button" class="contorno" onclick={oncerrar}>{textos.comun.cancelar}</button>
      <button class="primario" disabled={!tipo || acciones.ocupado}>{t.guardar}</button>
    </footer>
  </form>
</Cajon>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .campo-frase input {
    width: 100%;
    min-height: 2.75rem;
  }
  .campo-cantidad {
    gap: var(--sc-espacio-2);
  }
  .con-unidad {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .con-unidad input {
    max-width: 8rem;
  }
  .con-unidad small {
    color: var(--m3c-on-surface-variant);
  }
  .momentos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .momentos button.seleccionado {
    border-color: transparent;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .propuestas {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--sc-espacio-1);
  }
  .propuestas li {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--nb-radio-md, var(--sc-radio-md));
    background: var(--m3c-surface-container);
  }
  .propuestas small,
  .nota,
  footer small {
    color: var(--m3c-on-surface-variant);
  }
  .propuestas .nota {
    background: none;
    font-size: var(--sc-texto-sm);
  }
  .resumen {
    margin: 0;
    font-size: var(--sc-texto-lg);
  }
  footer {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
    border-top: 1px solid var(--m3c-outline-variant);
    padding-top: var(--sc-espacio-3);
  }
  footer small,
  .hueco {
    flex: 1;
  }
</style>
