<script lang="ts">
  import VistaDiferida from '#lib/ui/VistaDiferida.svelte';
</script>

<VistaDiferida cargar={() => import('#lib/ui/vistas/Movimiento.svelte')} />
