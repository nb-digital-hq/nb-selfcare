<!-- @component Alta y edición de un contador de «Libre», con lo que hace falta para ver lo ganado. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { diaLocal } from '#lib/core/dia.ts';
  import { type Contador, libreCrear, libreEditar } from '#lib/core/ipc/index.ts';
  import {
    CLAVES_LIBRE,
    type ClaveLibre,
    claveLibre,
    medidaDe,
    unidadDe
  } from '#lib/core/libre.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  let {
    contador = null,
    oncerrar,
    onguardado
  }: {
    contador?: Contador | null;
    oncerrar: () => void;
    onguardado?: (id: number) => void;
  } = $props();

  const acciones = new Acciones();
  const hoy = diaLocal();
  const c = untrack(() => contador);
  let clave = $state<ClaveLibre>(c ? claveLibre(c.clave) : 'tobacco');
  let nombre = $state(c?.nombre ?? '');
  let desde = $state(c ? c.inicio.slice(0, 10) : hoy);
  let coste = $state<number | null>(c?.costeDiario ?? null);
  let unidades = $state<number | null>(c?.unidadesDiarias ?? null);
  let minutos = $state<number | null>(c?.minutosDiarios ?? null);
  let motivo = $state(c?.motivo ?? '');
  const medida = $derived(medidaDe(clave));

  /** Días completos desde una fecha: hoy es 0, sin depender del cambio de hora. */
  const hace = (dia: string) =>
    Math.max(
      0,
      Math.round((Date.parse(`${hoy}T12:00Z`) - Date.parse(`${dia}T12:00Z`)) / 86_400_000)
    );
  /** Sin tocar la fecha se conserva la hora exacta: el motor compara días transcurridos. */
  const haceDias = $derived(
    c && desde === c.inicio.slice(0, 10)
      ? Math.max(0, Math.floor((Date.now() - new Date(c.inicio).getTime()) / 86_400_000))
      : hace(desde)
  );
  const guardar = () =>
    acciones.hacer(async () => {
      const datos = {
        clave,
        nombre: clave === 'custom' ? nombre.trim() || null : null,
        haceDias,
        costeDiario: coste || null,
        unidadesDiarias: medida === 'unidades' ? unidades || null : null,
        minutosDiarios: medida === 'tiempo' ? minutos || null : null,
        motivo: motivo.trim() || null
      };
      if (c) {
        await libreEditar(c.id, datos);
        onguardado?.(c.id);
      } else onguardado?.(await libreCrear(datos));
      oncerrar();
    });
</script>

<Cajon titulo={c ? t.libre.editar : t.libre.nuevo} icono="libre" {oncerrar}>
  <form
    onsubmit={(e) => {
      e.preventDefault();
      void guardar();
    }}
  >
    {#if !c}
      <MenuSelector
        ancho
        rotulo={t.libre.que}
        bind:valor={clave}
        opciones={CLAVES_LIBRE.map((k) => ({ valor: k, etiqueta: textos.libres[k] }))}
      />
    {/if}
    {#if clave === 'custom'}
      <label
        >{t.libre.nombrePropio}<input
          bind:value={nombre}
          maxlength="40"
          required
          placeholder={t.libre.nombreEjemplo}
        /></label
      >
    {/if}
    {#if clave === 'alcohol'}
      <p class="alcohol"><Icon nombre="informacion" tamano={18} />{t.libre.alcohol}</p>
    {/if}
    <label>{t.libre.desde}<input type="date" bind:value={desde} max={hoy} required /></label>
    {#if medida === 'unidades'}
      <label
        >{t.libre.unidades[unidadDe(clave)]}<input
          type="number"
          bind:value={unidades}
          min="0"
          max="500"
          step="any"
        /></label
      >
    {:else if medida === 'tiempo'}
      <label
        >{t.libre.minutosAlDia}<input
          type="number"
          bind:value={minutos}
          min="0"
          max="1440"
          step="1"
        /></label
      >
    {/if}
    <label
      >{t.libre.costeAlDia}<input
        type="number"
        bind:value={coste}
        min="0"
        max="1000000000"
        step="any"
      /><small>{t.libre.opcional}</small></label
    >
    <label
      >{t.libre.porque}<textarea
        bind:value={motivo}
        maxlength="200"
        rows="3"
        placeholder={t.libre.porqueEjemplo}></textarea></label
    >
    <Boton type="submit" variante="primario" disabled={acciones.ocupado}
      >{textos.comun.guardar}</Boton
    >
  </form>
</Cajon>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  small {
    color: var(--m3c-on-surface-variant);
  }
  .alcohol {
    display: flex;
    gap: var(--sc-espacio-2);
    margin: 0;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--sc-aviso-fondo);
    font-size: var(--sc-texto-sm);
    line-height: 1.5;
  }
  .alcohol :global(svg) {
    flex: none;
    color: var(--sc-aviso);
  }
</style>
