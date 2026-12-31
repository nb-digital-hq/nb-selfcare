<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import { textos } from '#lib/i18n/index.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { hora, minutos, numero } from '#lib/core/dia.ts';
  import DiasSemana from '../DiasSemana.svelte';
  import BotonEliminar from '../BotonEliminar.svelte';
  let { datos }: { datos: ipc.ResumenCuidado } = $props();
  const acciones = new Acciones();
  let editando = $state<number | null>(null);
  let horarios = $state('08:00');
  let reposicion = $state<number | null>(null);
  let reponer = $state(30);
  const nuevo = (): ipc.BorradorTratamiento => ({
    nombre: '',
    dosis: '',
    tipo: 'medication',
    horas: [480],
    dias: 127,
    reserva: null,
    unidadesPorToma: 1,
    avisos: true,
    bajaGlucosa: false,
    retieneAgua: false,
    notas: null
  });
  let b = $state(nuevo());
  function editar(t: ipc.Tratamiento) {
    editando = t.id;
    b = {
      nombre: t.nombre,
      dosis: t.dosis,
      tipo: t.tipo,
      horas: [...t.horas],
      dias: t.dias,
      reserva: t.reserva,
      unidadesPorToma: t.unidadesPorToma,
      avisos: t.avisos,
      bajaGlucosa: t.bajaGlucosa,
      retieneAgua: t.retieneAgua,
      notas: t.notas
    };
    horarios = t.horas.map(hora).join(', ');
    // Editar abre el cajón con el formulario ya cargado: sin esto, «Editar» solo
    // cambiaba el estado interno y el formulario seguía cerrado.
    cajon0 = true;
  }
  function nuevoTratamiento() {
    editando = null;
    b = nuevo();
    horarios = '08:00';
    cajon0 = true;
  }
  async function guardar() {
    const partes = horarios
      .split(',')
      .map((x) => x.trim())
      .filter(Boolean);
    if (partes.some((x) => !/^([01]\d|2[0-3]):[0-5]\d$/.test(x)))
      throw new ipc.ScError('INVALID_INPUT');
    await ipc.tratamientoGuardar(editando, { ...$state.snapshot(b), horas: partes.map(minutos) });
    cerrarFormulario();
  }
  import Cajon from '#lib/ui/Cajon.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  // Lo cierran guardar y cancelar. Cerrarlo con `cambios` lo cerraba también al
  // sincronizar el teléfono o al volver a la ventana, y se perdía lo escrito.
  let cajon0 = $state(false);
  function cerrarFormulario() {
    cajon0 = false;
    b = nuevo();
    editando = null;
    horarios = '08:00';
  }
</script>

<section class="panel">
  <h2>{textos.ui.tomas}</h2>
  <p class="ayuda">{textos.ui.sinPremios}</p>
  {#each datos.tomas.toSorted((a, b) => Number(b.estado === 'pending') - Number(a.estado === 'pending') || (a.hora ?? 0) - (b.hora ?? 0)) as t (`${t.tratamiento}:${t.hora}`)}<div
      class="fila fila-toma"
    >
      <div class="toma">
        <span class="hora-toma tabular">{t.hora === null ? '—' : hora(t.hora)}</span>
        <div class="toma-texto">
          <strong>{t.nombre}</strong>
          <p class="detalle">{t.dosis}</p>
        </div>
        <span class="estado-toma" data-estado={t.estado}
          >{t.estado === 'taken'
            ? textos.ui.tomada
            : t.estado === 'skipped'
              ? textos.ui.omitida
              : textos.ui.pendiente}</span
        >
      </div>
      <!-- Una toma resuelta ya muestra su estado en la insignia: solo queda deshacerla. -->
      <div class="acciones">
        {#if t.estado === 'pending'}<Boton
            type="button"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(() => ipc.tomaMarcar(t.tratamiento, t.hora, true), false)}
            >{textos.ui.tomada}</Boton
          ><Boton
            type="button"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(() => ipc.tomaMarcar(t.tratamiento, t.hora, false), false)}
            >{textos.ui.omitida}</Boton
          >{:else}<Boton
            type="button"
            disabled={acciones.ocupado}
            onclick={() =>
              void acciones.hacer(() => ipc.tomaMarcar(t.tratamiento, t.hora, null), false)}
            >{textos.ui.deshacer}</Boton
          >{/if}
      </div>
    </div>{/each}
