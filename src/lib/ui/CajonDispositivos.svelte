<!--
  @component
  El cajón «Dispositivos» de la barra superior, como el de NB Sound: el teléfono
  vinculado, su interruptor y los cambios que hay que revisar.
-->
<script lang="ts">
  import { textos } from '#lib/i18n/index.ts';
  import BloqueTelefono from './BloqueTelefono.svelte';
  import Cajon from './Cajon.svelte';

  let { oncerrar }: { oncerrar: () => void } = $props();
</script>

<Cajon
  titulo={textos.ui.dispositivos}
  subtitulo={textos.ui.dispositivosSub}
  icono="telefono"
  {oncerrar}
>
  <BloqueTelefono />
</Cajon>
