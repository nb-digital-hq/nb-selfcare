/**
 * Etiquetas humanas y formato de los campos que aparecen en «Por revisar».
 *
 * Los nombres de columna del esquema compartido con NB SelfCare Mobile nunca se
 * enseñan tal cual: cada uno tiene su rótulo en español, inglés y portugués.
 * Los campos técnicos (identificadores, marcas de tiempo internas, JSON) no se
 * muestran: no ayudan a decidir qué versión conservar.
 */
import { idioma } from './idioma.svelte';

type Rotulos = Record<string, readonly [es: string, en: string, pt: string]>;

/* check-i18n: diccionario trilingüe; cada fila lleva sus tres idiomas. */
const ROTULOS: Rotulos = {
  action_type: ['Tipo de acción', 'Action type', 'Tipo de ação'],
  active_calories_from_steps: ['Calorías por pasos', 'Calories from steps', 'Calorias por passos'],
  active_diet_archetype: ['Dieta activa', 'Active diet', 'Dieta ativa'],
  active_diet_phase: ['Fase de la dieta', 'Diet phase', 'Fase da dieta'],
  active_diet_phase_started_at: ['Inicio de la fase', 'Phase start', 'Início da fase'],
  actual_ended_at: ['Fin real', 'Actual end', 'Fim real'],
  affects_water_retention: [
    'Afecta a la retención de líquidos',
    'Affects water retention',
    'Afeta a retenção de líquidos'
  ],
  amount: ['Cantidad', 'Amount', 'Quantidade'],
  applied_met: ['Intensidad (MET)', 'Intensity (MET)', 'Intensidade (MET)'],
  banked_seconds: ['Tiempo acumulado', 'Banked time', 'Tempo acumulado'],
  barcode: ['Código de barras', 'Barcode', 'Código de barras'],
  basal_metabolic_rate_kcal: [
    'Metabolismo basal (kcal)',
    'Basal metabolic rate (kcal)',
    'Metabolismo basal (kcal)'
  ],
  base_grams: ['Gramos base', 'Base grams', 'Gramas base'],
  biological_sex: ['Sexo biológico', 'Biological sex', 'Sexo biológico'],
  birth_date: ['Fecha de nacimiento', 'Date of birth', 'Data de nascimento'],
  bmi: ['IMC', 'BMI', 'IMC'],
  body_fat_percentage: ['Grasa corporal (%)', 'Body fat (%)', 'Gordura corporal (%)'],
  body_score: ['Puntuación corporal', 'Body score', 'Pontuação corporal'],
  bone_mass_kg: ['Masa ósea (kg)', 'Bone mass (kg)', 'Massa óssea (kg)'],
  brand: ['Marca', 'Brand', 'Marca'],
  bristol_type: ['Tipo Bristol', 'Bristol type', 'Tipo Bristol'],
  caffeine_bedtime_cutoff_hours: [
    'Sin cafeína antes de dormir (h)',
    'Caffeine cutoff before bed (h)',
    'Sem cafeína antes de dormir (h)'
  ],
  caffeine_mg: ['Cafeína (mg)', 'Caffeine (mg)', 'Cafeína (mg)'],
  calcium_mg_per100g: ['Calcio (mg/100 g)', 'Calcium (mg/100 g)', 'Cálcio (mg/100 g)'],
  calorie_target_kcal: [
    'Objetivo de calorías (kcal)',
    'Calorie target (kcal)',
    'Meta de calorias (kcal)'
  ],
  carbs_per100g: ['Hidratos (g/100 g)', 'Carbs (g/100 g)', 'Carboidratos (g/100 g)'],
  carbs_per_serving: [
    'Hidratos por ración (g)',
    'Carbs per serving (g)',
    'Carboidratos por porção (g)'
  ],
  carbs_target_g: ['Objetivo de hidratos (g)', 'Carb target (g)', 'Meta de carboidratos (g)'],
  category: ['Categoría', 'Category', 'Categoria'],
  celebrated_milestones: ['Hitos celebrados', 'Celebrated milestones', 'Marcos celebrados'],
  completed_at: ['Completado', 'Completed', 'Concluído'],
  content: ['Contenido', 'Content', 'Conteúdo'],
  context: ['Contexto', 'Context', 'Contexto'],
  cooked_total_weight_grams: ['Peso cocinado (g)', 'Cooked weight (g)', 'Peso cozido (g)'],
  custom_name: ['Nombre propio', 'Custom name', 'Nome personalizado'],
  cycle_end_date: ['Fin del ciclo', 'Cycle end', 'Fim do ciclo'],
  cycle_length_days: [
    'Duración del ciclo (días)',
    'Cycle length (days)',
    'Duração do ciclo (dias)'
  ],
  cycle_start_date: ['Inicio del ciclo', 'Cycle start', 'Início do ciclo'],
  daily_cost: ['Coste diario', 'Daily cost', 'Custo diário'],
  daily_minutes: ['Minutos al día', 'Minutes per day', 'Minutos por dia'],
  daily_sleep_goal_hours: ['Objetivo de sueño (h)', 'Sleep goal (h)', 'Meta de sono (h)'],
  daily_steps_goal: ['Objetivo de pasos', 'Steps goal', 'Meta de passos'],
  daily_units: ['Unidades al día', 'Units per day', 'Unidades por dia'],
  daily_water_goal_ml: ['Objetivo de agua (ml)', 'Water goal (ml)', 'Meta de água (ml)'],
  date_key: ['Día', 'Day', 'Dia'],
  default_meal_type: ['Comida habitual', 'Usual meal', 'Refeição habitual'],
  default_serving_grams: ['Ración habitual (g)', 'Usual serving (g)', 'Porção habitual (g)'],
  description: ['Descripción', 'Description', 'Descrição'],
  diet_archetype: ['Tipo de dieta', 'Diet type', 'Tipo de dieta'],
  discomfort_level: ['Malestar', 'Discomfort', 'Desconforto'],
  done_at: ['Hecho', 'Done', 'Feito'],
  dosage: ['Dosis', 'Dosage', 'Dose'],
  duration_minutes: ['Duración (min)', 'Duration (min)', 'Duração (min)'],
  duration_seconds: ['Duración', 'Duration', 'Duração'],
  energy_level: ['Energía', 'Energy', 'Energia'],
  estimated_completion_date: ['Fecha estimada', 'Estimated date', 'Data estimada'],
  fat_per100g: ['Grasas (g/100 g)', 'Fat (g/100 g)', 'Gorduras (g/100 g)'],
  fat_per_serving: ['Grasas por ración (g)', 'Fat per serving (g)', 'Gorduras por porção (g)'],
  fat_target_g: ['Objetivo de grasas (g)', 'Fat target (g)', 'Meta de gorduras (g)'],
  fiber_per100g: ['Fibra (g/100 g)', 'Fibre (g/100 g)', 'Fibra (g/100 g)'],
  fiber_per_serving: ['Fibra por ración (g)', 'Fibre per serving (g)', 'Fibra por porção (g)'],
  first_started_at: ['Primer inicio', 'First started', 'Primeiro início'],
  flow_intensity: ['Intensidad del flujo', 'Flow intensity', 'Intensidade do fluxo'],
  grams_consumed: ['Gramos', 'Grams', 'Gramas'],
  has_eating_disorder_history: [
    'Antecedentes de trastorno alimentario',
    'Eating disorder history',
    'Histórico de transtorno alimentar'
  ],
  has_impedance_contraindication: [
    'Contraindicación de impedancia',
    'Impedance contraindication',
    'Contraindicação de impedância'
  ],
  height_cm: ['Altura (cm)', 'Height (cm)', 'Altura (cm)'],
  hip_cm: ['Cadera (cm)', 'Hip (cm)', 'Quadril (cm)'],
  impedance_ohms: ['Impedancia (Ω)', 'Impedance (Ω)', 'Impedância (Ω)'],
  intensity: ['Intensidad', 'Intensity', 'Intensidade'],
  interval_months: ['Cada (meses)', 'Every (months)', 'A cada (meses)'],
  iron_mg_per100g: ['Hierro (mg/100 g)', 'Iron (mg/100 g)', 'Ferro (mg/100 g)'],
  is_archived: ['Archivado', 'Archived', 'Arquivado'],
  is_completed: ['Completado', 'Completed', 'Concluído'],
  is_current_active: ['Activo ahora', 'Currently active', 'Ativo agora'],
  is_cycle_tracking_enabled: ['Seguimiento del ciclo', 'Cycle tracking', 'Acompanhamento do ciclo'],
  is_enabled: ['Activado', 'Enabled', 'Ativado'],
  is_fasting_enabled: ['Ayuno activado', 'Fasting enabled', 'Jejum ativado'],
  is_favorite: ['Favorito', 'Favourite', 'Favorito'],
  is_manual_macro_mode: ['Macros manuales', 'Manual macros', 'Macros manuais'],
  is_water_retention_spike: [
    'Pico por retención de líquidos',
    'Water retention spike',
    'Pico por retenção de líquidos'
  ],
  kcal: ['Calorías (kcal)', 'Calories (kcal)', 'Calorias (kcal)'],
  kcal_per100g: ['Calorías (kcal/100 g)', 'Calories (kcal/100 g)', 'Calorias (kcal/100 g)'],
  kcal_per_serving: ['Calorías por ración', 'Calories per serving', 'Calorias por porção'],
  kind: ['Tipo', 'Kind', 'Tipo'],
  last_used_at: ['Último uso', 'Last used', 'Último uso'],
  lean_body_mass_kg: ['Masa magra (kg)', 'Lean mass (kg)', 'Massa magra (kg)'],
  logged_at: ['Registrado', 'Logged', 'Registrado'],
  longest_streak_seconds: ['Racha más larga', 'Longest streak', 'Maior sequência'],
  lowers_glucose: ['Baja la glucosa', 'Lowers glucose', 'Reduz a glicose'],
  magnesium_mg_per100g: ['Magnesio (mg/100 g)', 'Magnesium (mg/100 g)', 'Magnésio (mg/100 g)'],
  magnesium_mg_per_serving: [
    'Magnesio por ración (mg)',
    'Magnesium per serving (mg)',
    'Magnésio por porção (mg)'
  ],
  manual_carbs_g: ['Hidratos manuales (g)', 'Manual carbs (g)', 'Carboidratos manuais (g)'],
  manual_fat_g: ['Grasas manuales (g)', 'Manual fat (g)', 'Gorduras manuais (g)'],
  manual_kcal_target: [
    'Calorías manuales (kcal)',
    'Manual calories (kcal)',
    'Calorias manuais (kcal)'
  ],
  manual_protein_g: ['Proteína manual (g)', 'Manual protein (g)', 'Proteína manual (g)'],
  meal_type: ['Comida', 'Meal', 'Refeição'],
  measured_at: ['Medido', 'Measured', 'Medido'],
  metabolic_age: ['Edad metabólica', 'Metabolic age', 'Idade metabólica'],
  mood_score: ['Ánimo', 'Mood', 'Humor'],
  motivation: ['Motivación', 'Motivation', 'Motivação'],
  muscle_mass_kg: ['Masa muscular (kg)', 'Muscle mass (kg)', 'Massa muscular (kg)'],
  name: ['Nombre', 'Name', 'Nome'],
  neck_cm: ['Cuello (cm)', 'Neck (cm)', 'Pescoço (cm)'],
  net_calories_burned: ['Calorías quemadas', 'Calories burned', 'Calorias queimadas'],
  note: ['Nota', 'Note', 'Nota'],
  notes: ['Notas', 'Notes', 'Notas'],
  nova_group: ['Grupo NOVA', 'NOVA group', 'Grupo NOVA'],
  nutri_score: ['Nutri-Score', 'Nutri-Score', 'Nutri-Score'],
  occurred_at: ['Cuándo', 'When', 'Quando'],
  percent_score: ['Puntuación (%)', 'Score (%)', 'Pontuação (%)'],
  performed_at: ['Realizado', 'Performed', 'Realizado'],
  pet_name: ['Nombre de Nibi', 'Nibi’s name', 'Nome do Nibi'],
  plan_name: ['Plan', 'Plan', 'Plano'],
  planned_end_at: ['Fin previsto', 'Planned end', 'Fim previsto'],
  portion_multiplier: ['Raciones', 'Servings', 'Porções'],
  potassium_mg_per100g: ['Potasio (mg/100 g)', 'Potassium (mg/100 g)', 'Potássio (mg/100 g)'],
  potassium_mg_per_serving: [
    'Potasio por ración (mg)',
    'Potassium per serving (mg)',
    'Potássio por porção (mg)'
  ],
  primary_value: ['Valor', 'Value', 'Valor'],
  protein_per100g: ['Proteína (g/100 g)', 'Protein (g/100 g)', 'Proteína (g/100 g)'],
  protein_per_serving: [
    'Proteína por ración (g)',
    'Protein per serving (g)',
    'Proteína por porção (g)'
  ],
  protein_percentage: ['Proteína (%)', 'Protein (%)', 'Proteína (%)'],
  protein_target_g: ['Objetivo de proteína (g)', 'Protein target (g)', 'Meta de proteína (g)'],
  protocol_name: ['Protocolo', 'Protocol', 'Protocolo'],
  raw_grams: ['Gramos en crudo', 'Raw grams', 'Gramas cruas'],
  reminders_enabled: ['Recordatorios', 'Reminders', 'Lembretes'],
  resting_heart_rate_bpm: [
    'Pulso en reposo (lpm)',
    'Resting heart rate (bpm)',
    'Frequência em repouso (bpm)'
  ],
  rpe_intensity: ['Esfuerzo percibido', 'Perceived effort', 'Esforço percebido'],
  secondary_value: ['Segundo valor', 'Second value', 'Segundo valor'],
  serving_label: ['Ración', 'Serving', 'Porção'],
  sleep_deep_minutes: ['Sueño profundo (min)', 'Deep sleep (min)', 'Sono profundo (min)'],
  sleep_duration_minutes: ['Sueño (min)', 'Sleep (min)', 'Sono (min)'],
  sleep_multiplier_applied: ['Ajuste por sueño', 'Sleep adjustment', 'Ajuste por sono'],
  sleep_rem_minutes: ['Sueño REM (min)', 'REM sleep (min)', 'Sono REM (min)'],
  slot_minutes: ['Hora', 'Time', 'Hora'],
  sodium_mg_per100g: ['Sodio (mg/100 g)', 'Sodium (mg/100 g)', 'Sódio (mg/100 g)'],
  sodium_mg_per_serving: [
    'Sodio por ración (mg)',
    'Sodium per serving (mg)',
    'Sódio por porção (mg)'
  ],
  somatotype: ['Somatotipo', 'Somatotype', 'Somatótipo'],
  source: ['Origen', 'Source', 'Origem'],
  source_name: ['Origen', 'Source', 'Origem'],
  spike_explanation: ['Explicación del pico', 'Spike explanation', 'Explicação do pico'],
  standard_drinks: ['Bebidas estándar', 'Standard drinks', 'Doses padrão'],
  started_at: ['Inicio', 'Started', 'Início'],
  steps_count: ['Pasos', 'Steps', 'Passos'],
  stock_units: ['Existencias', 'Stock', 'Estoque'],
  streak_seconds: ['Racha', 'Streak', 'Sequência'],
  stress_level: ['Estrés', 'Stress', 'Estresse'],
  sugar_per100g: ['Azúcar (g/100 g)', 'Sugar (g/100 g)', 'Açúcar (g/100 g)'],
  symptom: ['Síntoma', 'Symptom', 'Sintoma'],
  taken_at: ['Tomado', 'Taken', 'Tomado'],
  takes_hypoglycemic_medication: [
    'Toma hipoglucemiantes',
    'Takes glucose-lowering medication',
    'Toma hipoglicemiantes'
  ],
  target_bedtime_minutes: ['Hora de dormir', 'Bedtime', 'Hora de dormir'],
  target_hours: ['Objetivo (h)', 'Target (h)', 'Meta (h)'],
  target_time_of_day_minutes: ['Hora prevista', 'Scheduled time', 'Hora prevista'],
  target_weight_kg: ['Peso objetivo (kg)', 'Target weight (kg)', 'Peso meta (kg)'],
  times_used: ['Veces usado', 'Times used', 'Vezes usado'],
  total_carbs_g: ['Hidratos totales (g)', 'Total carbs (g)', 'Carboidratos totais (g)'],
  total_fat_g: ['Grasas totales (g)', 'Total fat (g)', 'Gorduras totais (g)'],
  total_fiber_g: ['Fibra total (g)', 'Total fibre (g)', 'Fibra total (g)'],
  total_kcal: ['Calorías totales (kcal)', 'Total calories (kcal)', 'Calorias totais (kcal)'],
  total_magnesium_mg: ['Magnesio total (mg)', 'Total magnesium (mg)', 'Magnésio total (mg)'],
  total_potassium_mg: ['Potasio total (mg)', 'Total potassium (mg)', 'Potássio total (mg)'],
  total_protein_g: ['Proteína total (g)', 'Total protein (g)', 'Proteína total (g)'],
  total_sodium_mg: ['Sodio total (mg)', 'Total sodium (mg)', 'Sódio total (mg)'],
  total_yield_servings: ['Raciones que salen', 'Servings yielded', 'Porções rendidas'],
  trend_weight_kg: ['Peso de tendencia (kg)', 'Trend weight (kg)', 'Peso de tendência (kg)'],
  units: ['Unidades', 'Units', 'Unidades'],
  units_per_dose: ['Unidades por toma', 'Units per dose', 'Unidades por dose'],
  user_weight_at_time_kg: [
    'Peso en ese momento (kg)',
    'Weight at the time (kg)',
    'Peso no momento (kg)'
  ],
  validated_body_fat_percentage: [
    'Grasa corporal validada (%)',
    'Validated body fat (%)',
    'Gordura corporal validada (%)'
  ],
  variant: ['Variante', 'Variant', 'Variante'],
  visceral_fat_index: ['Grasa visceral', 'Visceral fat', 'Gordura visceral'],
  vitamin_b12_ug_per100g: [
    'Vitamina B12 (µg/100 g)',
    'Vitamin B12 (µg/100 g)',
    'Vitamina B12 (µg/100 g)'
  ],
  vitamin_c_mg_per100g: ['Vitamina C (mg/100 g)', 'Vitamin C (mg/100 g)', 'Vitamina C (mg/100 g)'],
  vitamin_d_ug_per100g: ['Vitamina D (µg/100 g)', 'Vitamin D (µg/100 g)', 'Vitamina D (µg/100 g)'],
  volume_ml: ['Volumen (ml)', 'Volume (ml)', 'Volume (ml)'],
  waist_cm: ['Cintura (cm)', 'Waist (cm)', 'Cintura (cm)'],
  wake_time_minutes: ['Hora de despertar', 'Wake-up time', 'Hora de acordar'],
  was_taken: ['Tomado', 'Taken', 'Tomado'],
  water_percentage: ['Agua corporal (%)', 'Body water (%)', 'Água corporal (%)'],
  weekly_goal_rate_kg: ['Ritmo semanal (kg)', 'Weekly rate (kg)', 'Ritmo semanal (kg)'],
  weight_kg: ['Peso (kg)', 'Weight (kg)', 'Peso (kg)']
};

