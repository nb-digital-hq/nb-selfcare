/**
 * Datos de demostración realistas para las capturas y los recorridos visuales.
 *
 * Solo trabaja sobre la carpeta aislada de QA que devuelve `verificarAislamiento()`.
 * Todo es sintético: la persona de demostración de la suite (Nathan Blackwood) con
 * su avatar ilustrado propio, cuatro meses de pesajes, un mes de sueño, ánimo y café
 * con un patrón visible, y el día de hoy con comidas, agua, tomas, hábitos, un ayuno
 * en curso, una rutina, análisis y preguntas para la consulta (sin duplicados).
 *
 * El histórico se escribe con SQLite directamente, como en `regresiones.mjs`, porque
 * los comandos del puente solo anotan «ahora»; lo de hoy pasa por el puente para que
 * la aplicación lo valide como lo haría con una persona.
 */
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import { join, resolve } from 'node:path';
import { esperar } from './inspector.mjs';

export const NOMBRE_DEMO = 'Nathan Blackwood';

const dosDigitos = (n) => String(n).padStart(2, '0');
function claveDia(fecha) {
  return `${fecha.getFullYear()}-${dosDigitos(fecha.getMonth() + 1)}-${dosDigitos(fecha.getDate())}`;
}
function instante(fecha) {
  const minutos = -fecha.getTimezoneOffset();
  const signo = minutos >= 0 ? '+' : '-';
  const desfase = `${signo}${dosDigitos(Math.floor(Math.abs(minutos) / 60))}:${dosDigitos(Math.abs(minutos) % 60)}`;
  return `${claveDia(fecha)}T${dosDigitos(fecha.getHours())}:${dosDigitos(fecha.getMinutes())}:00.000 ${desfase}`;
}
function haceDias(n, hora = 7, minuto = 0) {
  const d = new Date();
  d.setDate(d.getDate() - n);
  d.setHours(hora, minuto, 0, 0);
  return d;
}
/** Ruido determinista: las capturas salen iguales en cada ejecución. */
function ruido(semilla) {
  const x = Math.sin(semilla * 12.9898) * 43758.5453;
  return x - Math.floor(x) - 0.5;
}

