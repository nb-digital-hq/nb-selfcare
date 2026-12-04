<script lang="ts">
  // Ruta heredada: su contenido vive ahora como subvista de un espacio. Se reemplaza
  // la entrada del historial para que «Atrás» no vuelva a esta redirección.
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  onMount(() => void goto('/cuidado?vista=carpeta', { replace: true }));
</script>
