<!--
  @component
  Lo primero de Perfil: cómo va tu año, tus metas de hoy y lo que usas de la aplicación.
  Cada parte se enciende o se apaga aquí mismo y se guarda al momento.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { numero } from '#lib/core/dia.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { resumen } from '#lib/core/resumen.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  let { totales }: { totales: readonly ipc.TotalDelAnio[] } = $props();
  const acciones = new Acciones();
  const perfil = $derived(resumen.datos?.perfil ?? null);
  const metas = $derived(resumen.datos?.metas ?? null);
  const segundosMovidos = $derived(totales.find((c) => c.clase === 'movimiento')?.total ?? 0);
  const peso = $derived(resumen.datos?.peso ?? null);

  type Clave = keyof typeof x.perfil.desc;
  const USOS: readonly { clave: Clave; titulo: () => string; icono: NombreDeIcono }[] = [
    { clave: 'habits', titulo: () => textos.ui.habitos, icono: 'comprobado' },
    { clave: 'treatments', titulo: () => textos.ui.tratamientos, icono: 'cuidado' },
    { clave: 'symptoms', titulo: () => textos.ui.sintomas, icono: 'nota' },
    { clave: 'checkups', titulo: () => textos.ui.chequeos, icono: 'carpetaMedica' },
    { clave: 'active_breaks', titulo: () => textos.ui.pausas, icono: 'movimiento' },
    { clave: 'pelvic_floor', titulo: () => textos.ui.sueloPelvico, icono: 'calma' },
    { clave: 'substances', titulo: () => textos.ui.consumo, icono: 'comida' },
    { clave: 'quit', titulo: () => textos.ui.libre, icono: 'libre' },
    { clave: 'ayunoActivo', titulo: () => textos.nav.ayuno, icono: 'reloj' },
    { clave: 'cicloActivo', titulo: () => textos.ui.ciclo, icono: 'reintentar' }
  ];
  const activo = (clave: Clave) =>
    clave === 'ayunoActivo' || clave === 'cicloActivo'
      ? (perfil?.[clave] ?? false)
      : (perfil?.modulos.includes(clave) ?? false);
  function cambiar(clave: Clave, encendido: boolean) {
    if (!perfil) return;
    const resto = perfil.modulos.filter((k) => k !== clave);
    void acciones.hacer(() =>
      ipc.perfilCambiar(
        clave === 'ayunoActivo' || clave === 'cicloActivo'
          ? { [clave]: encendido }
          : { modulos: encendido ? [...resto, clave] : resto }
      )
    );
  }
</script>

{#if perfil}
  <section class="panel" aria-labelledby="titulo-metas-hoy">
    <div class="cabecera-panel">
      <h2 id="titulo-metas-hoy">{x.perfil.metas}</h2>
      <Boton variante="texto" onclick={() => void goto('/anio')}>{x.perfil.ver}</Boton>
    </div>
    <dl class="cifras">
      <div>
        <dt>{textos.ui.kcal}</dt>
        <dd class="tabular">{numero(metas?.kcal)} <small>{textos.unidades.kcal}</small></dd>
      </div>
      <div>
        <dt>{textos.ui.proteina}</dt>
        <dd class="tabular">{numero(metas?.proteinaG)} <small>{textos.unidades.g}</small></dd>
      </div>
      <div>
        <dt>{textos.ui.agua}</dt>
        <dd class="tabular">{numero(perfil.aguaMetaMl)} <small>{textos.unidades.ml}</small></dd>
      </div>
      <div>
        <dt>{x.perfil.sueno}</dt>
        <dd class="tabular">{numero(perfil.suenoMetaH, 1)} <small>{textos.unidades.h}</small></dd>
      </div>
      {#if peso !== null}
        <div>
          <dt>{x.perfil.peso}</dt>
          <dd class="tabular">{numero(peso, 1)} <small>{textos.unidades.kg}</small></dd>
          <dd class="nota tabular">{x.perfil.objetivo(numero(perfil.pesoMetaKg, 1))}</dd>
        </div>
      {/if}
      {#if segundosMovidos > 0}
        <div>
          <dt>{x.perfil.movimiento}</dt>
          <dd class="tabular">
            {segundosMovidos >= 3600
              ? x.anio.totales.horas(numero(segundosMovidos / 3600, 1))
              : x.anio.totales.minutos(numero(Math.max(1, segundosMovidos / 60)))}
          </dd>
        </div>
      {/if}
    </dl>
  </section>

  <section class="panel" aria-labelledby="titulo-lo-que-usas">
    <h2 id="titulo-lo-que-usas">{x.perfil.usas}</h2>
    <p class="ayuda">{x.perfil.usasSub}</p>
    <div class="usos">
      {#each USOS as u (u.clave)}
        <label class="uso" class:encendido={activo(u.clave)}>
          <span class="icono" aria-hidden="true"><Icon nombre={u.icono} tamano={22} /></span>
          <span class="texto"
            ><strong>{u.titulo()}</strong><small id={`uso-${u.clave}`}
              >{x.perfil.desc[u.clave]}</small
            ></span
          >
          <input
            type="checkbox"
            role="switch"
            aria-label={u.titulo()}
            aria-describedby={`uso-${u.clave}`}
            checked={activo(u.clave)}
            disabled={acciones.ocupado}
            onchange={(e) => {
              const encendido = e.currentTarget.checked;
              // Se pinta lo confirmado: si falla, el interruptor no miente.
              e.currentTarget.checked = activo(u.clave);
              cambiar(u.clave, encendido);
            }}
          />
        </label>
      {/each}
    </div>
  </section>
{/if}

<style>
  h2 {
    margin-top: 0;
  }
  .cabecera-panel h2 {
    margin: 0;
  }
  .cabecera-panel {
    margin-bottom: var(--sc-espacio-3);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .cifras {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9.5rem, 1fr));
    gap: var(--sc-espacio-3);
    margin: 0;
  }
  .cifras > div {
    padding: var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }
  dt,
  .nota,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
    font-weight: 400;
  }
  dd {
    margin: 0;
    font-size: var(--sc-texto-xl);
    font-weight: 700;
  }
  dd.nota {
    font-size: var(--sc-texto-sm);
    font-weight: 400;
  }
  .usos {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 21rem), 1fr));
    gap: var(--sc-espacio-3);
  }
  .uso {
    display: flex;
    flex-direction: row;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    cursor: pointer;
  }
  .texto {
    display: grid;
    flex: 1;
    min-width: 0;
  }
  .icono {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
  }
  .encendido .icono {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
</style>