const OTRO = ['Otro dato', 'Other detail', 'Outro dado'] as const;
const SI = ['Sí', 'Yes', 'Sim'] as const;
const NO = ['No', 'No', 'Não'] as const;

const posicion = () => (({ es: 0, en: 1, pt: 2 }) as const)[idioma()] ?? 0;

/** Campos internos que no ayudan a decidir: no se enseñan. */
export function esTecnico(campo: string): boolean {
  return (
    (campo === 'id' ||
      campo.endsWith('_id') ||
      campo.endsWith('_json') ||
      campo.endsWith('_bitmask') ||
      campo.endsWith('_key') ||
      campo === 'created_at' ||
      campo === 'updated_at' ||
      campo === 'sort_order' ||
      campo === 'milestone_order') &&
    campo !== 'date_key'
  );
}

/** El rótulo traducido de un campo; nunca el nombre de la columna. */
export function rotuloCampo(campo: string): string {
  return (ROTULOS[campo] ?? OTRO)[posicion()];
}

const BOOLEANO = /^(is|has|was|takes|lowers|affects)_|_enabled$/;
const HORA_DEL_DIA = /^(target_bedtime|wake_time|target_time_of_day|slot)_minutes$/;
const FECHA_ISO = /^\d{4}-\d{2}-\d{2}(T[\d:.]+(Z|[+-]\d{2}:?\d{2})?)?$/;

