import type { Forma } from '../forma';
import type { TextosExperiencias } from './es';

export const enExperiencias: Forma<TextosExperiencias> = {
  perfil: {
    tu: 'You',
    peso: 'Weight',
    objetivo: (n: string) => `Goal: ${n} kg`,
    movimiento: 'Movement this year',
    sueno: 'Sleep goal',
    metas: 'Your goals today',
    usas: 'What you use',
    usasSub: 'Turn on only what helps you. Turning it off hides it; nothing is deleted.',
    ver: 'See your year',
    edades: (n: number) => `${n} years old`,
    desc: {
      cicloActivo: 'Phases, next date and goals that adapt.',
      ayunoActivo: 'Fasting window and its stages.',
      treatments: 'Doses, reminders and stock.',
      pelvic_floor: 'Guided exercises by level.',
      active_breaks: 'Reminders to stand up and stretch.',
      symptoms: 'How you feel and when it happens.',
      checkups: 'Your check-ups, so you remember them.',
      habits: 'Small things you want to repeat.',
      substances: 'Caffeine, alcohol and other intake.',
      quit: 'Counters for what you are quitting.'
    }
  },
  plantillas: {
    listas: 'Ready to start',
    listasSub: 'Add one and make it yours.',
    anadir: 'Add to yours',
    anadida: (n: string) => `“${n}” is now in your workouts.`,
    empezar: 'Start',
    n: {
      primeros: { titulo: 'First steps', texto: 'Full body, no equipment.' },
      mancuernas: { titulo: 'Dumbbell strength', texto: 'Three days with a pair of dumbbells.' },
      movilidad: { titulo: 'Gentle mobility', texto: 'Stretches to loosen your back.' },
      activar: { titulo: 'Ten minutes and done', texto: 'Short and lively, Monday to Friday.' }
    }
  },
  bienvenida: {
    titulo: 'A space to take care of yourself',
    sub: 'Eat, move, rest and breathe at your own pace. No accounts, no guilt.',
    a: { titulo: 'Log it in seconds', texto: 'Type “two eggs and a coffee” and it is saved.' },
    b: {
      titulo: 'Move and breathe',
      texto: 'Workouts with a figure that guides you, and a calm room.'
    },
    c: { titulo: 'Only yours', texto: 'Your data lives on this computer.' },
    empezar: 'Get started',
    traer: 'I already use NB SelfCare'
  },
  guia: {
    ver: (n: string) => `See how to do ${n}`
  },
  sesion: {
    hoy: (n: number) => `${n} min so far today.`,
    pausar: 'Pause',
    seguir: 'Continue',
    terminar: 'Finish',
    hecho: 'Done!',
    restantes: (time: string) => `${time} left`,
    pasoDe: (current: number, total: number) => `${current} of ${total}`,
    luego: (move: string) => `Next: ${move}`,
    empezar: 'Start',
    otraVez: 'Again',
    volver: 'Back',
    guardada: 'Saved to your day.',
    corta: 'It was too short to log, but it still counts for you.',
    minutos: (n: string) => `${n} min`,
    segundos: (n: string) => `${n} s`,
    prepararse: 'Get ready'
  },
  respiracion: {
    inhale: 'Breathe in',
    holdIn: 'Hold',
    exhale: 'Breathe out',
    holdOut: 'Pause',
    de: (cycle: number, total: number) => `Breath ${cycle} of ${total}`,
    resumen: (cycles: number, time: string) => `${cycles} breaths · ${time}`,
    patrones: {
      box: {
        nombre: 'Box',
        pista: 'Calm and focus: four equal counts.'
      },
      triangle: {
        nombre: 'Triangle',
        pista: 'The simplest one, to get started.'
      },
      relax: {
        nombre: 'Relaxing',
        pista: 'A long breath out, ideal before sleep.'
      },
      coherence: {
        nombre: 'Coherence',
        pista: 'Six breaths a minute, no pauses.'
      }
    }
  },
  calma: {
    empezar: 'Start breathing',
    sinSonido: 'This computer could not play the sound. The session continues in silence.',
    titulo: 'Calm room',
    sub: 'A landscape that opens and closes with your breath.',
    ritmo: 'Rhythm',
    duracion: 'Length',
    paisaje: 'Landscape',
    sonido: 'Sound',
    volumen: 'Volume',
    paisajes: {
      mar: 'Sea',
      bosque: 'Forest',
      noche: 'Night',
      montana: 'Mountain'
    },
    sonidos: {
      ninguno: 'Silence',
      olas: 'Waves',
      lluvia: 'Rain',
      viento: 'Wind'
    },
    nota: 'Breathe comfortably. If you feel dizzy, go back to your normal breathing.',
    local: 'The sound is generated on your computer.'
  },
  movimiento: {
    comoFue: 'How did it feel? It is saved as a workout.',
    anotar: 'Save workout',
    sinAnotar: 'Leave without saving',
    dia: 'Day',
    ejercicios: (n: number) => (n === 1 ? '1 exercise' : `${n} exercises`),
    aprox: (min: number) => `about ${min} min`,
    editar: 'Edit in Body',
    titulo: 'Movement',
    sub: 'Follow the figure, at your own pace and without pain.',
    pausas: 'Short breaks',
    tusRutinas: 'Your workouts',
    sinRutinas: 'You have no workouts yet. Create one in Body and follow it here step by step.',
    crear: 'Create a workout',
    empezarRutina: 'Start workout',
    movimientos: (n: number) => (n === 1 ? '1 move' : `${n} moves`),
    descanso: 'Rest',
    serie: (a: number, b: number) => `Set ${a} of ${b}`,
    repeticiones: (n: number) => (n === 1 ? '1 rep' : `${n} reps`),
    siguiente: 'Next',
    anterior: 'Previous',
    listo: 'Done',
    seguridad: 'If a move hurts, skip it.'
  },
  rutinas: {
    neck_shoulders: 'Neck and shoulders',
    back: 'Back',
    wrists: 'Wrists and hands',
    hips_legs: 'Hips and legs',
    eyes: 'Eye rest'
  },
  movimientos: {
    neckTiltRight: 'Tilt your head to the right, ear towards your shoulder',
    neckTiltLeft: 'Now to the left, without lifting your shoulder',
    lookRight: 'Turn your head to the right, slowly',
    lookLeft: 'Turn your head to the left',
    shoulderShrug: 'Lift your shoulders towards your ears and drop them',
    shoulderRolls: 'Roll your shoulders back in circles',
    armsOverhead: 'Stretch your arms above your head',
    sideBendRight: 'Lean to the right with your left arm up',
    sideBendLeft: 'Lean to the left with your right arm up',
    chestOpener: 'Open your chest by bringing your arms back',
    twistRight: 'Seated, twist your upper body to the right',
    twistLeft: 'Now twist your upper body to the left',
    wristExtensionRight: 'Right arm forward: with the other hand pull your fingers back',
    wristExtensionLeft: 'Now with your left arm',
    wristFlexionRight: 'Right arm forward: bend your wrist down',
    wristFlexionLeft: 'Now your left wrist',
    fistOpen: 'Make fists and spread your fingers wide, several times',
    shakeHands: 'Shake your hands out, loose',
    marchInPlace: 'March on the spot, lifting your knees',
    quadStretchRight: 'Hold your right foot behind you and bring it towards your buttock',
    quadStretchLeft: 'Now your left foot; lean on something if you need to',
    calfRaises: 'Rise onto your toes and lower slowly',
    hipCircles: 'Hands on your waist: circle your hips',
    lookFar: 'Look at something six metres away or more (a window is ideal)',
    slowBlinks: 'Blink slowly and fully',
    palming: 'Rub your hands and cover your eyes without pressing',
    eyeFigureEight: 'Trace a big figure of eight with your eyes'
  },
  pelvico: {
    titulo: 'Pelvic floor',
    nivel: (level: number) => `Level ${level}`,
    soloRelajar: 'Just relax',
    pista:
      'As if holding in both pee and wind at once, without squeezing your buttocks or tummy. Breathe normally.',
    subir: (count: number, level: number, next: number) =>
      `You've done ${count} sessions at level ${level}. Shall we try ${next}?`,
    indicaciones: {
      squeeze: 'Squeeze and lift',
      release: 'Let go completely',
      quickSqueeze: 'Squeeze!',
      quickRelease: 'Release',
      lengthenInhale: 'Breathe in and let it drop',
      lengthenExhale: 'Breathe out without squeezing',
      rest: 'Rest'
    }
  },
  anio: {
    titulo: 'Your year of care',
    sub: 'Every day you did something for yourself. The others are simply not here.',
    anterior: 'Previous year',
    siguiente: 'Next year',
    todo: 'Everything',
    clases: {
      comida: 'Food',
      agua: 'Water',
      movimiento: 'Movement',
      calma: 'Calm',
      habitos: 'Habits',
      diario: 'Journal',
      sueno: 'Sleep',
      peso: 'Weight'
    },
    dias: (n: number) => (n === 1 ? '1 day' : `${n} days`),
    diasConAlgo: (n: number) =>
      n === 1 ? '1 day with something for you' : `${n} days with something for you`,
    sinNada: 'No entries',
    vacioTitulo: 'Your year starts whenever you like',
    vacio: 'What you log will show up here, day by day.',
    guardarImagen: 'Save image',
    guardada: 'Image saved.',
    privada:
      'The image only has the days and the totals: not your name, your weight or your treatments.',
    menos: 'One thing',
    mas: 'Several',
    totales: {
      veces: (n: number, texto: string) => (n === 1 ? '1 entry' : `${texto} entries`),
      litros: (n: string) => `${n} L`,
      horas: (n: string) => `${n} h`,
      minutos: (n: string) => `${n} min`
    }
  },
  libre: {
    cita: (s: string) => `“${s}”`,
    recuerda: 'Remember why you started',
    empiezaDeNuevo: 'Start again',
    archivado: 'Archived: what you achieved is kept.',
    alcanzado: 'Reached',
    faltan: (span: string) => `in ${span}`,
    contadores: 'Your counters',
    fecha: 'Start date',
    titulo: 'Free',
    sub: "Habits you're leaving behind",
    vacioTitulo: 'Start today, at your own pace',
    vacio:
      "Choose a habit from the list or write your own. You'll see how long you've gone, what your body gets back, the money you save and every milestone you pass.",
    nuevo: 'New counter',
    editar: 'Edit counter',
    que: 'What do you want to quit?',
    nombrePropio: 'Habit name',
    nombreEjemplo: 'E.g. late-night eating, impulse buying…',
    desde: 'Since when?',
    unidades: {
      tobacco: 'Cigarettes a day',
      vape: 'Times a day you vaped',
      alcohol: 'Drinks a day (average)',
      porciones: 'Portions a day',
      soda: 'Glasses or cans a day',
      caffeine: 'Cups or drinks a day',
      veces: 'Times a day'
    },
    minutosAlDia: 'Minutes a day you spent on it',
    costeAlDia: 'What you spent each day',
    opcional: 'Optional: to see how much you save',
    porque: 'Your why',
    porqueEjemplo: 'E.g. I want to breathe better and play with my kids',
    alcohol:
      "If you drink heavily every day, stopping suddenly can be dangerous (tremors, seizures). Talk to a health professional first: there's support that makes it safe.",
    dias: (days: number) => (days === 1 ? 'day' : 'days'),
    proximo: (span: string, left: string) => `Next milestone: ${span} · ${left} to go`,
    todos: 'You passed every milestone! Each day keeps adding up.',
    rachaDesde: (date: string) => `Streak since ${date}`,
    tengoGanas: 'I have a craving',
    ganado: "What you've already gained",
    dinero: 'Money saved',
    evitado: 'Ones you skipped',
    tiempo: 'Time back',
    mejor: 'Best streak',
    total: 'Total time free',
    ganas: 'Cravings beaten',
    evitados: {
      tobacco: (count: string) => `${count} cigarettes`,
      alcohol: (count: string) => `${count} drinks`,
      soda: (count: string) => `${count} glasses`,
      caffeine: (count: string) => `${count} cups`,
      porciones: (count: string) => `${count} portions`,
      veces: (count: string) => `${count} times`
    },
    cuerpo: 'What your body gets back',
    cuerpoSub: 'Based on public health sources. Every body has its own pace.',
    hitos: 'Milestones',
    hitosSub: (reached: number, total: number) => `${reached} of ${total} reached in this streak`,
    hito: (span: string) => `${span} free!`,
    fuentes:
      'Sources: WHO, CDC, NHS, American Cancer Society and clinical studies. This is general information, not medical advice.',
    reiniciarCuerpo:
      "A slip doesn't erase what you achieved: the time you've gone is added to your total and your best streak is still yours. Tomorrow is a good day to keep going.",
    lapso: {
      minutos: (n: number) => `${n} min`,
      horas: (n: number) => `${n} h`,
      dias: (n: number) => (n === 1 ? '1 day' : `${n} days`),
      semanas: (n: number) => (n === 1 ? '1 week' : `${n} weeks`),
      meses: (n: number) => (n === 1 ? '1 month' : `${n} months`),
      anios: (n: number) => (n === 1 ? '1 year' : `${n} years`)
    },
    corto: {
      diasHoras: (days: number, hours: number) => `${days} d ${hours} h`,
      horasMinutos: (hours: number, minutes: number) => `${hours} h ${minutes} min`,
      minutos: (minutes: number) => `${minutes} min`
    },
    ola: {
      titulo: 'Ride the wave',
      cuerpo:
        "Cravings are like a wave: they rise, peak and fall within a few minutes. You don't have to fight them, just let them pass.",
      paso: 'The wave has passed',
      consejo: (name: string) =>
        `Drink a glass of water, move or change places: a few minutes without ${name} and the craving fades on its own.`,
      superado: 'The wave passed: I beat it',
      gracias: 'You did it! Each wave that passes makes the next one weaker.'
    },
    beneficios: {
      tobacco_20m: 'Your heart rate and blood pressure start to drop.',
      tobacco_12h: 'The carbon monoxide in your blood returns to normal levels.',
      tobacco_2d: 'Nerve endings recover: smell and taste improve.',
      tobacco_3d:
        'The nicotine has left your body. Cravings are usually strongest these days and start to ease from here.',
      tobacco_2w: 'Circulation and lung function improve: walking and climbing stairs get easier.',
      tobacco_1m:
        'Coughing and shortness of breath decrease (between 1 and 9 months); the cilia in your lungs repair.',
      tobacco_1y: 'Your extra risk of coronary heart disease is half that of someone who smokes.',
      tobacco_5y:
        'Your stroke risk can match that of someone who never smoked (between 5 and 15 years).',
      tobacco_10y:
        'Your risk of dying from lung cancer is about half what it would be if you kept smoking.',
      vape_20m: 'Your heart rate and blood pressure start to drop.',
      vape_3d: 'The nicotine has left your body. Withdrawal peaks and eases from here.',
      vape_2w: 'You breathe better and circulation improves.',
      vape_4w: 'Most nicotine withdrawal symptoms have passed (2 to 4 weeks).',
      vape_3m: 'Cravings are much less frequent and your lungs keep recovering.',
      alcohol_1d: 'Your body has finished clearing the alcohol and your hydration improves.',
      alcohol_3d:
        'The hardest part is usually between days 1 and 3; from here, less anxiety and irritability.',
      alcohol_1w: 'You sleep more deeply: REM sleep recovers and you wake up more rested.',
      alcohol_2w:
        "Less heartburn and better digestion, and you've left many empty calories behind.",
      alcohol_1m: 'Liver fat may go down, and blood pressure and insulin sensitivity improve.',
      alcohol_3m:
        'If the damage was mild, liver enzymes usually return to normal. More energy and better mood.',
      alcohol_1y:
        'Your risks of high blood pressure, liver disease and several types of cancer go down.',
      sugar_3d: 'Sweet cravings usually peak and then start to ease.',
      sugar_2w: 'Your energy is steadier: fewer slumps after eating.',
      sugar_1m: 'Your palate adapts: fruit and natural foods start to taste sweeter.',
      sugar_3m: 'Very sweet things taste more intense and cravings show up much less.',
      caffeine_1d:
        'Withdrawal starts within 12 to 24 h: a mild headache is normal and passes. Drink water.',
      caffeine_2d: 'Symptoms usually peak between 20 and 51 h; from here, they improve.',
      caffeine_9d: 'Withdrawal ends within 2 to 9 days: your energy no longer depends on a cup.',
      caffeine_2w: 'You fall asleep more easily and sleep more deeply.',
      screen_1d: 'You got back the time that used to slip away scrolling.',
      screen_1w: "Many people notice they sleep better and compare their life less with others'.",
      screen_3w:
        'Limiting social media for 3 weeks reduced loneliness and low mood in a controlled study.',
      gambling_1d: 'A whole day in which your money stayed with you.',
      gambling_1w: 'The urge to “win it back” starts to lose its pull.',
      gambling_1m: 'You sleep better and anxiety about results goes down.',
      gambling_3m: 'Cravings come less and less and your finances can breathe.',
      cannabis_2d:
        "Irritability, low appetite and poor sleep may appear: it's withdrawal and it's temporary.",
      cannabis_1w: 'The most intense part usually passes between days 2 and 6.',
      cannabis_2w: 'Most symptoms have eased and your mind is clearer.',
      cannabis_4w:
        'Your cannabinoid receptors return to their normal level (≈ 4 weeks). Vivid dreams settle down.',
      nails_1w: 'The skin around your nails starts to heal.',
      nails_1m: 'Nails grow about 3 mm a month: you can already see the difference.',
      nails_4m: 'Your nails have almost completely renewed.'
    }
  }
};