function sembrarHistorico(carpeta) {
  const db = new DatabaseSync(join(carpeta, 'datos', 'nb-selfcare.sqlite'));
  db.exec('PRAGMA busy_timeout = 5000');
  db.exec('BEGIN IMMEDIATE');
  try {
    // La bienvenida deja un pesaje de arranque; la serie de demostración lo sustituye.
    db.exec('DELETE FROM body_measurements');
    const pesaje = db.prepare(
      `INSERT INTO body_measurements (measured_at, date_key, source, weight_kg, trend_weight_kg, bmi)
       VALUES (?, ?, 'manual', ?, ?, ?)`
    );
    let tendencia = 84.8;
    for (let n = 150; n >= 1; n -= n > 40 ? 3 : 1) {
      const objetivo = 84.8 - (150 - n) * 0.038;
      const peso = Math.round((objetivo + ruido(n) * 0.9) * 10) / 10;
      tendencia = tendencia + 0.1 * (peso - tendencia);
      const fecha = haceDias(n, 7, 5);
      pesaje.run(instante(fecha), claveDia(fecha), peso, Math.round(tendencia * 100) / 100, Math.round((peso / 1.78 ** 2) * 10) / 10);
    }
    const resumen = db.prepare(
      `INSERT OR REPLACE INTO daily_summaries (date_key, steps_count, sleep_duration_minutes, sleep_deep_minutes,
        sleep_rem_minutes, resting_heart_rate_bpm, calorie_target_kcal, protein_target_g, carbs_target_g, fat_target_g)
       VALUES (?, ?, ?, ?, ?, ?, 2100, 140, 220, 70)`
    );
    // El histórico anterior a hoy se reescribe entero: sembrar dos veces no lo duplica.
    const hoy = claveDia(new Date());
    for (const tabla of ['caffeine_logs', 'hydration_logs', 'journal_entries'])
      db.prepare(`DELETE FROM ${tabla} WHERE date_key < ?`).run(hoy);
    const cafe = db.prepare(`INSERT INTO caffeine_logs (date_key, logged_at, source_name, caffeine_mg) VALUES (?, ?, ?, ?)`);
    const agua = db.prepare(`INSERT INTO hydration_logs (date_key, logged_at, volume_ml) VALUES (?, ?, ?)`);
    const diario = db.prepare(
      `INSERT INTO journal_entries (date_key, created_at, content, mood_score, energy_level, stress_level)
       VALUES (?, ?, ?, ?, ?, ?)`
    );
    const notas = [
      'Día tranquilo, buen ritmo de trabajo.',
      'Entrené por la tarde y dormí bien.',
      'Mucho trabajo frente a la pantalla; hice las pausas.',
      'Paseo largo al mediodía.',
      'Cena temprana y lectura antes de dormir.'
    ];
    for (let n = 34; n >= 1; n--) {
      const dia = haceDias(n);
      const clave = claveDia(dia);
      // Un café tardío uno de cada tres días. El sueño se anota la mañana siguiente,
      // así que el que se acorta es el del día después del café.
      const tardio = n % 3 === 0;
      cafe.run(clave, instante(haceDias(n, 8, 30)), 'Café', 95);
      if (tardio) cafe.run(clave, instante(haceDias(n, 17, 40)), 'Café', 95);
      const corto = (n + 1) % 3 === 0;
      const sueno = Math.round((corto ? 385 : 455) + ruido(n + 7) * 40);
      resumen.run(clave, Math.round(7600 + ruido(n + 3) * 4200), sueno, Math.round(sueno * 0.17), Math.round(sueno * 0.21), Math.round(58 + ruido(n + 11) * 6));
      for (const [h, ml] of [[9, 500], [12, 500], [16, 500], [19, 250 + (n % 2) * 250]]) agua.run(clave, instante(haceDias(n, h, 10)), ml);
      const animo = corto ? 3 : 4 + (n % 4 === 0 ? 1 : 0);
      diario.run(clave, instante(haceDias(n, 21, 30)), notas[n % notas.length], animo, corto ? 2 : 4, corto ? 3 : 2);
    }
    // El resto del año, más suelto: es lo que cuenta «Tu año».
    db.prepare(`DELETE FROM workout_blocks WHERE date_key < ?`).run(hoy);
    const entreno = db.prepare(
      `INSERT INTO workout_blocks (date_key, performed_at, category, duration_minutes, rpe_intensity, applied_met, user_weight_at_time_kg, net_calories_burned)
       VALUES (?, ?, ?, ?, 'moderate', ?, 80, ?)`
    );
    const primero = Math.round((haceDias(0) - new Date(new Date().getFullYear(), 0, 1)) / 86400000);
    for (let n = primero; n >= 1; n--) {
      const clave = claveDia(haceDias(n));
      if (n > 34 && ruido(n + 21) > -0.2) agua.run(clave, instante(haceDias(n, 12, 20)), 1500);
      if (ruido(n + 31) > 0.12) {
        const pesas = n % 2 === 0;
        entreno.run(clave, instante(haceDias(n, 18, 15)), pesas ? 'weights' : 'cardio', pesas ? 45 : 30, 5, pesas ? 250 : 167);
      }
      if (n > 34 && ruido(n + 41) > 0.25) diario.run(clave, instante(haceDias(n, 21, 30)), notas[n % notas.length], 4, 4, 2);
    }
    // Ayunos 16:8 terminados las últimas semanas, cinco por semana. Se borran antes los
    // terminados para que sembrar dos veces la misma carpeta no duplique el historial.
    db.exec('DELETE FROM fasting_sessions WHERE is_completed = 1');
    const ayuno = db.prepare(
      `INSERT INTO fasting_sessions (protocol_name, target_hours, started_at, planned_end_at, actual_ended_at, is_completed)
       VALUES ('16 h', 16, ?, ?, ?, 1)`
    );
    for (let n = 21; n >= 2; n--) {
      if (n % 7 === 3 || n % 7 === 6) continue;
      const inicio = haceDias(n, 20, 30);
      const plan = new Date(inicio.getTime() + 16 * 3600000);
      const fin = new Date(inicio.getTime() + (15.5 + (ruido(n + 5) + 0.5) * 1.5) * 3600000);
      ayuno.run(instante(inicio), instante(plan), instante(fin));
    }
    db.exec('COMMIT');
  } catch (fallo) {
    db.exec('ROLLBACK');
    throw fallo;
  } finally {
    db.close();
  }
}

