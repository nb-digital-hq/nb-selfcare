<!--
  @component
  Una vista que llega por importación diferida: el arranque no paga sus módulos.
  Mientras carga, o si falla, muestra el estado de carga con su reintento.
-->
<script lang="ts">
  import type { Component } from 'svelte';
  import EstadoCarga from './EstadoCarga.svelte';
  let { cargar }: { cargar: () => Promise<{ default: Component }> } = $props();
  let reintento = $state(0);
</script>

{#key reintento}{#await cargar()}<EstadoCarga
      cargando={true}
      fallo={null}
      reintentar={() => {}}
    />{:then m}<m.default />{:catch}<EstadoCarga
      cargando={false}
      fallo="COMPONENT_UNAVAILABLE"
      reintentar={() => reintento++}
    />{/await}{/key}
