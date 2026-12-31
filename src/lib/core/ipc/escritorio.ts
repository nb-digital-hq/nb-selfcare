/**
 * Los comandos de los módulos de pantalla grande y de la paridad con el teléfono.
 *
 * Viven aparte de `index.ts` para que el arranque no los pague: solo los cargan
 * las vistas que los usan, que ya llegan por importación diferida.
 */
import type {
  Analisis,
  AyudaNutriente,
  BancoSemanal,
  Bloque,
  CambioFrecuenciaCopia,
  Carpeta,
  Causas,
  Composicion,
  ComposicionDia,
  DetalleReceta,
  DiaPlan,
  Digestion,
  Ejercicio,
  Escenario,
  EstadoEnlaceHub,
  EstadoSuite,
  FiltroEjercicios,
  FiltroRecetas,
  FrecuenciaCopia,
  IngredienteDespensa,
  ListaCompra,
  MenuSugerido,
  NuevoResultado,
  Protocolo,
  Puente,
  RecetaCatalogo,
  Registrado,
  RevisionCopia,
  Rutina,
  Simulacion,
  TextosHoja,
  TextosLista,
  TextosResumen,
  VistaPrevia
} from '#lib/bindings/index.ts';
import { call, escuchar } from './index.ts';

export type * from '#lib/bindings/index.ts';

// --- Cocina ---------------------------------------------------------------------
export function cocinaRecetas(filtro: FiltroRecetas) {
  return call<RecetaCatalogo[]>('cocina_recetas', { filtro });
}
export function cocinaReceta(id: string, escala: number) {
  return call<DetalleReceta>('cocina_receta', { id, escala });
}
export function cocinaIngredientes() {
  return call<IngredienteDespensa[]>('cocina_ingredientes');
}
export function cocinaDespensa(clave: string, tiene: boolean) {
  return call<void>('cocina_despensa', { clave, tiene });
}
export function cocinaRegistrar(id: string, raciones: number, momento: string) {
  return call<Registrado>('cocina_registrar', { id, raciones, momento });
}
export function cocinaMenu() {
  return call<MenuSugerido>('cocina_menu');
}
export function cocinaAyudante() {
  return call<AyudaNutriente[]>('cocina_ayudante');
}
export function cocinaBanco() {
  return call<BancoSemanal>('cocina_banco');
}

// --- Semana y compra --------------------------------------------------------------
export function planSemana(dia: string | null) {
  return call<DiaPlan[]>('plan_semana', { dia });
}
export function planPoner(dia: string, momento: string, receta: string, raciones: number) {
  return call<void>('plan_poner', { dia, momento, receta, raciones });
}
export function planQuitar(dia: string, momento: string) {
  return call<void>('plan_quitar', { dia, momento });
}
export function planRellenar(dia: string | null) {
  return call<number>('plan_rellenar', { dia });
}
export function compraLista(dia: string | null) {
  return call<ListaCompra>('compra_lista', { dia });
}
export function compraPrecio(clave: string, precio: number | null) {
  return call<void>('compra_precio', { clave, precio });
}
export function compraMarcar(semana: string, clave: string, comprado: boolean) {
  return call<void>('compra_marcar', { semana, clave, comprado });
}
export function compraExportar(dia: string | null, textos: TextosLista) {
  return call<boolean>('compra_exportar', { dia, textos });
}

// --- Rutinas -----------------------------------------------------------------------
export function ejercicios(filtro: FiltroEjercicios) {
  return call<Ejercicio[]>('ejercicios', { filtro });
}
export function rutinas() {
  return call<Rutina[]>('rutinas');
}
export function rutinaAnalizar(bloques: Bloque[]) {
  return call<Analisis>('rutina_analizar', { bloques });
}
export function rutinaGuardar(id: number | null, nombre: string, lugar: string, bloques: Bloque[]) {
  return call<number>('rutina_guardar', { id, nombre, lugar, bloques });
}
export function rutinaBorrar(id: number) {
  return call<void>('rutina_borrar', { id });
}
export function rutinaAlMovil(id: number) {
  return call<number[]>('rutina_al_movil', { id });
}
export function rutinaExportar(id: number, titulo: string) {
  return call<boolean>('rutina_exportar', { id, titulo });
}

// --- Carpeta médica -------------------------------------------------------------------
export function carpeta() {
  return call<Carpeta>('carpeta');
}
export function analiticaAnotar(resultado: NuevoResultado) {
  return call<number>('analitica_anotar', { resultado });
}
export function analiticaBorrar(id: number) {
  return call<void>('analitica_borrar', { id });
}
export function preguntaAnotar(texto: string) {
  return call<number>('pregunta_anotar', { texto });
}
export function preguntaEstado(id: number, resuelta: boolean | null) {
  return call<void>('pregunta_estado', { id, resuelta });
}
export function consultaPdf(textos: TextosHoja, dialogo: string) {
  return call<boolean>('consulta_pdf', { textos, dialogo });
}

