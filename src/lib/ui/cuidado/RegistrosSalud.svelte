<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { nombreCatalogo } from '#lib/i18n/catalogo.ts';
  import * as ipc from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { diaLocal, numero } from '#lib/core/dia.ts';
  let {
    datos,
    parte = 'todo'
  }: { datos: ipc.ResumenCuidado; parte?: 'todo' | 'registros' | 'chequeos' } = $props();
  const mostrarRegistros = $derived(parte !== 'chequeos');
  const mostrarChequeos = $derived(parte !== 'registros');
  const acciones = new Acciones();
  let tipo = $state('');
  $effect(() => {
    if (!datos.aparatos.includes(tipo)) {
      tipo = datos.aparatos[0] ?? '';
      principal =
        tipo === 'oxygen' ? 98 : tipo === 'temperature' ? 36.5 : tipo === 'glucose' ? 90 : 120;
    }
  });
  let principal = $state(120);
  let secundario = $state<number | undefined>(80);
  let contexto = $state('random');
  let sintoma = $state('headache');
  let intensidad = $state(2);
  let notas = $state('');
  let fecha = $state(diaLocal());
  let nombre = $state('');
  let meses = $state(12);
  const bandas = () => textos.ui as Readonly<Record<string, string>>;
  import Cajon from '#lib/ui/Cajon.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import ListaPaginada from '#lib/ui/ListaPaginada.svelte';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { untrack } from 'svelte';
  let cajon0 = $state(false);
  let cajon1 = $state(false);
  let cajon2 = $state(false);
  // Guardar cierra el cajón: cada escritura avisa en `cambios`.
  $effect(() => {
    void cambios.version;
    untrack(() => {
      cajon0 = false;
      cajon1 = false;
      cajon2 = false;
    });
  });
</script>