</section>
<section class="panel">
  <h2>{textos.ui.tratamientos}</h2>
  {#each datos.tratamientos as t (t.id)}<div class="fila">
      <div>
        <strong>{t.nombre}</strong>
        <p class="detalle tabular">
          {[
            t.dosis,
            t.horas.map(hora).join(', '),
            t.reserva === null ? '' : textos.ui.quedanUnidades.replace('{n}', numero(t.reserva, 1)),
            t.activo ? '' : textos.ui.enPausa
          ]
            .filter(Boolean)
            .join(' · ')}
        </p>
      </div>
      <div class="acciones">
        <Boton type="button" onclick={() => editar(t)}>{textos.comun.editar}</Boton><Boton
          type="button"
          disabled={acciones.ocupado}
          onclick={() => void acciones.hacer(() => ipc.tratamientoEstado(t.id, !t.activo))}
          >{t.activo ? textos.comun.pausar : textos.comun.reanudar}</Boton
        >
        <Boton type="button" onclick={() => (reposicion = t.id)}>{textos.ui.reponer}</Boton>
        <BotonEliminar tamano="fila" eliminar={() => ipc.tratamientoEstado(t.id, null)} />
      </div>
    </div>
    {#if reposicion === t.id}<Cajon
        titulo={textos.ui.reponer}
        icono="cuidado"
        oncerrar={() => (reposicion = null)}
      >
        <form
          class="acciones"
          onsubmit={(e) => {
            e.preventDefault();
            void acciones.hacer(async () => {
              await ipc.tratamientoReponer(t.id, reponer);
              reposicion = null;
            });
          }}
        >
          <label
            >{textos.ui.reponer}<input
              type="number"
              bind:value={reponer}
              min="1"
              max="10000"
              step="0.1"
              required
            /></label
          ><Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.guardar}</Boton
          >
        </form></Cajon
      >{/if}{/each}
  <div class="pie-seccion">
    <Boton type="button" variante="primario" onclick={nuevoTratamiento}
      ><Icon nombre="mas" tamano={16} />{textos.comun.nuevoRegistro}</Boton
    >
  </div>
  {#if cajon0}<Cajon titulo={textos.ui.tratamientos} icono="mas" oncerrar={() => (cajon0 = false)}
      ><form
        onsubmit={(e) => {
          e.preventDefault();
          void acciones.hacer(guardar);
        }}
      >
        <h3>{editando === null ? textos.comun.registrar : textos.comun.editar}</h3>
        <div class="campos">
          <label>{textos.ui.nombre}<input bind:value={b.nombre} maxlength="60" required /></label
          ><label>{textos.ui.dosis}<input bind:value={b.dosis} maxlength="120" required /></label
          ><MenuSelector
            rotulo={textos.ui.tipo}
            bind:valor={b.tipo}
            opciones={[
              { valor: 'medication' as typeof b.tipo, etiqueta: textos.ui.medicamento },
              { valor: 'supplement' as typeof b.tipo, etiqueta: textos.ui.suplemento }
            ]}
          /><label>{textos.ui.horarios}<input bind:value={horarios} maxlength="150" /></label><label
            >{textos.ui.reserva}<input
              type="number"
              min="0"
              max="100000"
              step="0.1"
              value={b.reserva ?? ''}
              oninput={(e) =>
                (b.reserva = e.currentTarget.value === '' ? null : Number(e.currentTarget.value))}
            /></label
          ><label
            >{textos.ui.unidadesPorToma}<input
              type="number"
              min="0.1"
              max="100"
              step="0.1"
              bind:value={b.unidadesPorToma}
              required
            /></label
          >
        </div>
        <DiasSemana bind:valor={b.dias} /><label class="check"
          ><input type="checkbox" bind:checked={b.avisos} />{textos.ui.avisar}</label
        ><label class="check"
          ><input type="checkbox" bind:checked={b.bajaGlucosa} />{textos.ui.hipoglucemiantes}</label
        ><label class="check"
          ><input type="checkbox" bind:checked={b.retieneAgua} />{textos.ui.retieneAgua}</label
        >
        <div class="acciones">
          <Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.guardar}</Boton
          ><Boton type="button" onclick={cerrarFormulario}>{textos.comun.cancelar}</Boton>
        </div>
      </form></Cajon
    >{/if}
</section>

<style>
  .fila-toma {
    flex-wrap: wrap;
    gap: var(--sc-espacio-2) var(--sc-espacio-3);
  }
  .fila-toma .acciones {
    margin-left: auto;
  }
  .toma {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    /* Hora, nombre y estado necesitan unos 18 rem para que el nombre no se parta letra a
       letra: con menos sitio, «Tomada / Omitida» pasan a la línea de abajo. */
    flex: 1 1 18rem;
    min-width: 0;
  }
  .toma-texto {
    min-width: 0;
    overflow-wrap: break-word;
  }
  .hora-toma {
    font-weight: 700;
    color: var(--m3c-on-surface-variant);
    white-space: nowrap;
  }
  .toma .detalle {
    margin: 0;
  }
  .estado-toma {
    padding: 0.15rem var(--sc-espacio-2);
    border-radius: var(--sc-radio-pleno);
    font-size: var(--sc-texto-xs);
    font-weight: 700;
    white-space: nowrap;
    flex-shrink: 0;
    background: color-mix(in srgb, var(--sc-aviso) 18%, transparent);
  }
  .estado-toma[data-estado='taken'] {
    background: color-mix(in srgb, var(--sc-ok) 20%, transparent);
  }
  .estado-toma[data-estado='skipped'] {
    background: color-mix(in srgb, var(--sc-alerta) 16%, transparent);
  }
</style>
