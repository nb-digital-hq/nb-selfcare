import type { Forma } from '../forma';
import type { TextosEscritorio } from './es';

interface Cifras {
  con: number;
  sin: number;
  diasCon: number;
  diasSin: number;
}
const n1 = (v: number) => v.toLocaleString('en', { maximumFractionDigits: 1 });

export const enEscritorio: Forma<TextosEscritorio> = {
  comun: {
    noEsDiagnostico:
      'NB SelfCare is not a medical device. What you see here guides your self-care and does not replace the advice of a health professional.',
    pdfGuardado: 'PDF saved.'
  },
  categorias: {
    proteinas: 'Protein',
    lacteos: 'Dairy',
    frutasYVerduras: 'Fruit and vegetables',
    cereales: 'Grains and bread',
    legumbres: 'Legumes',
    despensa: 'Pantry'
  },
  cocina: {
    sub: 'Simple recipes with their numbers per serving. Mark what you have and we tell you what you can cook today.',
    recetas: 'Recipes',
    nevera: "What's in the fridge",
    buscar: 'Search by dish or ingredient',
    todos: 'All',
    tiempo: 'Time',
    hasta: (m: number) => `Up to ${m} min`,
    cualquiera: 'Any',
    proteina: 'Protein',
    alMenos: (g: number) => `At least ${g} g`,
    dificultad: 'Difficulty',
    facil: 'Easy',
    media: 'Easy or medium',
    presupuesto: 'Budget',
    economica: 'Low cost',
    moderada: 'Low or medium cost',
    queHay: 'What you have at home',
    marcados: (n: number) => (n === 1 ? '1 ingredient marked' : `${n} ingredients marked`),
    neveraSub:
      'Tap what you have. Recipes are sorted by what is already there: at the top, what you can cook today; further down, what you still need to buy.',
    sinRecetas: 'No recipes match those filters.',
    proteinaCorta: 'protein',
    tienesTodo: 'You have everything to cook it today.',
    faltan: (porcentaje: number, lista: string) =>
      porcentaje === 0
        ? `To make it you need: ${lista}.`
        : `You already have ${porcentaje}%. Still useful: ${lista}.`,
    volver: 'Back to recipes',
    resumenReceta: (min: number, raciones: number) =>
      `${min} min · ${raciones === 1 ? '1 serving' : `${raciones} servings`}`,
    porRacion: 'per serving',
    veces: (v: number) => `${v}x`,
    escala: 'Amount',
    ingredientes: 'Ingredients',
    comiEsto: 'I ate this',
    raciones: 'Servings',
    registrar: 'Log in Food',
    temporizador: (paso: number) => `Timer for step ${paso}`,
    temporizadorListo: (paso: number, receta: string) =>
      `The timer for step ${paso} of “${receta}” is done.`
  },
  semana: {
    unidades: (n: number) => (n === 1 ? '1 unit' : `${n} units`),
    anotarPrecios: 'Add prices',
    ocultarPrecios: 'Hide prices',
    sub: 'Plan the week’s meals and the shopping list builds itself, adding up repeats and leaving out what you already have.',
    plan: 'Meal plan',
    compra: 'Shopping list',
    anterior: 'Previous week',
    siguiente: 'Next week',
    estaSemana: 'This week',
    rellenar: 'Fill the gaps',
    rellenado: (n: number) =>
      n === 0 ? 'There were no gaps.' : n === 1 ? '1 meal added.' : `${n} meals added.`,
    alMovil: 'Take to the phone',
    tituloLista: (semana: string) => `NB SelfCare · Groceries for the week of ${semana}`,
    guardarLista: 'Save the shopping list',
    listaGuardada: 'List saved. Open it on the phone from the folder where you saved it.',
    totalSemana: (kcal: string) => `Planned for the week: ${kcal} kcal.`,
    quitar: (nombre: string) => `Remove ${nombre}`,
    listaVacia: 'Nothing to buy yet.',
    listaVaciaSub: 'Add recipes to the week’s plan and the list fills itself.',
    porComprar: (n: number) => (n === 1 ? '1 item to buy' : `${n} items to buy`),
    enCasa: 'At home',
    precio: 'Price/kg',
    precioKg: (nombre: string) => `Price per kilo of ${nombre}`,
    costoEstimado: 'Estimated cost',
    sinPrecio: (n: number) =>
      n === 1
        ? '1 item without a price is not in the total.'
        : `${n} items without a price are not in the total.`,
    capital:
      'The prices you enter stay on this computer and take priority. Where you entered none, NB Capital’s price is used if it publishes one on this computer.',
    deCapital: (n: number, moneda: string) =>
      n === 1
        ? `1 price comes from NB Capital (${moneda}).`
        : `${n} prices come from NB Capital (${moneda}).`,
    precioCapital: (nombre: string) => `Price per kilo of ${nombre} from NB Capital`,
    deNbCapital: 'NB Capital',
    elegirReceta: 'Choose a recipe'
  },
  rutinas: {
    verMas: 'Show more',
    sub: 'Build your exercise week at home or at the gym. The map warns you if a part of the body gets no work.',
    nueva: 'New workout',
    nombre: 'Name',
    nombreEjemplo: 'For example: Strength at home',
    lugar: 'Where you train',
    casa: 'At home',
    gimnasio: 'At the gym',
    anadirAl: 'Add exercises to',
    vacia: 'There are no exercises for this day.',
    vaciaSub: 'Open the catalog to add exercises to the selected day.',
    minutos: (m: number) => `about ${m} min`,
    series: 'Sets',
    nSeries: (n: number) => (n === 1 ? '1 set' : `${n} sets`),
    repeticiones: 'Repetitions',
    nRepeticiones: (n: number) => (n === 1 ? '1 time' : `${n} times`),
    segundos: 'Seconds',
    nSegundos: (n: number) => `${n} s`,
    descanso: 'Rest',
    nDescanso: (s: number) => (s === 0 ? 'No rest' : `${s} s rest`),
    guardar: 'Save workout',
    alMovil: 'Send to phone',
    enviada: 'Your training days will reach the phone on the next sync.',
    exportar: 'Save as file',
    guardarArchivo: 'Save the workout',
    archivoGuardado: 'Workout saved as a file.',
    equilibrio: 'Balance of your week',
    mapa: 'Body map: tap an area to see its exercises',
    empujeTiron: (empuje: number, tiron: number) =>
      `Pushing sets: ${empuje} · Pulling sets: ${tiron}`,
    ejercicios: 'Exercises',
    ejerciciosDe: (zona: string) => `Exercises for ${zona.toLowerCase()}`,
    buscar: 'Search exercise',
    fuente: 'Public domain exercise catalog.',
    guardadas: 'Your workouts',
    ningunaGuardada: 'You have not saved any workout yet.',
    salir: 'Leave without saving?',
    salirAviso: 'The changes to this workout will be lost.',
    salirConfirmar: 'Leave without saving',
    resumen: (ejercicios: number, dias: number) =>
      `${ejercicios} exercises · ${dias === 1 ? '1 day' : `${dias} days`} a week`
  },
  avisosRutina: {
    muchoEmpujePocaEspalda:
      'Lots of pushing and little back: add a pulling exercise, such as a row.',
    muchoTironPocoPecho: 'Lots of pulling and little pushing: add push-ups or a press.',
    sinPiernas: 'Your legs get no work this week.',
    sinTronco: 'Your abs and midsection need some work.',
    diaLargo: 'One day takes more than 75 minutes: you may want to split it.',
    sinDescanso: 'There is no rest day: your body also improves while resting.'
  },
  zonas: {
    pecho: 'Chest',
    espalda: 'Back',
    hombros: 'Shoulders',
    brazos: 'Arms',
    tronco: 'Abs',
    gluteos: 'Glutes',
    piernas: 'Legs',
    cuello: 'Neck'
  },
  niveles: {
    beginner: 'To get started',
    intermediate: 'Intermediate',
    expert: 'Advanced'
  },
  causas: {
    sub: 'We cross your own records from the last months and tell you, in plain words, which things tend to go together.',
    exportar: 'Life summary as PDF',
    titulo: 'What your days say',
    sinHallazgos: 'Nothing clear yet.',
    sinHallazgosSub: (dias: number) =>
      `With ${dias} days of data no pattern shows yet. Keep logging sleep, energy, food and coffee: they will start to appear in a few weeks.`,
    basadoEn: (con: number, sin: number) => `Based on ${con} days versus ${sin} days.`,
    masDatos: 'Have data from another device? Import your history',
    cafe: "Today's coffee in your body",
    cafeSub: (limite: string) =>
      `Caffeine takes about 5.5 hours to drop by half. To sleep better, try to have the last cup before ${limite}.`,
    dormir: 'Bed',
    limite: 'Cutoff time',
    simulador: 'What if I change this?',
    simuladorSub: 'A simple calculation to give you an idea. It is not an exact prediction.',
    ultimaTaza: 'Last cup of the day',
    tazas: 'Cups a day',
    tipoTaza: 'Kind of drink',
    te: 'Tea',
    expreso: 'Espresso',
    filtrado: 'Filter coffee',
    grande: 'Large coffee',
    cambioComida: 'Change in what you eat',
    kcalDia: (v: number) => (v === 0 ? 'Same as now' : `${v > 0 ? '+' : ''}${v} kcal a day`),
    durante: 'For',
    semanas: (n: number) => `${n} weeks`,
    alDormir: 'Caffeine at bedtime',
    puedeCostar: 'It may make it harder to fall asleep.',
    noDeberiaNotarse: 'It should not be noticeable at bedtime.',
    peso: 'Approximate weight change',
    pesoSub: (s: number) => `In ${s} weeks, if you keep the change.`,
    resumenTitulo: 'NB SelfCare · Life summary',
    resumenSub: 'The last 90 days, calculated on this computer.',
    medias: 'Your averages',
    guardarResumen: 'Save the life summary',
    etiquetas: {
      sueno: 'Hours of sleep',
      pasos: 'Steps a day',
      kcal: 'Calories a day',
      agua: 'Water a day (ml)',
      energia: 'Energy (1 to 5)',
      animo: 'Mood (1 to 5)'
    }
  },
  hallazgos: {
    cafeTardeSueno: (h: Cifras) =>
      `On days with coffee after the cut-off you slept ${n1(h.con)} h; on the others, ${n1(h.sin)} h.`,
    fibraEnergia: (h: Cifras) =>
      `On days with plenty of fiber your energy was ${n1(h.con)} out of 5; on the others, ${n1(h.sin)}.`,
    entrenoAnimo: (h: Cifras) =>
      `On days you moved for at least 20 minutes your mood was ${n1(h.con)}; on the others, ${n1(h.sin)}.`,
    aguaEnergia: (h: Cifras) =>
      `On days you drank at least a litre and a half of water your energy was ${n1(h.con)}; on the others, ${n1(h.sin)}.`,
    ultraprocesadoDigestion: (h: Cifras) =>
      `After days with many ultra-processed foods your digestive discomfort was ${n1(h.con)}; after the others, ${n1(h.sin)}.`,
    ayunoEnergia: (h: Cifras) =>
      `The day after completing a fast your energy was ${n1(h.con)}; on the others, ${n1(h.sin)}.`,
    suenoEnergia: (h: Cifras) =>
      `After sleeping 7 hours or more your energy was ${n1(h.con)}; after sleeping less, ${n1(h.sin)}.`
  },
  carpeta: {
    sub: 'Your tests and check-ups in one place, with how they change and the questions for your next appointment.',
    anotar: 'Add a result',
    hoja: 'Appointment sheet',
    resultados: 'Your results',
    vacia: 'You have not added any result yet.',
    vaciaSub:
      'Copy the values of your blood tests or check-ups here to see how they change over time.',
    orientativo: (rango: string) =>
      `Guide range: ${rango}. Your lab’s range is the one that counts.`,
    enVault: (nombre: string) => `In NB Vault: ${nombre}`,
    preguntas: 'Questions for the appointment',
    preguntasSub:
      'Write down what you want to ask so you do not forget; it will appear on the sheet.',
    preguntaEjemplo: 'Should I repeat any test?',
    marcador: 'What was measured',
    valor: (unidad: string) => `Value (${unidad})`,
    vault: 'Document name in NB Vault (optional)',
    vaultEjemplo: 'For example: March blood test',
    vaultSub:
      'Only a reminder of where you keep the report. NB SelfCare does not open or read that file.',
    hojaTitulo: 'Summary for the medical appointment',
    generado: 'Generated with NB SelfCare',
    edad: 'Age',
    tratamientos: 'Treatments I take now',
    sinTratamientos: 'No treatments recorded.',
    signos: 'Latest measurements',
    sinSignos: 'No measurements recorded.',
    tendencias: 'Trends',
    peso: 'Weight (trend, 90 days)',
    analisis: 'Latest tests',
    sinAnalisis: 'No tests recorded.',
    sinPreguntas: 'No pending questions.',
    guardarHoja: 'Save the appointment sheet'
  },
  marcadores: {
    glucosaAyunas: 'Fasting glucose',
    hba1c: 'Glycated hemoglobin (HbA1c)',
    colesterolTotal: 'Total cholesterol',
    ldl: 'LDL cholesterol',
    hdl: 'HDL cholesterol',
    trigliceridos: 'Triglycerides',
    tsh: 'Thyroid (TSH)',
    vitaminaD: 'Vitamin D',
    vitaminaB12: 'Vitamin B12',
    ferritina: 'Ferritin (iron stores)',
    hemoglobina: 'Hemoglobin',
    creatinina: 'Creatinine (kidney)',
    acidoUrico: 'Uric acid',
    alt: 'Liver (ALT)',
    ast: 'Liver (AST)',
    pcr: 'C-reactive protein (inflammation)',
    sodio: 'Sodium',
    potasio: 'Potassium'
  },
  posiciones: {
    dentro: 'Within range',
    debajo: 'Below',
    encima: 'Above',
    sinRango: 'No range'
  },
  aprender: {
    sinEjercicios: 'There are no recommended exercises for this area.',
    sub: 'The basics, no hype: how to move with good posture and what is true about what you eat.',
    cuerpo: 'Your body',
    comida: 'Your food',
    toca: 'Tap an area of the body.',
    claves: 'Good posture tips',
    empieza: 'To start at home',
    armaRutina: 'Build your workout with these exercises',
    mito: 'Myth:',
    guias: {
      pecho: {
        para: 'Your chest helps you push: getting up from the floor, opening a heavy door or moving furniture.',
        claves: [
          'Keep your shoulders away from your ears.',
          'Lower slowly and come up with control, without bouncing.',
          'If push-ups are hard, rest your hands on a table or the wall.'
        ]
      },
      espalda: {
        para: 'A strong back keeps you upright and protects your spine when carrying things.',
        claves: [
          'Squeeze your shoulder blades as if holding a pencil between them.',
          'Do not arch your lower back: tighten your belly a little.',
          'Pull with your elbows, not your hands.'
        ]
      },
      hombros: {
        para: 'Your shoulders let you reach high shelves and carry bags comfortably.',
        claves: [
          'Start light: it is a delicate joint.',
          'Raise your arms without shrugging your neck.',
          'If something pinches or hurts, stop and lower the weight.'
        ]
      },
      brazos: {
        para: 'Strong arms make carrying groceries, caring for someone or your own weight easier.',
        claves: [
          'Elbows close to your body in curls.',
          'Move only the working joint, without swinging.',
          'Breathe: let the air out as you push.'
        ]
      },
      tronco: {
        para: 'Your abs and midsection hold up the whole body and look after your back.',
        claves: [
          'In the plank, body straight from head to heels.',
          'Do not hold your breath.',
          'A few seconds done well beat a long time done badly.'
        ]
      },
      gluteos: {
        para: 'Your glutes help you climb stairs, walk steadily and protect knees and back.',
        claves: [
          'In the bridge, push through your heels.',
          'Squeeze your glutes at the top for a second.',
          'Do not arch your back to go higher.'
        ]
      },
      piernas: {
        para: 'Strong legs mean independence: getting up from a chair, walking and not falling.',
        claves: [
          'Knees pointing the same way as your toes.',
          'Go down as if you were about to sit on a chair.',
          'If it is hard, use a real chair for support.'
        ]
      },
      cuello: {
        para: 'A relaxed neck reduces headaches and the tension of long hours at a screen.',
        claves: [
          'Slow and small movements, never sudden ones.',
          'Screen at eye level.',
          'Take short breaks every hour.'
        ]
      }
    },
    fichas: [
      {
        titulo: 'Protein',
        texto:
          'It helps keep your muscles, especially as you age. Spreading it across meals works better than having it all at once.',
        mito: 'More protein is not always better: the extra does not turn into muscle.'
      },
      {
        titulo: 'Fiber',
        texto:
          'It is in vegetables, fruit, legumes and whole grains. It fills you up, keeps you regular and looks after your gut.',
        mito: '“Multigrain” bread is not always whole grain: check that the first ingredient says whole.'
      },
      {
        titulo: 'Water',
        texto:
          'Needs change with heat and exercise. A good sign is the colour of your urine: pale yellow.',
        mito: 'You do not have to force yourself to drink if you are not thirsty and your urine is pale.'
      },
      {
        titulo: 'Sugar',
        texto:
          'The problem is sugar added to drinks, sweets and processed foods, not the sugar in whole fruit.',
        mito: 'Honey and raw cane sugar are added sugar too.'
      },
      {
        titulo: 'Fats',
        texto: 'Olive oil, nuts, avocado and fish provide fats your body needs.',
        mito: 'Eating fat does not make you gain weight on its own: the total of what you eat is what counts.'
      },
      {
        titulo: 'Ultra-processed food',
        texto:
          'Products with long ingredient lists you would not use at home. Better as the exception.',
        mito: '“Light” or “sugar-free” does not mean healthy.'
      },
      {
        titulo: 'Salt',
        texto: 'Most salt comes from ready-made products, not from the salt shaker.',
        mito: 'Pink or sea salt has the same sodium as table salt.'
      },
      {
        titulo: 'Breakfast',
        texto: 'There is no magic time to eat. What matters is what you eat across the day.',
        mito: 'Skipping breakfast does not “switch off” your metabolism.'
      }
    ]
  },
  importar: {
    sub: 'Bring your history from watches, scales or health apps. You see what will be imported first and nothing is duplicated.',
    elegir: 'Choose file',
    xml: {
      titulo: 'Standard health XML export',
      texto: 'Weight, steps, sleep, resting pulse, blood pressure and glucose.'
    },
    csv: {
      titulo: 'Activity CSV',
      texto: 'One row per day with columns such as date, steps, weight or sleep.'
    },
    json: { titulo: 'Generic JSON', texto: 'A list of measurements with date, type and value.' },
    previa: 'Before saving',
    formatoLeido: (f: string) => `File read as: ${f}.`,
    formatos: {
      xmlSalud: 'Standard health XML export',
      csvActividad: 'Activity CSV',
      json: 'Generic JSON'
    },
    tipos: {
      peso: 'Weight',
      pasos: 'Steps',
      sueno: 'Sleep',
      pulsoReposo: 'Resting pulse',
      tension: 'Blood pressure',
      glucosa: 'Glucose'
    },
    rango: (desde: string, hasta: string) => `From ${desde} to ${hasta}`,
    nuevas: (nuevas: string, total: string) => `${nuevas} new out of ${total}`,
    nada: 'The file has no measurements NB SelfCare recognises.',
    ignoradas: (n: number) => `${n} measurements with impossible values were left out.`,
    recortado:
      'The file is very large: it was read only up to the limit. You can import the rest later.',
    confirmar: (n: number) => (n === 1 ? 'Save 1 measurement' : `Save ${n} measurements`),
    guardadas: (n: number) => (n === 1 ? '1 measurement saved.' : `${n} measurements saved.`),
    privacidad:
      'The file is read on this computer and is not sent anywhere. What you logged by hand is never overwritten.'
  },
  nutricion: {
    cubre: (p: string) => `covers ${p}%`,
    pestana: 'Nutrition',
    menu: 'Suggested menu for today',
    menuSub: (kcal: string, meta: string, prot: string) =>
      `${kcal} of ${meta} kcal and ${prot} g of protein, with recipes from the catalog.`,
    ayudante: 'What you are missing today',
    falta: (nutriente: string, cantidad: string) => `${nutriente}: ${cantidad} to go`,
    todoCubierto: 'Today you have covered protein, fiber, potassium and magnesium.',
    banco: 'Weekly calorie bank',
    bancoSub: (consumido: string, meta: string, porDia: string) =>
      `You have had ${consumido} of ${meta} kcal this week. About ${porDia} kcal a day are left.`,
    micros: 'Vitamins, minerals and fiber',
    nova: 'Processing level',
    novaSub: (ultra: number) => `Today ${ultra}% of your calories came from ultra-processed food.`,
    sinNova: 'No foods with a known processing level today yet.',
    referencias: 'Guide values for adults. Sodium is a maximum, not a goal.'
  },
  nutrientes: {
    proteina: 'Protein (g)',
    fibra: 'Fiber',
    sodio: 'Sodium',
    potasio: 'Potassium',
    magnesio: 'Magnesium',
    calcio: 'Calcium',
    hierro: 'Iron',
    zinc: 'Zinc',
    vitaminaC: 'Vitamin C',
    vitaminaD: 'Vitamin D',
    vitaminaB12: 'Vitamin B12'
  },
  composicion: {
    titulo: 'Body composition',
    anotar: 'Log scale reading',
    anotarSub:
      'Copy what your scale shows. Anything left empty is estimated from your height and age.',
    ultima: (dia: string) => `Last measurement: ${dia}.`,
    vacia: 'No composition measurements yet.',
    somatotipo: 'Body type',
    somatotipos: { ectomorph: 'Slim', mesomorph: 'Athletic', endomorph: 'Sturdy' },
    campos: {
      pesoKg: 'Weight',
      imc: 'BMI',
      grasaPct: 'Body fat',
      musculoKg: 'Muscle mass',
      aguaPct: 'Body water',
      grasaVisceral: 'Belly fat (index)',
      huesoKg: 'Bone mass',
      proteinaPct: 'Protein',
      metabolismoBasal: 'Energy at rest',
      edadMetabolica: 'Metabolic age',
      masaMagraKg: 'Fat-free mass',
      puntuacion: 'Score',
      impedancia: 'Impedance'
    }
  },
  digestion: {
    nota: 'Note (optional)',
    pestana: 'Digestion',
    titulo: 'How you go to the toilet',
    sub: 'Pick the shape that looks most alike. 3 and 4 are ideal; 1 and 2 point to constipation; 6 and 7, that it goes too fast.',
    escala: 'Visual scale from 1 to 7',
    tipos: [
      'Hard lumps',
      'Hard and lumpy',
      'With cracks',
      'Smooth and soft',
      'Soft pieces',
      'Mushy',
      'Liquid'
    ],
    molestia: 'Discomfort (1 none, 5 a lot)',
    molestiaN: (n: number) => `discomfort ${n}`
  },
  foto: {
    anadir: 'Add progress photo',
    elegir: 'Choose a progress photo',
    ver: 'Show photo',
    ocultar: 'Hide photo',
    quitar: 'Remove photo',
    alt: 'Progress photo'
  },
  ayuno: {
    fases: 'Fasting phases',
    nombresFase: [
      'Digesting',
      'Using reserves',
      'More fat for energy',
      'Fat as main energy',
      'Renewal'
    ],
    textosFase: [
      'Your body uses what you just ate.',
      'It starts drawing on its sugar reserves.',
      'Reserves drop and more fat is used.',
      'Fat becomes the main source.',
      'Long fasting phase: only do it if you discussed it with a professional.'
    ],
    romper: 'How to break your fast gently',
    pasosRomper: [
      'Start with water or a broth.',
      'Follow with something small and easy: yogurt, fruit, an egg or cooked vegetables.',
      'Wait about 30 minutes before a full meal.',
      'Avoid binging and very sugary sweets at first.'
    ],
    romperLargo:
      'After a fast of 18 hours or more, go even slower and favour protein and vegetables.',
    protocolo: 'Your weekly plan',
    protocoloSub: 'The same plan as on the phone: it saves as you tap and travels with sync.',
    diasAyuno: 'Fasting days',
    horas: 'Fasting hours',
    diasEntreno: 'Training days',
    franja: 'Training time',
    franjas: { morning: 'Morning', afternoon: 'Afternoon', evening: 'Evening' }
  },
  perfil: {
    identidad: 'Your profile',
    cambiarFoto: 'Change profile photo',
    fotoInvalida: 'That image cannot be used. Try a JPEG, PNG or WebP.',
    cambiarNombre: 'Change your name',
    resumen: '{edad} years · {altura} cm · goal {meta} kg',
    pasos: 'steps'
  },
  bienvenida: {
    pasoDe: (n: number, total: number) => `Step ${n} of ${total}`,
    sobreTi: 'About you',
    sobreTiSub: 'Only what is needed to work out your goals.',
    cuerpo: 'Your body',
    cuerpoSub: 'You can change it any time from Profile.',
    metas: 'Your daily goals',
    metasSub: 'A starting point; NB SelfCare adjusts them with you.',
    siguiente: 'Next',
    atras: 'Back',
    telefono: 'From the phone',
    copia: 'From a backup'
  },
  ajustes: {
    general: 'General',
    bandejaAyuda:
      'When you close the window, NB SelfCare can keep running in the tray so reminders keep arriving. Turn it off to make closing quit the app.',
    hub: 'NB Hub',
    permisos: 'Permissions',
    privacidad: 'Privacy and network',
    atajos: 'Shortcuts and controls',
    atajosSub: 'Keyboard shortcuts available throughout the app.',
    escala: 'Interface size',
    lenguaje: 'Interface style',
    lenguajeSub: 'Changes shapes, edges and the sidebar. Colours come from the theme.',
    muestraTexto: 'Aa Bb 123',
    apagado: 'Off',
    cadaMin: (m: number) => `Every ${m} min`,
    pausa: 'Active break',
    vista: 'Eye rest',
    agua: 'Water reminder',
    crearCopia: 'Create a backup now',
    restaurarCopia: 'Restore a backup',
    frecuencia: 'Automatic backup',
    frecuenciaSub: 'Saved in the app’s backup folder. NB Hub can also change it if you allow it.',
    frecuenciaConflicto: 'NB Hub changed the frequency just before: its value is shown.',
    nunca: 'Never',
    diaria: 'Daily',
    semanal: 'Weekly',
    mensual: 'Monthly',
    acercaLicencia: 'Apache-2.0 licence. Local software with no mandatory cloud.',
    acercaTerceros:
      'Includes open-source components whose licences and notices are distributed alongside the application.'
  },
  lenguajes: {
    // Los mismos nombres que NB Sound, NB Hub y NB Books.
    material: { nombre: 'Tonal', texto: 'Pills, floating canvas and tonal surfaces.' },
    cupertino: { nombre: 'Soft', texto: 'Floating sidebar and grouped cards.' },
    fluent: { nombre: 'Crisp', texto: 'Seamless background, crisp lines and accent bar.' }
  },
  gruposTemas: {
    nb_selfcare: 'NB SelfCare',
    nb_hub: 'NB Hub',
    nb_books: 'NB Books',
    nb_sound: 'NB Sound',
    nb_capital: 'NB Capital',
    nb_vault: 'NB Vault',
    nb_memory: 'NB Memory',
    personal: 'Personal styles'
  },
  atajos: [
    { accion: 'Quick food log', teclas: 'Ctrl + K' },
    { accion: 'Full screen', teclas: 'F11' },
    { accion: 'Leave full screen or close a panel', teclas: 'Esc' },
    { accion: 'Move between tabs and options', teclas: '← → ↑ ↓' },
    { accion: 'Go to content', teclas: 'Tab' }
  ],
  permisos: {
    titulo: 'Permissions',
    ayuda:
      'What NB SelfCare needs from the system. It is checked automatically, and if something is missing it is requested from here through your system’s own dialog.',
    telefono: 'Your phone',
    para: 'Lets your linked phone reach this computer over your local network.',
    estados: {
      abierto: 'Allowed',
      bloqueado: 'Blocked by the firewall',
      sinCortafuegos: 'Allowed',
      desconocido: 'Cannot be checked'
    },
    comprobando: 'Checking',
    permitir: 'Allow',
    pidiendo: 'Waiting for the system',
    cortafuegos: (nombre: string) =>
      `System firewall: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'firewall', macos: 'firewall' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'NB SelfCare does not use the microphone, the camera or your location. Photos and files are only read when you choose them.',
    bloqueadoTitulo: 'The firewall is blocking it',
    bloqueadoTelefono:
      'Your phone cannot reach this computer. Allow it and the system will ask you to confirm.'
  },
  hub: {
    gestionadoTitulo: 'Managed in NB Hub',
    gestionadoCopia:
      'NB Hub protects NB SelfCare backups. Your records still belong to NB SelfCare and do not change.',
    abrirHub: 'Open the NB Hub section',
    instalacion: 'This installation',
    administrada: 'NB Hub manages this copy.',
    administradaSub:
      'Updates are installed by NB Hub. Opening at sign-in is not available for this copy, because each update changes its location.',
    independiente: 'This copy is standalone.',
    independienteSub: 'NB SelfCare updates itself. It works the same with or without NB Hub.',
    enlace: 'Local connection',
    descripcion:
      'NB Hub can read and change how often your backups run, only if you allow it. It never accesses your health records.',
    disponible: 'NB Hub can ask for permission in this session.',
    noDisponible: 'NB Hub is not connected right now.',
    solicitud: 'Allow access from NB Hub',
    alcance: (cambiar: boolean, observar: boolean) =>
      `NB Hub asks to read your backup frequency${cambiar ? ', change it' : ''}${observar ? ' and receive its changes' : ''}. NB SelfCare will remember this permission on this computer. You can revoke it in Settings → NB Hub.`,
    permitir: 'Allow and remember',
    recordadas: (n: number) =>
      n === 1 ? '1 remembered permission' : `${n} remembered permissions`,
    ninguna: 'No remembered permissions.',
    revocadas: 'There are revoked permissions: those connections cannot come back.',
    revocar: 'Revoke permissions',
    efectoRevocar: 'Connections open with these permissions will be closed.',
    permitirSolicitudes: 'Accept requests again',
    sinHub: 'Without NB Hub, NB SelfCare works the same and offline.',
    fallo: 'The NB Hub permission could not be confirmed.'
  },
  suite: {
    puentes: 'Features with other apps',
    puentesAyuda:
      'All are optional and never share treatments, symptoms, journal entries or body measurements.',
    puente: {
      preciosCapital: 'Use NB Capital prices in the shopping list',
      metasCapital: 'Show NB Capital savings goals here (no amounts)',
      presupuestoCapital: 'Send the cost of this week’s shopping to the NB Capital food budget',
      sesionesSound:
        'Share your workouts, breathing and breaks with NB Sound so it can suggest music',
      escuchaSound: 'Count NB Sound music as a relaxation habit (10 min a day)',
      lecturaBooks: 'Count NB Books reading as the “Read” habit (its daily goal, or 10 min)',
      lecturasBooks: 'Share your health topics of interest with NB Books so it can suggest reading',
      agendaTomas: 'Add medication doses to the NB Hub agenda (without name or dose)'
    },
    escuchaHoy: 'Music today: {min} min · {dias}-day streak',
    lecturaHoy: 'Reading today: {min} min · {dias}-day streak',
    metasTitulo: 'NB Capital savings goals',
    metasHasta: 'by {fecha}',
    requiere: {
      hub: 'Requires NB Hub installed on this computer.',
      capital: 'Requires NB Capital installed on this computer.',
      sound: 'Requires NB Sound installed on this computer.',
      books: 'Requires NB Books installed on this computer.'
    },
    titulo: 'NB Hub dashboard, search and agenda',
    descripcion:
      'NB SelfCare publishes your daily goals, the day ring, your streak and backup status to the NB Hub dashboard; it answers suite-wide search and adds your check-ups and current fast to the agenda. It never publishes treatments, doses, symptoms, journal entries or body measurements.',
    contrato: (v: string) => `Suite integration contract ${v}`,
    modulos: 'Also includes',
    modulo: {
      mesh: 'NB Mesh',
      copias: 'Encrypted backups',
      modelos: 'AI models',
      continuidad: 'Continuity',
      entrada: 'Remote control'
    },
    incluido: 'Included',
    meshNota:
      'NB Hub manages the single link with your devices (NB Mesh). NB SelfCare Mobile keeps using its own encrypted link with this computer.',
    modelosNota: 'NB SelfCare uses no AI models: it takes no space in the shared models folder.',
    tablero: 'NB Hub dashboard',
    tableroActivo: (fecha: string) => `Last published: ${fecha}.`,
    tableroEsperando: 'It will be published as soon as there is data for today.',
    tableroSinCarpeta: 'This test copy does not publish to the dashboard.',
    precios: 'NB Capital prices',
    preciosActivos: (n: number, moneda: string) =>
      n === 1
        ? `1 price per kilo in ${moneda} available for the shopping list.`
        : `${n} prices per kilo in ${moneda} available for the shopping list.`,
    preciosSinKilo:
      'NB Capital publishes prices, but none per kilo: the shopping list can only use prices per kilo.',
    preciosAusentes:
      'NB Capital does not publish prices on this computer. You can turn it on in NB Capital → Settings → NB Hub; meanwhile the list uses the prices you enter.',
    cifrada: 'Encrypted .nbbackup copies',
    cifradaDescripcion:
      'Besides the automatic backup, NB SelfCare can save a copy encrypted with your Sovereign Key, the same one NB Hub uses, in a folder of your choice. It runs on the same schedule and keeps the 5 most recent.',
    llaveLista:
      'The NB SelfCare backup key, derived from your Sovereign Key, is in the system keyring.',
    llaveAusente:
      'Paste the backup key NB Hub gives you or, if it is not at hand, type the 12 or 24 words of your Sovereign Key. The phrase is not stored: only the key derived for NB SelfCare, in the system keyring.',
    frase: 'Sovereign Key',
    desdeHub: 'Get the key from NB Hub',
    desdeHubFallo:
      'NB Hub did not provide the key. Link NB SelfCare in NB Hub and unlock your Sovereign Key, or type it below as a fallback.',
    desdeHubAyuda: 'With NB SelfCare linked, NB Hub provides the backup key on its own.',
    guardarLlave: 'Save the key',
    olvidarLlave: 'Forget the key',
    olvidarAviso: 'NB Hub keeps opening existing encrypted copies with your Sovereign Key.',
    llaveInvalida: 'This is neither a valid Sovereign Key nor an NB Hub backup key.',
    sinLlavero: 'This computer has no system keyring: the key cannot be saved.',
    carpeta: (nombre: string) => `Folder: ${nombre}`,
    sinCarpeta: 'You have not chosen a folder yet.',
    elegirCarpeta: 'Choose folder',
    tituloCarpeta: 'Folder for encrypted copies',
    quitarCarpeta: 'Stop using this folder',
    ultima: (fecha: string) => `Last encrypted copy: ${fecha}.`,
    hacerAhora: 'Make an encrypted copy now',
    hecha: 'Encrypted copy saved.',
    faltaAlgo: 'Choose a folder and save your key to make encrypted copies.',
    fallo: 'The action could not be completed.'
  },
  espacios: {
    diario: 'Log',
    diaAnterior: 'Previous day',
    diaSiguiente: 'Next day',
    anadirA: (momento: string) => `Add to ${momento}`,
    anadiendoA: (momento: string) => `Whatever you pick is logged to ${momento}.`,
    volverAlDiario: 'Back to the log',
    hidratacion: 'Hydration',
    micronutrientes: 'Micronutrients',
    masMl: (ml: number) => `+${ml} ml`,
    verNutricion: 'See full nutrition',
    resultadosDe: (consulta: string) => `Results for “${consulta}”`,
    buscarEnLinea: 'Also search the open food catalogue',
    buscarEnLineaAyuda: 'Only what you typed is sent; products are saved on this computer.',
    enLinea: 'Online',
    escribeArriba:
      'Type in the top bar to search the catalogue. Below, your favourites and recent foods.',
    otrasFormas: 'Other ways to log',
    filtros: 'Filters',
    limpiarFiltros: 'Clear filters',
    ordenarPorCasa: 'Show first what I can make with what I have',
    categoria: 'Category',
    pasos: 'Steps',
    producto: 'Item',
    cantidad: 'Amount',
    coste: 'Cost',
    bloquesComposicion: { masa: 'Mass', grasa: 'Fat', metabolismo: 'Metabolism' },
    cambio30: (kg: string) => `${kg} kg in 30 days`,
    empezoHace: (minutos: number) =>
      `Started ${Math.floor(minutos / 60)} h ${minutos % 60} min ago.`,
    rutinaVaciaSub: 'Add exercises from the catalogue in the middle with a single click.',
    buscaArriba: 'Search in the top bar or tap a muscle on the map to filter.',
    anadirEjercicio: (nombre: string) => `Add ${nombre} to the selected day`,
    tocaMusculo: 'Tap a muscle to filter the catalogue; tap it again to clear the filter.',
    empuje: 'Push',
    tiron: 'Pull',
    diasConDatos: 'Days with data',
    diarioPersonal: 'Journal',
    planYCompra: 'Plan & groceries',
    pesoYMedidas: 'Weight & body',
    cuidadosDiarios: 'Daily care',
    carpetaYBienestar: 'Health folder & wellbeing',
    patrones: 'Patterns & simulators',
    tendencias: 'Trends & history',
    guia: 'Body & food guide',
    fasesDelAyuno: 'Metabolic phases',
    faseActual: 'Current phase',
    sinCambiosReceta: 'Pick a recipe from the grid to view its ingredients and steps.',
    tocaParaRegistrar: 'Tap any visual shape below to log right away.',
    verMasDias: 'Range',
    diasCount: (n: number) => `${n} d`,
    sinResultadosMomento: 'Nothing logged for this meal yet.',
    panelCocina: 'Recipe detail',
    cerrarPanel: 'Close panel'
  }
};
