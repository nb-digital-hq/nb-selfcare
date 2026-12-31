<!--
  @component
  Ajustes → NB Hub, segunda tarjeta: lo que NB SelfCare comparte con el ecosistema de NB Hub
  1.1 (tablero, NB Spotlight y Agenda de Vida), los módulos de NB Hub que incluye esta copia,
  el puente de precios de NB Capital y las copias cifradas `.nbbackup` con la Llave Soberana.
  La frase solo viaja al runtime para guardarse en el llavero; la carpeta se elige con el
  diálogo nativo y aquí solo se ve su nombre.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { diaLegible } from '#lib/core/dia.ts';
  import { idioma } from '#lib/i18n/idioma.svelte.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';
  import type { EstadoSuite, ModulosSuite } from '#lib/bindings/index.ts';
  import type { EstadoPuente } from '#lib/bindings/index.ts';

  let estado = $state<EstadoSuite | null>(null);
  let frase = $state('');
  let ocupado = $state(false);
  let vivo = false;
  const MODULOS: (keyof ModulosSuite)[] = ['mesh', 'copias', 'modelos', 'continuidad', 'entrada'];
  /** Solo lo que está: una lista de «No incluido» no le sirve a nadie. */
  const incluidos = $derived(MODULOS.filter((m) => estado?.modulos[m]));

  async function cargar() {
    const e = await ipc.suiteEstado();
    if (vivo) estado = e;
  }
  onMount(() => {
    vivo = true;
    void cargar().catch(() => {});
    // El tablero se publica en segundo plano: el estado se refresca mientras se mira.
    const reloj = setInterval(() => void cargar().catch(() => {}), 15000);
    return () => {
      vivo = false;
      clearInterval(reloj);
    };
  });

  const fecha = (segundos: number) =>
    new Intl.DateTimeFormat(idioma(), { dateStyle: 'medium', timeStyle: 'short' }).format(
      new Date(segundos * 1000)
    );

  async function hacer(accion: () => Promise<unknown>, exito?: string) {
    if (ocupado) return;
    ocupado = true;
    try {
      await accion();
      if (exito) notificar.exito(exito);
      await cargar();
    } catch (e) {
      const codigo = (e as { code?: string } | null)?.code;
      notificar.error(
        codigo === 'INVALID_INPUT'
          ? t.suite.llaveInvalida
          : codigo === 'COMPONENT_UNAVAILABLE'
            ? t.suite.sinLlavero
            : t.suite.fallo
      );
    } finally {
      ocupado = false;
    }
  }
  function cambiar(p: EstadoPuente, activo: boolean) {
    void hacer(() => ipc.suitePuente(p.puente, activo));
  }
  function guardarLlave() {
    const f = frase;
    // La frase sale del DOM en cuanto se envía, haya ido bien o no.
    frase = '';
    void hacer(() => ipc.copiaCifradaLlave(f));
  }
  function desdeHub() {
    void hacer(async () => {
      if (!(await ipc.copiaCifradaDesdeHub())) notificar.informacion(t.suite.desdeHubFallo);
    });
  }
  const valida = (f: string) =>
    /^[0-9a-fA-F]{64}$/.test(f.trim()) || f.trim().split(/\s+/).length >= 12;
  function ahora() {
    void hacer(async () => {
      const hecha = await ipc.copiaCifradaAhora();
      if (hecha) notificar.exito(t.suite.hecha);
      else notificar.informacion(t.suite.faltaAlgo);
    });
  }
</script>