// --- Causa y efecto ---------------------------------------------------------------------
export function causas() {
  return call<Causas>('causas');
}
export function causasSimular(escenario: Escenario) {
  return call<Simulacion>('causas_simular', { escenario });
}
export function resumenPdf(textos: TextosResumen, dialogo: string) {
  return call<boolean>('resumen_pdf', { textos, dialogo });
}

// --- Importador -------------------------------------------------------------------------
export function importarElegir(titulo: string) {
  return call<VistaPrevia | null>('importar_elegir', { titulo });
}
export function importarConfirmar() {
  return call<number>('importar_confirmar');
}
export function importarDescartar() {
  return call<void>('importar_descartar');
}

// --- Paridad con el teléfono ----------------------------------------------------------
export function composicionGuardar(composicion: Composicion) {
  return call<number>('composicion_guardar', { composicion });
}
export function composiciones() {
  return call<ComposicionDia[]>('composiciones');
}
export function digestionAnotar(tipo: number, molestia: number, nota: string | null) {
  return call<number>('digestion_anotar', { tipo, molestia, nota });
}
export function digestiones() {
  return call<Digestion[]>('digestiones');
}
export function digestionBorrar(id: number) {
  return call<void>('digestion_borrar', { id });
}
export function diarioFotoPoner(entrada: number, titulo: string) {
  return call<boolean>('diario_foto_poner', { entrada, titulo });
}
export function diarioFoto(entrada: number) {
  return call<string>('diario_foto', { entrada });
}
export function diarioFotoQuitar(entrada: number) {
  return call<void>('diario_foto_quitar', { entrada });
}
export function protocolo() {
  return call<Protocolo>('protocolo');
}
export function protocoloGuardar(protocolo: Protocolo) {
  return call<void>('protocolo_guardar', { protocolo });
}

// --- NB Hub y la frecuencia de la copia --------------------------------------------
export function hubEstado() {
  return call<EstadoEnlaceHub>('hub_estado');
}
export function hubResponder(id: string, permitir: boolean) {
  return call<void>('hub_responder', { id, permitir });
}
export function hubRevocar() {
  return call<void>('hub_revocar');
}
export function hubPermitirSolicitudes() {
  return call<void>('hub_permitir_solicitudes');
}
/** Ajustes → NB Hub: contrato 1.1, módulos, tablero, precios de NB Capital y copia cifrada. */
export function suiteEstado() {
  return call<EstadoSuite>('suite_estado');
}
/** Pide la clave de copias a NB Hub; `false` si NB Hub no la entregó. */
export function copiaCifradaDesdeHub() {
  return call<boolean>('copia_cifrada_desde_hub');
}
/** Enciende o apaga una función con otra app; encender exige esa app instalada. */
export function suitePuente(puente: Puente, activo: boolean) {
  return call<void>('suite_puente', { puente, activo });
}
/** Guarda la Llave Soberana en el llavero; la frase no vuelve nunca del runtime. */
export function copiaCifradaLlave(frase: string) {
  return call<void>('copia_cifrada_llave', { frase });
}
export function copiaCifradaOlvidar() {
  return call<void>('copia_cifrada_olvidar');
}
/** Elige la carpeta con el diálogo nativo (la ruta no cruza el puente) o la olvida. */
export function copiaCifradaCarpeta(titulo: string, quitar: boolean) {
  return call<boolean>('copia_cifrada_carpeta', { titulo, quitar });
}
export function copiaCifradaAhora() {
  return call<string | null>('copia_cifrada_ahora');
}
export function alCambiarHub(cada: () => void) {
  return escuchar<void>('hub:cambio', cada);
}
export function copiaFrecuenciaEstado() {
  return call<FrecuenciaCopia>('copia_frecuencia_estado');
}
export function copiaFrecuencia(dias: number, revision: RevisionCopia) {
  return call<CambioFrecuenciaCopia>('copia_frecuencia', { dias, revision });
}
export function alCambiarFrecuencia(cada: (f: FrecuenciaCopia | null) => void) {
  return escuchar<FrecuenciaCopia | null>('copia:frecuencia', cada);
}

/** La foto de perfil como `data:` URL, o `null` si no hay. */
export function perfilFoto() {
  return call<string | null>('perfil_foto');
}
/** Elige la foto de perfil con el selector nativo; `false` si se canceló. */
export function perfilFotoPoner(titulo: string) {
  return call<boolean>('perfil_foto_poner', { titulo });
}
