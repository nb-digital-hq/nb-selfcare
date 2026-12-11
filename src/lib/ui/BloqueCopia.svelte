<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import { tick } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import {
    copiaElegir,
    copiaExportar,
    copiaRestaurar,
    type Inspeccion
  } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { onMount } from 'svelte';
  import * as escritorio from '#lib/core/ipc/escritorio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEscritorio as te } from '#lib/i18n/escritorio/index.ts';
  import DialogoConfirmar from './DialogoConfirmar.svelte';
  import MenuSelector from './MenuSelector.svelte';
  const acciones = new Acciones();
  /*
   * Una sola tarjeta, igual que NB Sound: crear una copia, restaurar y las copias
   * automáticas. Su frecuencia es el recurso que comparte NB Hub (cambio contra la
   * revisión vista; si el Hub la cambió antes, se muestra lo que dejó él).
   */
  let frecuencia = $state<escritorio.FrecuenciaCopia | null>(null);
  onMount(() => {
    let soltar: (() => void) | undefined;
    let vivo = true;
    void escritorio
      .copiaFrecuenciaEstado()
      .then((f) => vivo && (frecuencia = f))
      .catch(() => {});
    void escritorio
      .alCambiarFrecuencia((f) => {
        if (f) frecuencia = f;
      })
      .then((s) => (vivo ? (soltar = s) : s()));
    return () => {
      vivo = false;
      soltar?.();
    };
  });
  function cambiarFrecuencia(dias: number) {
    const actual = frecuencia;
    if (!actual) return;
    void acciones.hacer(async () => {
      const r = await escritorio.copiaFrecuencia(dias, actual.revision);
      frecuencia = r.frecuencia;
      if (r.resultado === 'conflicto') notificar.informacion(te.ajustes.frecuenciaConflicto);
    }, false);
  }
  let copia = $state<Inspeccion | null>(null);
  let confirmar = $state(false);
  let botonElegir: HTMLButtonElement | undefined = $state();

  async function restaurarElegida() {
    await acciones.hacer(async () => {
      try {
        await copiaRestaurar();
      } finally {
        // La selección es de un solo uso y el aviso debe quedar fuera del modal.
        copia = null;
        confirmar = false;
        await tick();
      }
    });
    // Acciones habilita el selector al terminar; antes de ese cambio no acepta foco.
    await tick();
    if (botonElegir?.isConnected) botonElegir.focus();
  }
</script>

<section class="panel copia">
  <h3>{textos.ui.copias}</h3>
  <p class="ayuda">{textos.ui.copiaPrivada}</p>
  <div class="acciones">
    <Boton
      type="button"
      variante="contorno"
      disabled={acciones.ocupado}
      onclick={() =>
        void acciones.hacer(async () => {
          await copiaExportar();
        }, false)}>{te.ajustes.crearCopia}</Boton
    ><Boton
      bind:elemento={botonElegir}
      type="button"
      variante="contorno"
      disabled={acciones.ocupado}
      onclick={() =>
        void acciones.hacer(async () => {
          copia = await copiaElegir();
        }, false)}>{te.ajustes.restaurarCopia}</Boton
    >
  </div>
  {#if copia}<div class="resultado">
      <strong>{copia.perfil ?? textos.app.nombre}</strong>
      <p>
        {textos.ui.origen}: {copia.origen === 'mobile' ? textos.ui.mobile : textos.ui.desktop} · {textos
          .ui.registros}: {copia.registros}
      </p>
      <p>{textos.ui.restaurarAviso}</p>
      <Boton
        type="button"
        class="peligro"
        disabled={acciones.ocupado}
        onclick={() => (confirmar = true)}>{textos.ui.restaurar}</Boton
      >
    </div>{/if}
  {#if frecuencia}
    <div class="ajuste">
      <span class="rotulo">
        <strong>{te.ajustes.frecuencia}</strong>
        <small>{te.ajustes.frecuenciaSub}</small>
      </span>
      <MenuSelector
        opciones={[
          { valor: 0, etiqueta: te.ajustes.nunca },
          { valor: 1, etiqueta: te.ajustes.diaria },
          { valor: 7, etiqueta: te.ajustes.semanal },
          { valor: 30, etiqueta: te.ajustes.mensual }
        ]}
        valor={frecuencia.cadaDias}
        ariaLabel={te.ajustes.frecuencia}
        deshabilitado={acciones.ocupado}
        controlado
        onchange={(v) => cambiarFrecuencia(v)}
      />
    </div>
  {/if}
</section>
<DialogoConfirmar
  abierto={confirmar}
  titulo={textos.ui.restaurar}
  mensaje={textos.ui.restaurarAviso}
  textoConfirmar={textos.ui.restaurar}
  destructivo
  ocupado={acciones.ocupado}
  oncerrar={() => (confirmar = false)}
  onconfirmar={() => void restaurarElegida()}
/>

<style>
  .copia h3 {
    margin: 0 0 var(--ns-espacio-2);
  }
  .ajuste {
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
    margin-top: var(--ns-espacio-4);
    padding-top: var(--ns-espacio-4);
    border-top: 1px solid var(--m3c-outline-variant);
  }
  .rotulo {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
  }
  .rotulo small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }
</style>