<section aria-labelledby="titulo-suite">
  <h2 id="titulo-suite">{t.suite.titulo}</h2>
  <p>{t.suite.descripcion}</p>
  {#if estado}
    <p class="tenue">{t.suite.contrato(estado.contrato)}</p>

    <h3>{t.suite.tablero}</h3>
    <p role="status">
      {#if !estado.tablero}{t.suite
          .tableroSinCarpeta}{:else if estado.ultimaPublicacion}{t.suite.tableroActivo(
          fecha(estado.ultimaPublicacion)
        )}{:else}{t.suite.tableroEsperando}{/if}
    </p>

    {#if incluidos.length}
      <h3>{t.suite.modulos}</h3>
      <ul class="modulos">
        {#each incluidos as m (m)}<li><span>{t.suite.modulo[m]}</span></li>{/each}
      </ul>
    {/if}
    <p class="tenue">{t.suite.meshNota}</p>
    <p class="tenue">{t.suite.modelosNota}</p>

    <h3>{t.suite.puentes}</h3>
    <p class="tenue">{t.suite.puentesAyuda}</p>
    <ul class="puentes">
      {#each estado.puentes as p (p.puente)}
        <li>
          <label class="interruptor"
            ><span>{t.suite.puente[p.puente]}</span><input
              type="checkbox"
              role="switch"
              checked={p.activo}
              disabled={ocupado || !p.instalada}
              aria-describedby={p.instalada ? undefined : `requiere-${p.puente}`}
              onchange={(e) => void cambiar(p, e.currentTarget.checked)}
            /></label
          >
          {#if !p.instalada}<p id={`requiere-${p.puente}`} class="tenue">
              {t.suite.requiere[p.app]}
            </p>{/if}
        </li>
      {/each}
    </ul>

    {#if estado.escuchaSound}
      <p class:incluido={estado.escuchaSound.hecho}>
        {t.suite.escuchaHoy
          .replace('{min}', String(estado.escuchaSound.minutosHoy))
          .replace('{dias}', String(estado.escuchaSound.rachaDias))}
      </p>
    {/if}
    {#if estado.lecturaBooks}
      <p class:incluido={estado.lecturaBooks.hecho}>
        {t.suite.lecturaHoy
          .replace('{min}', String(estado.lecturaBooks.minutosHoy))
          .replace('{dias}', String(estado.lecturaBooks.rachaDias))}
      </p>
    {/if}
    {#if estado.metasCapital.length > 0}
      <h3>{t.suite.metasTitulo}</h3>
      <ul class="puentes">
        {#each estado.metasCapital as m, i (i)}
          <li>
            <div class="interruptor">
              <span
                >{m.titulo}{#if m.fechaLimite}
                  · {t.suite.metasHasta.replace('{fecha}', diaLegible(m.fechaLimite))}{/if}</span
              ><progress max="100" value={m.porcentaje} aria-label={m.titulo}
                >{m.porcentaje}%</progress
              >
            </div>
          </li>
        {/each}
      </ul>
    {/if}

    <h3>{t.suite.precios}</h3>
    <p role="status">
      {#if !estado.precios.disponible}{t.suite
          .preciosAusentes}{:else if estado.precios.porKilo > 0}{t.suite.preciosActivos(
          estado.precios.porKilo,
          estado.precios.moneda ?? ''
        )}{:else}{t.suite.preciosSinKilo}{/if}
    </p>

    {#if estado.modulos.copias}
      <h3>{t.suite.cifrada}</h3>
      <p>{t.suite.cifradaDescripcion}</p>
      {@const c = estado.copiaCifrada}
      <p role="status">{c.carpeta ? t.suite.carpeta(c.carpeta) : t.suite.sinCarpeta}</p>
      {#if c.ultima}<p>{t.suite.ultima(fecha(c.ultima))}</p>{/if}
      <div class="acciones">
        <Boton
          type="button"
          icono="carpeta"
          disabled={ocupado}
          onclick={() => void hacer(() => ipc.copiaCifradaCarpeta(t.suite.tituloCarpeta, false))}
          >{t.suite.elegirCarpeta}</Boton
        >
        {#if c.carpeta}<Boton
            type="button"
            variante="texto"
            disabled={ocupado}
            onclick={() => void hacer(() => ipc.copiaCifradaCarpeta(t.suite.tituloCarpeta, true))}
            >{t.suite.quitarCarpeta}</Boton
          >{/if}
      </div>
      {#if c.llave}
        <p role="status">{t.suite.llaveLista}</p>
        <p class="tenue">{t.suite.olvidarAviso}</p>
        <div class="acciones">
          <Boton type="button" variante="primario" disabled={ocupado || !c.carpeta} onclick={ahora}
            >{t.suite.hacerAhora}</Boton
          >
          <Boton
            type="button"
            variante="peligro"
            disabled={ocupado}
            onclick={() => void hacer(ipc.copiaCifradaOlvidar)}>{t.suite.olvidarLlave}</Boton
          >
        </div>
      {:else}
        <p class="tenue">{t.suite.desdeHubAyuda}</p>
        <div class="acciones">
          <Boton type="button" variante="primario" disabled={ocupado} onclick={desdeHub}
            >{t.suite.desdeHub}</Boton
          >
        </div>
        <form
          class="llave"
          onsubmit={(e) => {
            e.preventDefault();
            guardarLlave();
          }}
        >
          <label
            ><span>{t.suite.frase}</span>
            <textarea
              bind:value={frase}
              rows="3"
              maxlength="400"
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
              aria-describedby="ayuda-llave"></textarea></label
          >
          <p id="ayuda-llave" class="tenue">{t.suite.llaveAusente}</p>
          <Boton type="submit" variante="secundario" disabled={ocupado || !valida(frase)}
            >{t.suite.guardarLlave}</Boton
          >
        </form>
      {/if}
    {/if}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }
  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }
  h3 {
    margin: var(--ns-espacio-2) 0 0;
    font-size: var(--ns-texto-md);
  }
  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    line-height: 1.5;
  }
  .tenue {
    font-size: var(--ns-texto-sm);
  }
  .modulos {
    display: grid;
    gap: var(--ns-espacio-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .modulos li {
    display: flex;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
  }
  .modulos li span:last-child {
    color: var(--m3c-on-surface-variant);
  }
  .puentes {
    display: grid;
    gap: var(--ns-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .interruptor {
    display: flex;
    /* La regla global de `label` los apila en columna: aquí van texto e interruptor en fila. */
    flex-direction: row;
    justify-content: space-between;
    align-items: center;
    gap: var(--ns-espacio-3);
  }
  .acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }
  .llave {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    align-items: flex-start;
  }
  .llave label {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    width: 100%;
  }
  .llave textarea {
    width: 100%;
    font-family: inherit;
  }
</style>
