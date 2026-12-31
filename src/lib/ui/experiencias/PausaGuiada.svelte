<!-- @component Una pausa activa con la figura haciendo cada movimiento. -->
<script lang="ts">
  import { deFrente, entrePosturas } from '#lib/core/sesiones/figura.ts';
  import { type ClavePausa, movimientoDe, PAUSAS, vaiven } from '#lib/core/sesiones/pausas.ts';
  import { menosMovimiento } from '#lib/core/sesiones/reloj.svelte.ts';
  import { textosExperiencias as t } from '#lib/i18n/experiencias/index.ts';
  import Figura from './Figura.svelte';
  import SesionConTiempo from './SesionConTiempo.svelte';
  let { pausa, oncerrar }: { pausa: ClavePausa; oncerrar: () => void } = $props();
  const quieta = menosMovimiento();
</script>

<SesionConTiempo
  titulo={t.rutinas[pausa]}
  tipo="active_break"
  variante={pausa}
  pasos={PAUSAS[pausa]}
  rotulo={(i) => t.movimientos[i]}
  pista={t.movimiento.seguridad}
  {oncerrar}
>
  {#snippet escena(m, segundos)}
    {@const mov = movimientoDe(m.paso.indicacion)}
    {@const v = quieta ? 1 : vaiven(mov, segundos)}
    <div class="figura" style:transform={`translateY(${-(mov.sube ?? 0) * v}%)`}>
      <Figura a={deFrente(entrePosturas(mov.vuelta, mov.ida, v))} sentada={!!mov.ida.sentada} />
    </div>
  {/snippet}
</SesionConTiempo>

<style>
  .figura {
    position: absolute;
    inset: 0;
  }
</style>