{#if mostrarRegistros && datos.aparatos.length > 0}<section class="panel">
    <h2>{textos.ui.signos}</h2>
    <p class="ayuda">{textos.comun.estimacion}</p>
    <div class="pie-seccion">
      <Boton type="button" variante="primario" onclick={() => (cajon0 = true)}
        ><Icon nombre="mas" tamano={16} />{textos.comun.nuevoRegistro}</Boton
      >
    </div>
    {#if cajon0}<Cajon titulo={textos.ui.signos} icono="mas" oncerrar={() => (cajon0 = false)}
        ><form
          onsubmit={(e) => {
            e.preventDefault();
            void acciones.hacer(() =>
              ipc.vitalMedir(
                tipo,
                principal,
                tipo === 'blood_pressure' ? (secundario ?? null) : null,
                tipo === 'glucose' ? contexto : null
              )
            );
          }}
        >
          <div class="campos">
            <MenuSelector
              rotulo={textos.ui.tipo}
              bind:valor={tipo}
              opciones={Object.entries(textos.vitales)
                .filter(([clave]) => datos.aparatos.includes(clave))
                .map(([valor, etiqueta]) => ({ valor: valor as typeof tipo, etiqueta }))}
              onchange={(s) => {
                principal =
                  s === 'oxygen' ? 98 : s === 'temperature' ? 36.5 : s === 'glucose' ? 90 : 120;
              }}
            /><label
              >{textos.ui.principal}<input
                type="number"
                bind:value={principal}
                min={tipo === 'blood_pressure'
                  ? 60
                  : tipo === 'oxygen'
                    ? 50
                    : tipo === 'temperature'
                      ? 32
                      : 20}
                max={tipo === 'blood_pressure'
                  ? 260
                  : tipo === 'oxygen'
                    ? 100
                    : tipo === 'temperature'
                      ? 43
                      : 600}
                step="0.1"
                required
              /></label
            >{#if tipo === 'blood_pressure'}<label
                >{textos.ui.secundario}<input
                  type="number"
                  bind:value={secundario}
                  min="30"
                  max="160"
                  required
                /></label
              >{/if}{#if tipo === 'glucose'}<MenuSelector
                rotulo={textos.ui.contexto}
                bind:valor={contexto}
                opciones={(['fasting', 'after_meal', 'random'] as const).map((k) => ({
                  valor: k as typeof contexto,
                  etiqueta: textos.ui[k]
                }))}
              />{/if}
          </div>
          <Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.registrar}</Boton
          >
        </form></Cajon
      >{/if}
    {#each datos.lecturas as l (l.id)}<div class="fila">
        <div>
          <strong
            >{textos.vitales[l.tipo as keyof typeof textos.vitales] ?? textos.ui.signos}</strong
          >
          <p>
            {numero(l.principal, 1)}{l.secundario === null ? '' : ` / ${numero(l.secundario)}`} · {l.dia}
            {l.hora}
          </p>
          <p class="ayuda">{bandas()[l.banda] ?? textos.comun.estimacion}</p>
        </div>
      </div>{/each}
  </section>
{/if}
{#if mostrarRegistros && datos.modulos.includes('symptoms')}<section class="panel">
    <h2>{textos.ui.sintomas}</h2>
    <div class="pie-seccion">
      <Boton type="button" variante="primario" onclick={() => (cajon1 = true)}
        ><Icon nombre="mas" tamano={16} />{textos.comun.nuevoRegistro}</Boton
      >
    </div>
    {#if cajon1}<Cajon titulo={textos.ui.sintomas} icono="mas" oncerrar={() => (cajon1 = false)}
        ><form
          onsubmit={(e) => {
            e.preventDefault();
            void acciones.hacer(async () => {
              await ipc.sintomaRegistrar(sintoma, intensidad, notas || null);
              notas = '';
            });
          }}
        >
          <div class="campos">
            <MenuSelector
              rotulo={textos.ui.tipo}
              bind:valor={sintoma}
              opciones={datos.catalogoSintomas.map((s) => ({
                valor: s,
                etiqueta: nombreCatalogo(s)
              }))}
            /><label
              >{textos.ui.nivel}<input
                type="number"
                bind:value={intensidad}
                min="1"
                max="5"
                required
              /></label
            ><label>{textos.ui.notas}<input bind:value={notas} maxlength="300" /></label>
          </div>
          <Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.registrar}</Boton
          >
        </form></Cajon
      >{/if}
    {#each datos.sintomas as s (s.id)}<div class="fila">
        <span>{nombreCatalogo(s.clave)} · {s.intensidad}/5 · {s.dia} {s.hora}</span>
      </div>{/each}
  </section>
{/if}
{#if mostrarChequeos && datos.modulos.includes('checkups')}<section class="panel">
    <h2>{textos.ui.chequeos}</h2>
    <label class="fecha-chequeo"
      >{textos.ui.fecha}<input type="date" bind:value={fecha} max={diaLocal()} required /></label
    ><ListaPaginada elementos={datos.chequeos} limite={5}>
      {#snippet contenido(filas)}
        {#each filas as c (c.id)}<div class="fila">
            <div>
              <strong>{c.nombre ?? nombreCatalogo(c.clave)}</strong>
              <p class="detalle">{c.proximo ?? textos.ui.sinDato} · {c.meses} {textos.ui.meses}</p>
            </div>
            <div class="acciones">
              <Boton
                type="button"
                disabled={acciones.ocupado}
                onclick={() => void acciones.hacer(() => ipc.chequeoHecho(c.id, fecha))}
                >{textos.ui.realizado}</Boton
              ><Boton
                type="button"
                disabled={acciones.ocupado}
                onclick={() =>
                  void acciones.hacer(() => ipc.chequeoAjustar(c.id, c.nombre, c.meses, !c.activo))}
                >{c.activo ? textos.comun.pausar : textos.comun.activar}</Boton
              >
            </div>
          </div>{/each}
      {/snippet}
    </ListaPaginada>
    <div class="pie-seccion">
      <Boton type="button" variante="primario" onclick={() => (cajon2 = true)}
        ><Icon nombre="mas" tamano={16} />{textos.comun.nuevoRegistro}</Boton
      >
    </div>
    {#if cajon2}<Cajon titulo={textos.ui.chequeos} icono="mas" oncerrar={() => (cajon2 = false)}
        ><form
          onsubmit={(e) => {
            e.preventDefault();
            void acciones.hacer(async () => {
              await ipc.chequeoAjustar(null, nombre, meses, true);
              nombre = '';
            });
          }}
        >
          <div class="campos">
            <label>{textos.ui.nombre}<input bind:value={nombre} maxlength="120" required /></label
            ><label
              >{textos.ui.meses}<input
                type="number"
                bind:value={meses}
                min="1"
                max="120"
                required
              /></label
            >
          </div>
          <Boton type="submit" variante="primario" disabled={acciones.ocupado}
            >{textos.comun.guardar}</Boton
          >
        </form></Cajon
      >{/if}
  </section>
{/if}

<style>
  .fecha-chequeo {
    margin-bottom: var(--sc-espacio-3);
  }
</style>