function ponerAvatar(carpeta) {
  const fotos = join(carpeta, 'datos', 'fotos');
  mkdirSync(fotos, { recursive: true });
  execFileSync('rsvg-convert', ['-w', '512', '-h', '512', resolve('scripts/qa/avatar-demo.svg'), '-o', join(fotos, 'perfil.png')]);
}

/**
 * Siembra la demostración completa. `invocar(comando, argumentos)` llama al puente
 * de la aplicación aislada y `evaluar` ejecuta en su webview.
 */
export async function sembrar({ carpeta, invocar, evaluar }) {
  await invocar('perfil_cambiar', {
    cambio: { nombre: NOMBRE_DEMO, alturaCm: 178, pesoMetaKg: 77, ritmoSemanalKg: -0.3, aguaMetaMl: 2500, pasosMeta: 9000, ayunoActivo: true, aparatos: ['blood_pressure', 'oxygen'], modulos: ['treatments', 'active_breaks', 'symptoms', 'checkups', 'habits'] }
  });
  ponerAvatar(carpeta);
  sembrarHistorico(carpeta);
  // Lo de hoy entra por el puente, que siempre añade: una marca por día evita que
  // sembrar dos veces la misma carpeta duplique comidas, agua, hábitos y tomas.
  const marca = join(carpeta, `.demo-sembrada-${claveDia(new Date())}`);
  if (existsSync(marca)) return;

  for (const [frase, momento] of [
    ['60 g de avena, 250 ml de leche y 1 plátano', 'breakfast'],
    ['150 g de pechuga de pollo, 150 g de arroz y ensalada', 'lunch'],
    ['1 yogur natural y 30 g de nueces', 'snack']
  ]) {
    await invocar('comida_registrar_frase', { frase, comida: momento }).catch(() => true);
  }
  for (const ml of [500, 500, 250]) await invocar('comida_beber', { ml });
  await invocar('cafeina_tomar', { fuente: 'Café', mg: 95 });

  // La noche de hoy: sin ella, Hoy no puede calcular la disposición.
  await invocar('noche_anotar', { noche: { minutos: 452, despertar: 6 * 60 + 50, pulso: 57, pasos: 6400 } });

  const ahora = new Date();
  const minutosAhora = ahora.getHours() * 60 + ahora.getMinutes();
  for (const t of [
    { nombre: 'Vitamina D', dosis: '1000 UI', tipo: 'supplement', horas: [540], reserva: 54 },
    { nombre: 'Omega 3', dosis: '1 cápsula', tipo: 'supplement', horas: [840], reserva: 21 },
    { nombre: 'Tratamiento de demostración', dosis: 'Según indicación', tipo: 'medication', horas: [(minutosAhora + 90) % 1440], reserva: 12 }
  ]) {
    await invocar('tratamiento_guardar', {
      id: null,
      tratamiento: { ...t, dias: 127, unidadesPorToma: 1, avisos: false, bajaGlucosa: false, retieneAgua: false, notas: null }
    });
  }
  const cuidado = await evaluar(`window.__TAURI_INTERNALS__.invoke('cuidado_resumen')`);
  const vitamina = cuidado.tomas.find((t) => t.nombre === 'Vitamina D');
  if (vitamina) await invocar('toma_marcar', { tratamiento: vitamina.tratamiento, hora: vitamina.hora, tomada: true });

  for (const nombre of ['Caminar 30 minutos', 'Leer 20 páginas', 'Estirar al despertar']) {
    await invocar('habito_crear', { nombre, icono: 'spark', dias: 127 });
  }
  const habitos = (await evaluar(`window.__TAURI_INTERNALS__.invoke('cuidado_resumen')`)).habitos;
  const caminar = habitos.find((h) => h.nombre === 'Caminar 30 minutos');
  if (caminar) await invocar('habito_marcar', { id: caminar.id, hecho: true });

  await invocar('vital_medir', { tipo: 'blood_pressure', principal: 118, secundario: 76, contexto: null }).catch(() => true);
  await invocar('vital_medir', { tipo: 'oxygen', principal: 98, secundario: null, contexto: null }).catch(() => true);
  await invocar('digestion_anotar', { tipo: 4, molestia: 1, nota: null });
  await invocar('cuerpo_entrenar', { categoria: 'pesas', intensidad: 'moderada', minutos: 45 }).catch(() => true);
  await invocar('cuerpo_entrenar', { categoria: 'cardio', intensidad: 'suave', minutos: 30 }).catch(() => true);

  await invocar('composicion_guardar', {
    composicion: { pesoKg: 79.4, imc: 25.1, grasaPct: 21.8, musculoKg: 59.2, aguaPct: 56.1, grasaVisceral: 11, huesoKg: 3.3, proteinaPct: 18.4, metabolismoBasal: 1745, edadMetabolica: 33, masaMagraKg: 62.1, puntuacion: 81, somatotipo: null, impedancia: 492 }
  }).catch(() => true);

  const hoy = claveDia(new Date());
  const hace40 = claveDia(haceDias(40));
  for (const [marcador, valor, dia] of [
    ['glucosaAyunas', 94, hoy],
    ['glucosaAyunas', 101, hace40],
    ['ldl', 132, hoy],
    ['hdl', 52, hoy],
    ['trigliceridos', 118, hoy],
    ['tsh', 2.1, hoy],
    ['vitaminaD', 27, hoy]
  ]) {
    await invocar('analitica_anotar', { resultado: { dia, marcador, valor, nota: null, referenciaVault: null } }).catch(() => true);
  }
  for (const texto of ['¿Repito el análisis de glucosa en seis meses?', '¿Conviene seguir con la vitamina D en invierno?']) {
    await invocar('pregunta_anotar', { texto });
  }
  await invocar('bienestar_guardar', { respuestas: [4, 3, 4, 3, 4] });

  for (const clave of ['Rolled oats', 'Whole milk', 'Ripe banana', 'Whole egg, boiled or scrambled', 'Grilled chicken breast', 'Cooked white rice']) {
    await invocar('cocina_despensa', { clave, tiene: true });
  }
  await invocar('plan_rellenar', { dia: null });

  // Una rutina equilibrada de dos días: empuje, tirón, piernas y núcleo, para que el
  // estudio muestre el mapa y la balanza sin avisos de desequilibrio.
  const bloques = [
    ['Pushups', 1, 3],
    ['Inverted_Row', 1, 4],
    ['Bodyweight_Squat', 1, 3],
    ['Plank', 1, 3],
    ['Dumbbell_Shoulder_Press', 4, 3],
    ['One-Arm_Dumbbell_Row', 4, 4],
    ['Butt_Lift_Bridge', 4, 3]
  ].map(([ejercicio, dia, series]) => ({ ejercicio, dia, series, repeticiones: 12, descansoS: 60 }));
  if (bloques.length) await invocar('rutina_guardar', { id: null, nombre: 'Fuerza en casa', lugar: 'casa', bloques });

  await invocar('libre_crear', { contador: { clave: 'soda', nombre: null, haceDias: 46, costeDiario: 3500, unidadesDiarias: 2, minutosDiarios: null, motivo: null } });

  // Un ayuno de 16 h en curso, a 14 h 30 min: las capturas no dependen de la hora a la
  // que se generan y el anillo muestra progreso, no una meta ya rebasada.
  await invocar('ayuno_empezar', { protocolo: '16 h', horas: 16, haceMinutos: 870 }).catch(() => true);

  await evaluar(`window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:'datos:cambio',payload:null}).then(()=>true)`);
  await esperar(800);
  writeFileSync(marca, '');
}
