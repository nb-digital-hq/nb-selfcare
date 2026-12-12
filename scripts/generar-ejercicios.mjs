/**
 * Reduce el catálogo `free-exercise-db` (dominio público, The Unlicense) a lo que
 * usa el planificador de rutinas: identificador, nombre, músculos, equipo, nivel
 * y tipo de esfuerzo. Las instrucciones y las imágenes no viajan: la ayuda de
 * postura se redacta aparte, en los tres idiomas, en el Centro de Aprendizaje.
 *
 * Uso: node scripts/generar-ejercicios.mjs <ruta a dist/exercises.json>
 * El archivo de origen se descarga a mano desde el repositorio público; este
 * script nunca accede a la red.
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..');
const origen = process.argv[2];
if (!origen) {
  console.error('Uso: node scripts/generar-ejercicios.mjs <exercises.json>');
  process.exit(2);
}
const nombres = JSON.parse(readFileSync(resolve(ROOT, 'src-tauri/semilla/ejercicios-nombres.json'), 'utf8'));
const todos = JSON.parse(readFileSync(origen, 'utf8'));
const salida = todos
  .filter((e) => typeof e.id === 'string' && /^[A-Za-z0-9_\-()]+$/.test(e.id))
  .map((e) => ({
    id: e.id,
    en: e.name,
    es: nombres[e.id]?.[0] ?? null,
    pt: nombres[e.id]?.[1] ?? null,
    fuerza: e.force ?? null,
    nivel: e.level,
    mecanica: e.mechanic ?? null,
    equipo: e.equipment ?? null,
    primarios: e.primaryMuscles ?? [],
    secundarios: e.secondaryMuscles ?? [],
    categoria: e.category
  }))
  .sort((a, b) => a.id.localeCompare(b.id));
writeFileSync(resolve(ROOT, 'src-tauri/semilla/ejercicios.json'), `${JSON.stringify(salida)}\n`);
console.log(`ejercicios: ${salida.length}`);
