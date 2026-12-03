<!--
  @component
  La pregunta de permiso cuando NB Hub pide acceso a la frecuencia de las
  copias. Vive en la capa global: aparece esté donde esté la persona.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { ScError } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';

  let estado = $state<ipc.EstadoEnlaceHub | null>(null);
  let ocupado = $state(false);
  let vivo = false;
  async function cargar() {
    const e = await ipc.hubEstado();
    if (vivo) estado = e;
  }
  onMount(() => {
    vivo = true;
    let soltar: (() => void) | undefined;
    void ipc
      .alCambiarHub(() => void cargar().catch(() => {}))
      .then((s) => (vivo ? (soltar = s) : s()));
    void cargar().catch(() => {});
    return () => {
      vivo = false;
      soltar?.();
    };
  });
  async function responder(permitir: boolean) {
    const id = estado?.pendiente?.id;
    if (!id || ocupado) return;
    ocupado = true;
    try {
      await ipc.hubResponder(id, permitir);
    } catch (causa) {
      if (!(causa instanceof ScError && causa.code === 'CANCELLED')) notificar.error(t.hub.fallo);
    } finally {
      ocupado = false;
      await cargar().catch(() => {});
    }
  }
</script>

<DialogoConfirmar
  abierto={Boolean(estado?.pendiente)}
  titulo={t.hub.solicitud}
  mensaje={t.hub.alcance(estado?.pendiente?.cambiar ?? false, estado?.pendiente?.observar ?? false)}
  textoConfirmar={t.hub.permitir}
  {ocupado}
  onconfirmar={() => void responder(true)}
  oncerrar={() => void responder(false)}
/>
