/** Los textos de Movimiento, Sala de calma y Libre: los mismos que dice NB SelfCare Mobile. */
export const esExperiencias = {
  perfil: {
    tu: 'Tú',
    peso: 'Peso',
    objetivo: (n: string) => `Objetivo: ${n} kg`,
    movimiento: 'Movimiento este año',
    sueno: 'Sueño medio objetivo',
    metas: 'Tus metas de hoy',
    usas: 'Lo que usas',
    usasSub: 'Enciende solo lo que te sirva. Apagarlo lo esconde; no borra nada.',
    ver: 'Ver tu año',
    edades: (n: number) => `${n} años`,
    desc: {
      cicloActivo: 'Fases y próxima fecha, y metas que se adaptan.',
      ayunoActivo: 'Ventana de ayuno con sus etapas.',
      treatments: 'Tomas, recordatorios y existencias.',
      pelvic_floor: 'Ejercicios guiados por niveles.',
      active_breaks: 'Avisos para levantarte y estirar.',
      symptoms: 'Cómo te sientes y cuándo pasa.',
      checkups: 'Tus revisiones, para no olvidarlas.',
      habits: 'Pequeñas cosas que quieres repetir.',
      substances: 'Cafeína, alcohol y otros consumos.',
      quit: 'Contadores de lo que estás dejando.'
    }
  },
  plantillas: {
    listas: 'Listas para empezar',
    listasSub: 'Añade una y cámbiala a tu gusto.',
    anadir: 'Añadir a las tuyas',
    anadida: (n: string) => `«${n}» ya está en tus rutinas.`,
    empezar: 'Empezar',
    n: {
      primeros: { titulo: 'Primeros pasos', texto: 'Todo el cuerpo, sin material.' },
      mancuernas: { titulo: 'Fuerza con mancuernas', texto: 'Tres días con un par de mancuernas.' },
      movilidad: { titulo: 'Movilidad suave', texto: 'Estiramientos para soltar la espalda.' },
      activar: { titulo: 'Diez minutos y listo', texto: 'Corta y enérgica, de lunes a viernes.' }
    }
  },
  bienvenida: {
    titulo: 'Un espacio para cuidarte',
    sub: 'Come, muévete, descansa y respira a tu ritmo. Sin cuentas y sin culpas.',
    a: {
      titulo: 'Regístralo en segundos',
      texto: 'Escribe «dos huevos y un café» y queda anotado.'
    },
    b: {
      titulo: 'Muévete y respira',
      texto: 'Rutinas con una figura que te guía y una sala de calma.'
    },
    c: { titulo: 'Solo tuyo', texto: 'Tus datos viven en este equipo.' },
    empezar: 'Empezar',
    traer: 'Ya uso NB SelfCare'
  },
  guia: {
    ver: (n: string) => `Ver cómo se hace ${n}`
  },
  sesion: {
    hoy: (n: number) => `Hoy llevas ${n} min.`,
    pausar: 'Pausar',
    seguir: 'Seguir',
    terminar: 'Terminar',
    hecho: '¡Hecho!',
    restantes: (time: string) => `${time} restantes`,
    pasoDe: (current: number, total: number) => `${current} de ${total}`,
    luego: (move: string) => `Luego: ${move}`,
    empezar: 'Empezar',
    otraVez: 'Otra vez',
    volver: 'Volver',
    guardada: 'Queda anotado en tu día.',
    corta: 'Fue muy corta para anotarla, pero cuenta para ti.',
    minutos: (n: string) => `${n} min`,
    segundos: (n: string) => `${n} s`,
    prepararse: 'Prepárate'
  },
  respiracion: {
    inhale: 'Inhala',
    holdIn: 'Mantén',
    exhale: 'Exhala',
    holdOut: 'Pausa',
    de: (cycle: number, total: number) => `Respiración ${cycle} de ${total}`,
    resumen: (cycles: number, time: string) => `${cycles} respiraciones · ${time}`,
    patrones: {
      box: {
        nombre: 'Caja',
        pista: 'Calma y foco: cuatro tiempos iguales.'
      },
      triangle: {
        nombre: 'Triángulo',
        pista: 'La más sencilla, para empezar.'
      },
      relax: {
        nombre: 'Relajante',
        pista: 'Exhalación larga, ideal antes de dormir.'
      },
      coherence: {
        nombre: 'Coherencia',
        pista: 'Seis respiraciones por minuto, sin pausas.'
      }
    }
  },
  calma: {
    empezar: 'Empezar a respirar',
    sinSonido: 'Este equipo no pudo reproducir el sonido. La sesión sigue en silencio.',
    titulo: 'Sala de calma',
    sub: 'Un paisaje que se abre y se cierra con tu respiración.',
    ritmo: 'Ritmo',
    duracion: 'Duración',
    paisaje: 'Paisaje',
    sonido: 'Sonido',
    volumen: 'Volumen',
    paisajes: {
      mar: 'Mar',
      bosque: 'Bosque',
      noche: 'Noche',
      montana: 'Montaña'
    },
    sonidos: {
      ninguno: 'Silencio',
      olas: 'Olas',
      lluvia: 'Lluvia',
      viento: 'Viento'
    },
    nota: 'Respira a tu gusto. Si te mareas, vuelve a tu respiración normal.',
    local: 'El sonido se genera en tu equipo.'
  },
  movimiento: {
    comoFue: '¿Cómo la sentiste? Se guarda como entrenamiento.',
    anotar: 'Guardar entrenamiento',
    sinAnotar: 'Salir sin guardar',
    dia: 'Día',
    ejercicios: (n: number) => (n === 1 ? '1 ejercicio' : `${n} ejercicios`),
    aprox: (min: number) => `unos ${min} min`,
    editar: 'Editar en Cuerpo',
    titulo: 'Movimiento',
    sub: 'Sigue a la figura, a tu ritmo y sin dolor.',
    pausas: 'Pausas cortas',
    tusRutinas: 'Tus rutinas',
    sinRutinas: 'Aún no tienes rutinas. Crea una en Cuerpo y podrás seguirla aquí paso a paso.',
    crear: 'Crear una rutina',
    empezarRutina: 'Empezar rutina',
    movimientos: (n: number) => (n === 1 ? '1 movimiento' : `${n} movimientos`),
    descanso: 'Descansa',
    serie: (a: number, b: number) => `Serie ${a} de ${b}`,
    repeticiones: (n: number) => (n === 1 ? '1 repetición' : `${n} repeticiones`),
    siguiente: 'Siguiente',
    anterior: 'Anterior',
    listo: 'Hecha',
    seguridad: 'Si un movimiento duele, sáltalo.'
  },
  rutinas: {
    neck_shoulders: 'Cuello y hombros',
    back: 'Espalda',
    wrists: 'Muñecas y manos',
    hips_legs: 'Caderas y piernas',
    eyes: 'Descanso visual'
  },
  movimientos: {
    neckTiltRight: 'Inclina la cabeza a la derecha, oreja hacia el hombro',
    neckTiltLeft: 'Ahora a la izquierda, sin subir el hombro',
    lookRight: 'Gira la cabeza a la derecha, despacio',
    lookLeft: 'Gira la cabeza a la izquierda',
    shoulderShrug: 'Sube los hombros hacia las orejas y suéltalos',
    shoulderRolls: 'Rueda los hombros hacia atrás en círculos',
    armsOverhead: 'Estira los brazos por encima de la cabeza',
    sideBendRight: 'Inclínate a la derecha con el brazo izquierdo arriba',
    sideBendLeft: 'Inclínate a la izquierda con el brazo derecho arriba',
    chestOpener: 'Abre el pecho llevando los brazos hacia atrás',
    twistRight: 'Sentado, gira el tronco a la derecha',
    twistLeft: 'Ahora gira el tronco a la izquierda',
    wristExtensionRight: 'Brazo derecho al frente: con la otra mano lleva los dedos hacia atrás',
    wristExtensionLeft: 'Ahora con el brazo izquierdo',
    wristFlexionRight: 'Brazo derecho al frente: dobla la muñeca hacia abajo',
    wristFlexionLeft: 'Ahora la muñeca izquierda',
    fistOpen: 'Cierra los puños y abre bien los dedos, varias veces',
    shakeHands: 'Sacude las manos, sueltas',
    marchInPlace: 'Marcha en el sitio subiendo las rodillas',
    quadStretchRight: 'Toma el pie derecho por detrás y acércalo al glúteo',
    quadStretchLeft: 'Ahora el pie izquierdo; apóyate si lo necesitas',
    calfRaises: 'Ponte de puntillas y baja despacio',
    hipCircles: 'Manos en la cintura: círculos con la cadera',
    lookFar: 'Mira algo a seis metros o más (una ventana es ideal)',
    slowBlinks: 'Parpadea despacio y por completo',
    palming: 'Frota las manos y cúbrete los ojos sin presionar',
    eyeFigureEight: 'Dibuja un ocho grande con la mirada'
  },
  pelvico: {
    titulo: 'Suelo pélvico',
    nivel: (level: number) => `Nivel ${level}`,
    soloRelajar: 'Solo relajar',
    pista:
      'Como si aguantaras el pis y un gas a la vez, sin apretar glúteos ni abdomen. Respira con normalidad.',
    subir: (count: number, level: number, next: number) =>
      `Llevas ${count} sesiones en el nivel ${level}. ¿Probamos el ${next}?`,
    indicaciones: {
      squeeze: 'Aprieta y sube',
      release: 'Suelta del todo',
      quickSqueeze: '¡Aprieta!',
      quickRelease: 'Suelta',
      lengthenInhale: 'Inhala y deja que baje',
      lengthenExhale: 'Exhala sin apretar',
      rest: 'Descansa'
    }
  },
  anio: {
    titulo: 'Tu año de cuidado',
    sub: 'Cada día en el que te dedicaste algo. Los demás, simplemente, no están.',
    anterior: 'Año anterior',
    siguiente: 'Año siguiente',
    todo: 'Todo',
    clases: {
      comida: 'Comida',
      agua: 'Agua',
      movimiento: 'Movimiento',
      calma: 'Calma',
      habitos: 'Hábitos',
      diario: 'Diario',
      sueno: 'Sueño',
      peso: 'Peso'
    },
    dias: (n: number) => (n === 1 ? '1 día' : `${n} días`),
    diasConAlgo: (n: number) => (n === 1 ? '1 día con algo para ti' : `${n} días con algo para ti`),
    sinNada: 'Sin registros',
    vacioTitulo: 'Tu año empieza cuando quieras',
    vacio: 'Lo que registres irá apareciendo aquí, día a día.',
    guardarImagen: 'Guardar imagen',
    guardada: 'Imagen guardada.',
    privada:
      'La imagen lleva solo los días y los totales: ni tu nombre, ni tu peso, ni tus tratamientos.',
    menos: 'Una cosa',
    mas: 'Varias',
    totales: {
      veces: (n: number, texto: string) => (n === 1 ? '1 registro' : `${texto} registros`),
      litros: (n: string) => `${n} L`,
      horas: (n: string) => `${n} h`,
      minutos: (n: string) => `${n} min`
    }
  },
  libre: {
    cita: (s: string) => `«${s}»`,
    recuerda: 'Recuerda por qué empezaste',
    empiezaDeNuevo: 'Empezar de nuevo',
    archivado: 'Archivado: lo que lograste se conserva.',
    alcanzado: 'Alcanzado',
    faltan: (span: string) => `en ${span}`,
    contadores: 'Tus contadores',
    fecha: 'Fecha de inicio',
    titulo: 'Libre',
    sub: 'Hábitos que estás dejando',
    vacioTitulo: 'Empieza hoy, a tu ritmo',
    vacio:
      'Elige un hábito de la lista o escribe el tuyo. Verás cuánto llevas, lo que recupera tu cuerpo, el dinero que ahorras y cada hito que superas.',
    nuevo: 'Nuevo contador',
    editar: 'Editar contador',
    que: '¿Qué quieres dejar?',
    nombrePropio: 'Nombre del hábito',
    nombreEjemplo: 'Ej.: comer de noche, comprar por impulso…',
    desde: '¿Desde cuándo?',
    unidades: {
      tobacco: 'Cigarrillos al día',
      vape: 'Veces al día que vapeabas',
      alcohol: 'Bebidas al día (promedio)',
      porciones: 'Porciones al día',
      soda: 'Vasos o latas al día',
      caffeine: 'Tazas o bebidas al día',
      veces: 'Veces al día'
    },
    minutosAlDia: 'Minutos que le dedicabas al día',
    costeAlDia: 'Lo que gastabas al día',
    opcional: 'Opcional: para ver cuánto ahorras',
    porque: 'Tu porqué',
    porqueEjemplo: 'Ej.: quiero respirar mejor y jugar con mis hijos',
    alcohol:
      'Si bebes mucho a diario, dejarlo de golpe puede ser peligroso (temblores, convulsiones). Habla antes con un profesional de salud: hay acompañamiento que lo hace seguro.',
    dias: (days: number) => (days === 1 ? 'día' : 'días'),
    proximo: (span: string, left: string) => `Próximo hito: ${span} · faltan ${left}`,
    todos: '¡Superaste todos los hitos! Cada día sigue sumando.',
    rachaDesde: (date: string) => `Racha desde el ${date}`,
    tengoGanas: 'Tengo ganas',
    ganado: 'Lo que ya ganaste',
    dinero: 'Dinero ahorrado',
    evitado: 'Que no fueron',
    tiempo: 'Tiempo recuperado',
    mejor: 'Mejor racha',
    total: 'Tiempo libre en total',
    ganas: 'Ganas superadas',
    evitados: {
      tobacco: (count: string) => `${count} cigarrillos`,
      alcohol: (count: string) => `${count} bebidas`,
      soda: (count: string) => `${count} vasos`,
      caffeine: (count: string) => `${count} tazas`,
      porciones: (count: string) => `${count} porciones`,
      veces: (count: string) => `${count} veces`
    },
    cuerpo: 'Lo que recupera tu cuerpo',
    cuerpoSub: 'Según fuentes de salud pública. Cada cuerpo va a su ritmo.',
    hitos: 'Hitos',
    hitosSub: (reached: number, total: number) => `${reached} de ${total} alcanzados en esta racha`,
    hito: (span: string) => `¡${span} libre!`,
    fuentes:
      'Fuentes: OMS, CDC, NHS, Sociedad Americana del Cáncer y estudios clínicos. Es información general, no un consejo médico.',
    reiniciarCuerpo:
      'Un tropiezo no borra lo que lograste: el tiempo que llevas se suma a tu total y tu mejor racha sigue siendo tuya. Mañana es un buen día para seguir.',
    lapso: {
      minutos: (n: number) => `${n} min`,
      horas: (n: number) => `${n} h`,
      dias: (n: number) => (n === 1 ? '1 día' : `${n} días`),
      semanas: (n: number) => (n === 1 ? '1 semana' : `${n} semanas`),
      meses: (n: number) => (n === 1 ? '1 mes' : `${n} meses`),
      anios: (n: number) => (n === 1 ? '1 año' : `${n} años`)
    },
    corto: {
      diasHoras: (days: number, hours: number) => `${days} d ${hours} h`,
      horasMinutos: (hours: number, minutes: number) => `${hours} h ${minutes} min`,
      minutos: (minutes: number) => `${minutes} min`
    },
    ola: {
      titulo: 'Surfea la ola',
      cuerpo:
        'Las ganas son como una ola: suben, llegan a su punto más alto y bajan en pocos minutos. No tienes que pelear con ellas, solo dejarlas pasar.',
      paso: 'La ola pasó',
      consejo: (name: string) =>
        `Bebe un vaso de agua, muévete o cambia de lugar: unos minutos sin ${name} y las ganas bajan solas.`,
      superado: 'Pasó la ola: lo superé',
      gracias: '¡Lo superaste! Cada ola que pasa hace más débil a la siguiente.'
    },
    beneficios: {
      tobacco_20m: 'Tu ritmo cardiaco y tu presión arterial empiezan a bajar.',
      tobacco_12h: 'El monóxido de carbono de tu sangre vuelve a niveles normales.',
      tobacco_2d: 'Las terminaciones nerviosas se recuperan: el olfato y el gusto mejoran.',
      tobacco_3d:
        'La nicotina ya salió de tu cuerpo. Las ganas suelen ser más fuertes estos días y desde aquí empiezan a ceder.',
      tobacco_2w:
        'Mejoran la circulación y la función pulmonar: caminar y subir escaleras cuesta menos.',
      tobacco_1m:
        'La tos y la falta de aire disminuyen (entre 1 y 9 meses); los cilios de los pulmones se reparan.',
      tobacco_1y:
        'Tu riesgo extra de enfermedad coronaria es la mitad que el de una persona que fuma.',
      tobacco_5y: 'El riesgo de ictus puede igualarse al de quien nunca fumó (entre 5 y 15 años).',
      tobacco_10y:
        'El riesgo de morir por cáncer de pulmón es cerca de la mitad que si siguieras fumando.',
      vape_20m: 'Tu ritmo cardiaco y tu presión arterial empiezan a bajar.',
      vape_3d:
        'La nicotina ya salió de tu cuerpo. La abstinencia alcanza su punto más alto y desde aquí afloja.',
      vape_2w: 'Respiras mejor y la circulación mejora.',
      vape_4w:
        'La mayoría de los síntomas de abstinencia a la nicotina ya pasaron (2 a 4 semanas).',
      vape_3m: 'Las ganas son mucho menos frecuentes y tus pulmones siguen recuperándose.',
      alcohol_1d: 'Tu cuerpo terminó de eliminar el alcohol y tu hidratación mejora.',
      alcohol_3d:
        'Lo más difícil suele pasar entre el día 1 y el 3; desde aquí, menos ansiedad e irritabilidad.',
      alcohol_1w: 'Duermes más profundo: el sueño REM se recupera y despiertas más descansado.',
      alcohol_2w: 'Menos acidez y mejor digestión, y ya dejaste atrás muchas calorías vacías.',
      alcohol_1m:
        'Puede bajar la grasa del hígado y mejoran la presión arterial y la sensibilidad a la insulina.',
      alcohol_3m:
        'Si el daño era leve, las enzimas del hígado suelen volver a la normalidad. Más energía y mejor ánimo.',
      alcohol_1y:
        'Bajan tus riesgos de hipertensión, de enfermedad del hígado y de varios tipos de cáncer.',
      sugar_3d: 'Las ganas de dulce suelen alcanzar su punto más alto y luego empiezan a ceder.',
      sugar_2w: 'Tu energía es más estable: menos bajones después de comer.',
      sugar_1m: 'Tu paladar se adapta: la fruta y lo natural empiezan a saberte más dulces.',
      sugar_3m: 'Lo muy dulce te sabe más intenso y las ganas aparecen mucho menos.',
      caffeine_1d:
        'La abstinencia empieza entre 12 y 24 h: un dolor de cabeza leve es normal y pasajero. Bebe agua.',
      caffeine_2d:
        'Los síntomas suelen llegar a su punto más alto entre las 20 y las 51 h; desde aquí, mejoran.',
      caffeine_9d: 'La abstinencia termina en 2 a 9 días: tu energía ya no depende de una taza.',
      caffeine_2w: 'Te duermes con más facilidad y el sueño es más profundo.',
      screen_1d: 'Recuperaste el tiempo que antes se iba deslizando la pantalla.',
      screen_1w:
        'Muchas personas notan que duermen mejor y comparan menos su vida con la de otros.',
      screen_3w:
        'Limitar las redes durante 3 semanas redujo la soledad y el bajón de ánimo en un estudio controlado.',
      gambling_1d: 'Un día entero en el que tu dinero se quedó contigo.',
      gambling_1w: 'El impulso de «recuperar lo perdido» empieza a perder fuerza.',
      gambling_1m: 'Duermes mejor y la ansiedad por los resultados baja.',
      gambling_3m: 'Las ganas aparecen cada vez menos y tus finanzas respiran.',
      cannabis_2d:
        'Pueden aparecer irritabilidad, poco apetito y mal sueño: es abstinencia y es temporal.',
      cannabis_1w: 'Lo más intenso suele pasar entre el día 2 y el 6.',
      cannabis_2w: 'La mayoría de los síntomas ya cedieron y la mente está más clara.',
      cannabis_4w:
        'Tus receptores cannabinoides vuelven a su nivel normal (≈ 4 semanas). Los sueños vívidos se calman.',
      nails_1w: 'La piel alrededor de las uñas empieza a sanar.',
      nails_1m: 'Las uñas crecen unos 3 mm al mes: ya se nota la diferencia.',
      nails_4m: 'Tus uñas se renovaron casi por completo.'
    }
  }
} as const;

export type TextosExperiencias = typeof esExperiencias;
