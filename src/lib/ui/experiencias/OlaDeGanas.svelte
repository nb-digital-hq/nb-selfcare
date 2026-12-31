<!--
  @component
  «Tengo ganas»: tres minutos viendo subir y bajar una ola. No hay que resistir nada ni
  existe un final malo; salir antes no registra nada.
-->
<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { libreGanas } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { menosMovimiento, RelojDeSesion } from '#lib/core/sesiones/reloj.svelte.ts';
  import { reloj } from '#lib/core/sesiones/secuencia.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import PantallaSesion from './PantallaSesion.svelte';
  import SesionHecha from './SesionHecha.svelte';

  let {
    id,
    nombre,
    motivo,
    oncerrar
  }: { id: number; nombre: string; motivo: string | null; oncerrar: () => void } = $props();
  const TOTAL = 180;
  const acciones = new Acciones();
  const quieto = menosMovimiento();
  let superada = $state(false);
  const tiempo = new RelojDeSesion(
    () => TOTAL,
    () => {}
  );
  const k = $derived(tiempo.transcurrido / TOTAL);
  /** La altura de la ola: sube deprisa, se mantiene un momento y baja despacio. */
  const altura = $derived(Math.sin(Math.min(1, k) ** 0.7 * Math.PI));
  onMount(() => tiempo.empezar());
  onDestroy(() => tiempo.pausar());

  const onda = $derived.by(() => {
    const p: string[] = [];
    const fase = quieto ? 0 : tiempo.transcurrido * 0.9;
    for (let x = 0; x <= 400; x += 8)
      p.push(
        `${x} ${(150 - altura * 95 + Math.sin(x / 42 + fase) * (4 + altura * 12)).toFixed(1)}`
      );
    return `M0 200L${p.join('L')}L400 200Z`;
  });
  const ganar = () =>
    acciones.hacer(async () => {
      await libreGanas(id);
      tiempo.pausar();
      superada = true;
    }, false);
</script>

<PantallaSesion
  titulo={t.libre.ola.titulo}
  avance={superada ? null : k}
  izquierda={nombre}
  derecha={k >= 1
    ? t.libre.ola.paso
    : t.sesion.restantes(reloj(Math.ceil(TOTAL - tiempo.transcurrido)))}
  {oncerrar}
>
  {#if superada}
    <SesionHecha resumen={t.libre.ola.gracias} />
  {:else}
    <svg class="ola" viewBox="0 0 400 200" preserveAspectRatio="none" aria-hidden="true"
      ><path d={onda} /></svg
    >
    <p class="cuerpo">{t.libre.ola.cuerpo}</p>
    <p class="consejo">{t.libre.ola.consejo(nombre)}</p>
    {#if motivo}<blockquote><span>{t.libre.recuerda}</span>«{motivo}»</blockquote>{/if}
  {/if}
  {#snippet mandos()}
    {#if superada}
      <Boton variante="primario" onclick={oncerrar}>{t.sesion.volver}</Boton>
    {:else}
      <Boton variante="primario" disabled={acciones.ocupado} onclick={() => void ganar()}
        >{t.libre.ola.superado}</Boton
      >
    {/if}
  {/snippet}
</PantallaSesion>

<style>
  .ola {
    flex: 1 1 auto;
    width: min(100%, 60rem);
    min-height: 0;
    max-height: 46vh;
    border-radius: var(--nb-radio-hero);
    background: var(--m3c-surface-container);
  }
  .ola path {
    fill: var(--m3c-primary);
  }
  p {
    margin: 0;
    max-width: 60ch;
    text-wrap: balance;
  }
  .cuerpo {
    font-size: var(--sc-texto-lg);
  }
  .consejo {
    color: var(--m3c-on-surface-variant);
  }
  blockquote {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    max-width: 50ch;
    margin: var(--sc-espacio-2) 0 0;
    font-weight: 600;
  }
  blockquote span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
    font-weight: 400;
  }
</style>