function fecha(campo: string, valor: string, numero: number): string | null {
  if (FECHA_ISO.test(valor)) {
    const f = new Date(valor);
    if (Number.isNaN(f.getTime())) return null;
    return new Intl.DateTimeFormat(idioma(), {
      dateStyle: 'medium',
      ...(valor.length > 10 ? { timeStyle: 'short' } : {})
    }).format(f);
  }
  const esFecha = campo.endsWith('_at') || campo.endsWith('_date');
  if (!esFecha || !Number.isFinite(numero) || numero <= 1e9) return null;
  const f = new Date(numero > 1e11 ? numero : numero * 1000);
  return new Intl.DateTimeFormat(idioma(), { dateStyle: 'medium', timeStyle: 'short' }).format(f);
}

function booleano(campo: string, valor: string): string | null {
  if (!BOOLEANO.test(campo)) return null;
  if (valor === '1' || valor === 'true') return SI[posicion()];
  if (valor === '0' || valor === 'false') return NO[posicion()];
  return null;
}

function horaDelDia(campo: string, numero: number): string | null {
  if (!HORA_DEL_DIA.test(campo) || !Number.isFinite(numero)) return null;
  const m = ((Math.round(numero) % 1440) + 1440) % 1440;
  return `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;
}

/** Un valor tal como lo leería una persona: fechas, horas, sí/no y cifras locales. */
export function valorCampo(campo: string, valor: string | null): string {
  if (valor === null || valor === '') return '—';
  const numero = valor.trim() === '' ? Number.NaN : Number(valor);
  const legible =
    booleano(campo, valor) ?? horaDelDia(campo, numero) ?? fecha(campo, valor, numero);
  if (legible !== null) return legible;
  if (Number.isFinite(numero))
    return new Intl.NumberFormat(idioma(), { maximumFractionDigits: 2 }).format(numero);
  return valor;
}
