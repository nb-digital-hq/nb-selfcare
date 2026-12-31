interface Cifras {
  con: number;
  sin: number;
  diasCon: number;
  diasSin: number;
}
const n1 = (v: number) => v.toLocaleString('es', { maximumFractionDigits: 1 });

export const esEscritorio = {
  comun: {
    noEsDiagnostico:
      'NB SelfCare no es un dispositivo médico. Lo que ves aquí orienta tu autocuidado y no sustituye la opinión de un profesional de la salud.',
    pdfGuardado: 'PDF guardado.'
  },
  categorias: {
    proteinas: 'Proteínas',
    lacteos: 'Lácteos',
    frutasYVerduras: 'Frutas y verduras',
    cereales: 'Cereales y panes',
    legumbres: 'Legumbres',
    despensa: 'Despensa'
  },
  cocina: {
    sub: 'Recetas sencillas con sus cifras por ración. Marca lo que tienes y te decimos qué puedes preparar hoy.',
    recetas: 'Recetas',
    nevera: 'Qué hay en la nevera',
    buscar: 'Buscar por plato o ingrediente',
    todos: 'Todas',
    tiempo: 'Tiempo',
    hasta: (m: number) => `Hasta ${m} min`,
    cualquiera: 'Cualquiera',
    proteina: 'Proteína',
    alMenos: (g: number) => `Al menos ${g} g`,
    dificultad: 'Dificultad',
    facil: 'Fácil',
    media: 'Fácil o media',
    presupuesto: 'Presupuesto',
    economica: 'Económica',
    moderada: 'Económica o media',
    queHay: 'Lo que tienes en casa',
    marcados: (n: number) => (n === 1 ? '1 ingrediente marcado' : `${n} ingredientes marcados`),
    neveraSub:
      'Toca lo que tienes. Las recetas se ordenan por lo que ya hay: arriba, lo que puedes preparar hoy; abajo, lo que te falta comprar.',
    sinRecetas: 'No hay recetas con esos filtros.',
    proteinaCorta: 'de proteína',
    tienesTodo: 'Tienes todo para prepararla hoy.',
    faltan: (porcentaje: number, lista: string) =>
      porcentaje === 0
        ? `Para hacerla necesitas: ${lista}.`
        : `Ya tienes el ${porcentaje} %. Te vendría bien: ${lista}.`,
    volver: 'Volver a las recetas',
    resumenReceta: (min: number, raciones: number) =>
      `${min} min · ${raciones === 1 ? '1 ración' : `${raciones} raciones`}`,
    porRacion: 'por ración',
    veces: (v: number) => `${v}x`,
    escala: 'Cantidad',
    ingredientes: 'Ingredientes',
    comiEsto: 'Lo comí',
    raciones: 'Raciones',
    registrar: 'Anotar en Comida',
    temporizador: (paso: number) => `Temporizador del paso ${paso}`,
    temporizadorListo: (paso: number, receta: string) =>
      `Listo el temporizador del paso ${paso} de «${receta}».`
  },
  semana: {
    unidades: (n: number) => (n === 1 ? '1 unidad' : `${n} unidades`),
    anotarPrecios: 'Anotar precios',
    ocultarPrecios: 'Ocultar precios',
    sub: 'Planifica las comidas de la semana y la lista de la compra sale sola, sumando lo repetido y descontando lo que ya tienes.',
    plan: 'Plan de comidas',
    compra: 'Lista de la compra',
    anterior: 'Semana anterior',
    siguiente: 'Semana siguiente',
    estaSemana: 'Esta semana',
    rellenar: 'Completar huecos',
    rellenado: (n: number) =>
      n === 0
        ? 'No quedaban huecos.'
        : n === 1
          ? 'Se añadió 1 comida.'
          : `Se añadieron ${n} comidas.`,
    alMovil: 'Llevar al teléfono',
    tituloLista: (semana: string) => `NB SelfCare · Compra de la semana del ${semana}`,
    guardarLista: 'Guardar la lista de la compra',
    listaGuardada: 'Lista guardada. Ábrela en el teléfono desde la carpeta donde la guardaste.',
    totalSemana: (kcal: string) => `Total planificado en la semana: ${kcal} kcal.`,
    quitar: (nombre: string) => `Quitar ${nombre}`,
    listaVacia: 'Aún no hay nada que comprar.',
    listaVaciaSub: 'Añade recetas al plan de la semana y la lista se llenará sola.',
    porComprar: (n: number) => (n === 1 ? '1 producto por comprar' : `${n} productos por comprar`),
    enCasa: 'En casa',
    precio: 'Precio/kg',
    precioKg: (nombre: string) => `Precio por kilo de ${nombre}`,
    costoEstimado: 'Costo estimado',
    sinPrecio: (n: number) =>
      n === 1
        ? '1 producto sin precio no entra en el total.'
        : `${n} productos sin precio no entran en el total.`,
    capital:
      'Los precios que anotas se quedan en este equipo y mandan sobre los demás. Donde no anotaste ninguno se usa el de NB Capital, si lo publica en este equipo.',
    deCapital: (n: number, moneda: string) =>
      n === 1
        ? `1 precio viene de NB Capital (${moneda}).`
        : `${n} precios vienen de NB Capital (${moneda}).`,
    precioCapital: (nombre: string) => `Precio por kilo de ${nombre} según NB Capital`,
    deNbCapital: 'NB Capital',
    elegirReceta: 'Elegir una receta'
  },
  rutinas: {
    verMas: 'Ver más',
    sub: 'Arma tu semana de ejercicio en casa o en el gimnasio. El mapa te avisa si una parte del cuerpo se queda sin trabajo.',
    nueva: 'Nueva rutina',
    nombre: 'Nombre',
    nombreEjemplo: 'Por ejemplo: Fuerza en casa',
    lugar: 'Dónde entrenas',
    casa: 'En casa',
    gimnasio: 'En el gimnasio',
    anadirAl: 'Añadir ejercicios al',
    vacia: 'No hay ejercicios para este día.',
    vaciaSub: 'Abre el catálogo para añadir ejercicios al día seleccionado.',
    minutos: (m: number) => `${m} min aprox.`,
    series: 'Series',
    nSeries: (n: number) => (n === 1 ? '1 serie' : `${n} series`),
    repeticiones: 'Repeticiones',
    nRepeticiones: (n: number) => (n === 1 ? '1 vez' : `${n} veces`),
    segundos: 'Segundos',
    nSegundos: (n: number) => `${n} s`,
    descanso: 'Descanso',
    nDescanso: (s: number) => (s === 0 ? 'Sin descanso' : `${s} s de descanso`),
    guardar: 'Guardar rutina',
    alMovil: 'Enviar al teléfono',
    enviada: 'Los días de entreno se enviarán al teléfono en la próxima sincronización.',
    exportar: 'Guardar como archivo',
    guardarArchivo: 'Guardar la rutina',
    archivoGuardado: 'Rutina guardada como archivo.',
    equilibrio: 'Equilibrio de tu semana',
    mapa: 'Mapa del cuerpo: toca una zona para ver sus ejercicios',
    empujeTiron: (empuje: number, tiron: number) =>
      `Series de empujar: ${empuje} · Series de tirar: ${tiron}`,
    ejercicios: 'Ejercicios',
    ejerciciosDe: (zona: string) => `Ejercicios para ${zona.toLowerCase()}`,
    buscar: 'Buscar ejercicio',
    fuente:
      'Catálogo de ejercicios de dominio público. Los menos comunes conservan su nombre original.',
    guardadas: 'Tus rutinas',
    ningunaGuardada: 'Aún no has guardado ninguna rutina.',
    salir: '¿Salir sin guardar?',
    salirAviso: 'Los cambios de esta rutina se perderán.',
    salirConfirmar: 'Salir sin guardar',
    resumen: (ejercicios: number, dias: number) =>
      `${ejercicios} ejercicios · ${dias === 1 ? '1 día' : `${dias} días`} a la semana`
  },
  avisosRutina: {
    muchoEmpujePocaEspalda:
      'Mucho empuje y poca espalda: añade algún ejercicio de tirar, como un remo.',
    muchoTironPocoPecho: 'Mucho tirar y poco empujar: añade flexiones o algún press.',
    sinPiernas: 'Tus piernas no tienen trabajo esta semana.',
    sinTronco: 'Puedes añadir algo para el abdomen y la zona media.',
    diaLargo: 'Hay un día de más de 75 minutos: quizá convenga repartirlo.',
    sinDescanso: 'No hay ningún día de descanso: el cuerpo también mejora descansando.'
  },
  zonas: {
    pecho: 'Pecho',
    espalda: 'Espalda',
    hombros: 'Hombros',
    brazos: 'Brazos',
    tronco: 'Abdomen',
    gluteos: 'Glúteos',
    piernas: 'Piernas',
    cuello: 'Cuello'
  },
  niveles: {
    beginner: 'Para empezar',
    intermediate: 'Intermedio',
    expert: 'Avanzado'
  },
  causas: {
    sub: 'Cruzamos tus propios registros de los últimos meses y te contamos, en palabras sencillas, qué cosas tienden a ir juntas.',
    exportar: 'Resumen de vida en PDF',
    titulo: 'Lo que dicen tus días',
    sinHallazgos: 'Todavía no hay nada claro.',
    sinHallazgosSub: (dias: number) =>
      `Con ${dias} días con datos aún no se ve un patrón. Sigue anotando sueño, energía, comida y café: con unas semanas más empezarán a aparecer.`,
    basadoEn: (con: number, sin: number) => `Basado en ${con} días frente a ${sin} días.`,
    masDatos: '¿Tienes datos de otro aparato? Importa tu historial',
    cafe: 'El café de hoy en tu cuerpo',
    cafeSub: (limite: string) =>
      `La cafeína tarda unas 5,5 horas en reducirse a la mitad. Para dormir mejor, intenta que la última taza sea antes de las ${limite}.`,
    dormir: 'Dormir',
    limite: 'Hora límite',
    simulador: '¿Qué pasa si cambio esto?',
    simuladorSub: 'Un cálculo sencillo para hacerte una idea. No es una predicción exacta.',
    ultimaTaza: 'Última taza del día',
    tazas: 'Tazas al día',
    tipoTaza: 'Tipo de bebida',
    te: 'Té',
    expreso: 'Café expreso',
    filtrado: 'Café de filtro',
    grande: 'Café grande',
    cambioComida: 'Cambio en lo que comes',
    kcalDia: (v: number) => (v === 0 ? 'Igual que ahora' : `${v > 0 ? '+' : ''}${v} kcal al día`),
    durante: 'Durante',
    semanas: (n: number) => `${n} semanas`,
    alDormir: 'Cafeína a la hora de dormir',
    puedeCostar: 'Puede costarte dormirte.',
    noDeberiaNotarse: 'No debería notarse al dormir.',
    peso: 'Cambio de peso aproximado',
    pesoSub: (s: number) => `En ${s} semanas, si mantienes el cambio.`,
    resumenTitulo: 'NB SelfCare · Resumen de vida',
    resumenSub: 'Los últimos 90 días, calculados en este equipo.',
    medias: 'Tus medias',
    guardarResumen: 'Guardar el resumen de vida',
    etiquetas: {
      sueno: 'Horas de sueño',
      pasos: 'Pasos al día',
      kcal: 'Calorías al día',
      agua: 'Agua al día (ml)',
      energia: 'Energía (1 a 5)',
      animo: 'Ánimo (1 a 5)'
    }
  },
  hallazgos: {
    cafeTardeSueno: (h: Cifras) =>
      `Los días con café después de la hora límite dormiste ${n1(h.con)} h; los demás, ${n1(h.sin)} h.`,
    fibraEnergia: (h: Cifras) =>
      `Los días con bastante fibra tu energía fue de ${n1(h.con)} sobre 5; los demás, ${n1(h.sin)}.`,
    entrenoAnimo: (h: Cifras) =>
      `Los días que te moviste al menos 20 minutos tu ánimo fue de ${n1(h.con)}; los demás, ${n1(h.sin)}.`,
    aguaEnergia: (h: Cifras) =>
      `Los días que bebiste al menos litro y medio de agua tu energía fue de ${n1(h.con)}; los demás, ${n1(h.sin)}.`,
    ultraprocesadoDigestion: (h: Cifras) =>
      `Después de días con muchos ultraprocesados tu molestia digestiva fue de ${n1(h.con)}; después de los demás, ${n1(h.sin)}.`,
    ayunoEnergia: (h: Cifras) =>
      `El día después de completar un ayuno tu energía fue de ${n1(h.con)}; los demás, ${n1(h.sin)}.`,
    suenoEnergia: (h: Cifras) =>
      `Tras dormir 7 horas o más tu energía fue de ${n1(h.con)}; tras dormir menos, ${n1(h.sin)}.`
  },
  carpeta: {
    sub: 'Tus análisis y chequeos en un solo lugar, con su evolución y las preguntas para tu próxima consulta.',
    anotar: 'Anotar un resultado',
    hoja: 'Hoja para la consulta',
    resultados: 'Tus resultados',
    vacia: 'Aún no has anotado ningún resultado.',
    vaciaSub:
      'Copia aquí los valores de tus análisis de sangre o chequeos para ver cómo cambian con el tiempo.',
    orientativo: (rango: string) => `Rango orientativo: ${rango}. Manda el de tu laboratorio.`,
    enVault: (nombre: string) => `En NB Vault: ${nombre}`,
    preguntas: 'Preguntas para la consulta',
    preguntasSub: 'Anota lo que quieres preguntar para no olvidarlo; saldrá en la hoja.',
    preguntaEjemplo: '¿Debo repetir algún análisis?',
    marcador: 'Qué se midió',
    valor: (unidad: string) => `Valor (${unidad})`,
    vault: 'Nombre del documento en NB Vault (opcional)',
    vaultEjemplo: 'Por ejemplo: Análisis de marzo',
    vaultSub:
      'Solo es un recordatorio de dónde guardaste el informe. NB SelfCare no abre ni lee ese archivo.',
    hojaTitulo: 'Resumen para la consulta médica',
    generado: 'Generado con NB SelfCare',
    edad: 'Edad',
    tratamientos: 'Tratamientos que tomo ahora',
    sinTratamientos: 'Ningún tratamiento anotado.',
    signos: 'Últimas mediciones',
    sinSignos: 'Ninguna medición anotada.',
    tendencias: 'Tendencias',
    peso: 'Peso (tendencia, 90 días)',
    analisis: 'Últimos análisis',
    sinAnalisis: 'Ningún análisis anotado.',
    sinPreguntas: 'Ninguna pregunta pendiente.',
    guardarHoja: 'Guardar la hoja para la consulta'
  },
  marcadores: {
    glucosaAyunas: 'Glucosa en ayunas',
    hba1c: 'Hemoglobina glicada (HbA1c)',
    colesterolTotal: 'Colesterol total',
    ldl: 'Colesterol LDL',
    hdl: 'Colesterol HDL',
    trigliceridos: 'Triglicéridos',
    tsh: 'Tiroides (TSH)',
    vitaminaD: 'Vitamina D',
    vitaminaB12: 'Vitamina B12',
    ferritina: 'Ferritina (reservas de hierro)',
    hemoglobina: 'Hemoglobina',
    creatinina: 'Creatinina (riñón)',
    acidoUrico: 'Ácido úrico',
    alt: 'Hígado (ALT)',
    ast: 'Hígado (AST)',
    pcr: 'Proteína C reactiva (inflamación)',
    sodio: 'Sodio',
    potasio: 'Potasio'
  },
  posiciones: {
    dentro: 'Dentro del rango',
    debajo: 'Por debajo',
    encima: 'Por encima',
    sinRango: 'Sin rango'
  },
  aprender: {
    sinEjercicios: 'No hay ejercicios recomendados para esta zona.',
    sub: 'Lo básico, sin humo: cómo moverte con buena postura y qué hay de verdad en lo que comes.',
    cuerpo: 'Tu cuerpo',
    comida: 'Tu comida',
    toca: 'Toca una zona del cuerpo.',
    claves: 'Claves de buena postura',
    empieza: 'Para empezar en casa',
    armaRutina: 'Arma tu rutina con estos ejercicios',
    mito: 'Mito:',
    guias: {
      pecho: {
        para: 'El pecho te ayuda a empujar: levantarte del suelo, abrir una puerta pesada o mover un mueble.',
        claves: [
          'Mantén los hombros lejos de las orejas.',
          'Baja despacio y sube con control, sin rebotar.',
          'Si las flexiones cuestan, apoya las manos en una mesa o en la pared.'
        ]
      },
      espalda: {
        para: 'Una espalda fuerte te mantiene erguido y protege tu columna al cargar cosas.',
        claves: [
          'Junta las escápulas como si guardaras un lápiz entre ellas.',
          'No arquees la zona lumbar: aprieta un poco el abdomen.',
          'Tira con los codos, no con las manos.'
        ]
      },
      hombros: {
        para: 'Los hombros te dejan alcanzar lo que está en alto y llevar bolsas sin molestias.',
        claves: [
          'Empieza con poco peso: es una articulación delicada.',
          'Sube los brazos sin encoger el cuello.',
          'Si algo pellizca o duele, para y baja el peso.'
        ]
      },
      brazos: {
        para: 'Brazos fuertes facilitan cargar la compra, cuidar de alguien o tu propio peso.',
        claves: [
          'Codos pegados al cuerpo en los curls.',
          'Mueve solo la articulación que trabaja, sin balancearte.',
          'Respira: suelta el aire al hacer fuerza.'
        ]
      },
      tronco: {
        para: 'El abdomen y la zona media sostienen todo el cuerpo y cuidan tu espalda.',
        claves: [
          'En la plancha, cuerpo recto de la cabeza a los talones.',
          'No aguantes la respiración.',
          'Mejor pocos segundos bien hechos que mucho tiempo mal.'
        ]
      },
      gluteos: {
        para: 'Los glúteos te ayudan a subir escaleras, caminar estable y proteger rodillas y espalda.',
        claves: [
          'En el puente, empuja con los talones.',
          'Aprieta los glúteos arriba un segundo.',
          'No arquees la espalda para subir más.'
        ]
      },
      piernas: {
        para: 'Piernas fuertes son independencia: levantarte de una silla, caminar y no caerte.',
        claves: [
          'Rodillas en la dirección de las puntas de los pies.',
          'Baja como si fueras a sentarte en una silla.',
          'Si cuesta, usa una silla de verdad como apoyo.'
        ]
      },
      cuello: {
        para: 'Un cuello relajado reduce dolores de cabeza y la tensión de muchas horas de pantalla.',
        claves: [
          'Movimientos lentos y pequeños, nunca bruscos.',
          'Pantalla a la altura de los ojos.',
          'Haz pausas cortas cada hora.'
        ]
      }
    },
    fichas: [
      {
        titulo: 'Proteína',
        texto:
          'Ayuda a mantener los músculos, sobre todo con la edad. Repartirla en cada comida funciona mejor que tomarla toda de una vez.',
        mito: 'Más proteína no siempre es mejor: lo que sobra no se convierte en músculo.'
      },
      {
        titulo: 'Fibra',
        texto:
          'Está en verduras, frutas, legumbres y cereales integrales. Sacia, ayuda a ir al baño y cuida tu intestino.',
        mito: 'Los panes «multicereales» no siempre son integrales: mira que el primer ingrediente diga integral.'
      },
      {
        titulo: 'Agua',
        texto:
          'Las necesidades cambian con el calor y el ejercicio. Un buen indicador es el color de la orina: amarillo claro.',
        mito: 'No hace falta beber por obligación si no tienes sed y tu orina es clara.'
      },
      {
        titulo: 'Azúcar',
        texto:
          'El problema es el azúcar añadido en bebidas, dulces y productos procesados, no el de la fruta entera.',
        mito: 'La miel o la panela también son azúcar añadido.'
      },
      {
        titulo: 'Grasas',
        texto:
          'Aceite de oliva, frutos secos, aguacate y pescado aportan grasas que el cuerpo necesita.',
        mito: 'Comer grasa no engorda por sí solo: cuenta el total de lo que comes.'
      },
      {
        titulo: 'Ultraprocesados',
        texto:
          'Son productos con listas largas de ingredientes que no usarías en casa. Mejor que sean la excepción.',
        mito: '«Light» o «sin azúcar» no significa sano.'
      },
      {
        titulo: 'Sal',
        texto: 'La mayor parte de la sal viene de productos preparados, no del salero.',
        mito: 'La sal rosa o marina tiene el mismo sodio que la de mesa.'
      },
      {
        titulo: 'Desayuno',
        texto:
          'No hay una hora mágica para comer. Lo importante es lo que comes a lo largo del día.',
        mito: 'Saltarse el desayuno no «apaga» el metabolismo.'
      }
    ]
  },
  importar: {
    sub: 'Trae tu historial de relojes, básculas o aplicaciones de salud. Primero ves qué se va a importar y nada se duplica.',
    elegir: 'Elegir archivo',
    xml: {
      titulo: 'Exportación XML estándar de salud',
      texto: 'Peso, pasos, sueño, pulso en reposo, tensión y glucosa.'
    },
    csv: {
      titulo: 'CSV de actividad',
      texto: 'Una fila por día con columnas como fecha, pasos, peso o sueño.'
    },
    json: { titulo: 'JSON genérico', texto: 'Una lista de mediciones con fecha, tipo y valor.' },
    previa: 'Antes de guardar',
    formatoLeido: (f: string) => `Archivo leído como: ${f}.`,
    formatos: {
      xmlSalud: 'Exportación XML estándar de salud',
      csvActividad: 'CSV de actividad',
      json: 'JSON genérico'
    },
    tipos: {
      peso: 'Peso',
      pasos: 'Pasos',
      sueno: 'Sueño',
      pulsoReposo: 'Pulso en reposo',
      tension: 'Tensión arterial',
      glucosa: 'Glucosa'
    },
    rango: (desde: string, hasta: string) => `Del ${desde} al ${hasta}`,
    nuevas: (nuevas: string, total: string) => `${nuevas} nuevas de ${total}`,
    nada: 'El archivo no tiene mediciones que NB SelfCare reconozca.',
    ignoradas: (n: number) => `${n} mediciones con valores imposibles se dejaron fuera.`,
    recortado:
      'El archivo es muy grande: se leyó solo hasta el límite. Puedes importar el resto después.',
    confirmar: (n: number) => (n === 1 ? 'Guardar 1 medición' : `Guardar ${n} mediciones`),
    guardadas: (n: number) => (n === 1 ? '1 medición guardada.' : `${n} mediciones guardadas.`),
    privacidad:
      'El archivo se lee en este equipo y no se envía a ningún sitio. Lo que ya anotaste a mano no se pisa.'
  },
  nutricion: {
    cubre: (p: string) => `cubre un ${p} %`,
    pestana: 'Nutrición',
    menu: 'Menú sugerido del día',
    menuSub: (kcal: string, meta: string, prot: string) =>
      `${kcal} de ${meta} kcal y ${prot} g de proteína, con recetas del catálogo.`,
    ayudante: 'Lo que te falta hoy',
    falta: (nutriente: string, cantidad: string) => `${nutriente}: faltan ${cantidad}`,
    todoCubierto: 'Hoy tienes cubiertos la proteína, la fibra, el potasio y el magnesio.',
    banco: 'Banco semanal de calorías',
    bancoSub: (consumido: string, meta: string, porDia: string) =>
      `Llevas ${consumido} de ${meta} kcal esta semana. Te quedan unas ${porDia} kcal por día.`,
    micros: 'Vitaminas, minerales y fibra',
    nova: 'Nivel de procesamiento',
    novaSub: (ultra: number) => `Hoy el ${ultra} % de tus calorías vino de ultraprocesados.`,
    sinNova: 'Hoy todavía no hay alimentos con nivel de procesamiento conocido.',
    referencias: 'Referencias orientativas de adultos. El sodio es un máximo, no una meta.'
  },
  nutrientes: {
    proteina: 'Proteína (g)',
    fibra: 'Fibra',
    sodio: 'Sodio',
    potasio: 'Potasio',
    magnesio: 'Magnesio',
    calcio: 'Calcio',
    hierro: 'Hierro',
    zinc: 'Zinc',
    vitaminaC: 'Vitamina C',
    vitaminaD: 'Vitamina D',
    vitaminaB12: 'Vitamina B12'
  },
  composicion: {
    titulo: 'Composición corporal',
    anotar: 'Anotar báscula',
    anotarSub:
      'Copia lo que muestre tu báscula. Lo que dejes vacío se estima con tu altura y edad.',
    ultima: (dia: string) => `Última medición: ${dia}.`,
    vacia: 'Aún no hay mediciones de composición.',
    somatotipo: 'Tipo de cuerpo',
    somatotipos: { ectomorph: 'Delgado', mesomorph: 'Atlético', endomorph: 'Robusto' },
    campos: {
      pesoKg: 'Peso',
      imc: 'IMC',
      grasaPct: 'Grasa corporal',
      musculoKg: 'Masa muscular',
      aguaPct: 'Agua corporal',
      grasaVisceral: 'Grasa abdominal (índice)',
      huesoKg: 'Masa ósea',
      proteinaPct: 'Proteína',
      metabolismoBasal: 'Energía en reposo',
      edadMetabolica: 'Edad metabólica',
      masaMagraKg: 'Masa sin grasa',
      puntuacion: 'Puntuación',
      impedancia: 'Impedancia'
    }
  },
  digestion: {
    nota: 'Nota (opcional)',
    pestana: 'Digestión',
    titulo: 'Cómo vas al baño',
    sub: 'Elige la forma que más se parece. El 3 y el 4 son lo ideal; el 1 y el 2 indican estreñimiento; el 6 y el 7, que va demasiado rápido.',
    escala: 'Escala visual del 1 al 7',
    tipos: [
      'Bolitas duras',
      'Duro y grumoso',
      'Con grietas',
      'Suave y liso',
      'Trozos blandos',
      'Pastoso',
      'Líquido'
    ],
    molestia: 'Molestia (1 nada, 5 mucha)',
    molestiaN: (n: number) => `molestia ${n}`
  },
  foto: {
    anadir: 'Añadir foto de progreso',
    elegir: 'Elegir foto de progreso',
    ver: 'Ver foto',
    ocultar: 'Ocultar foto',
    quitar: 'Quitar foto',
    alt: 'Foto de progreso'
  },
  ayuno: {
    fases: 'Fases del ayuno',
    nombresFase: [
      'Digestión',
      'Usando reservas',
      'Más grasa como energía',
      'Grasa como energía principal',
      'Renovación'
    ],
    textosFase: [
      'El cuerpo usa lo que acabas de comer.',
      'Empieza a tirar de las reservas de azúcar.',
      'Las reservas bajan y aumenta el uso de grasa.',
      'La grasa pasa a ser la fuente principal.',
      'Fase de ayuno largo: hazlo solo si lo hablaste con un profesional.'
    ],
    romper: 'Cómo romper el ayuno con suavidad',
    pasosRomper: [
      'Empieza con agua o un caldo.',
      'Sigue con algo pequeño y fácil: yogur, fruta, huevo o verduras cocidas.',
      'Espera unos 30 minutos antes de una comida completa.',
      'Evita los atracones y los dulces muy azucarados al principio.'
    ],
    romperLargo:
      'Tras un ayuno de 18 horas o más, ve más despacio todavía y prioriza proteína y verduras.',
    protocolo: 'Tu protocolo semanal',
    protocoloSub:
      'El mismo plan que en el teléfono: se guarda al tocar y viaja con la sincronización.',
    diasAyuno: 'Días de ayuno',
    horas: 'Horas de ayuno',
    diasEntreno: 'Días de entreno',
    franja: 'Hora de entreno',
    franjas: { morning: 'Mañana', afternoon: 'Tarde', evening: 'Noche' }
  },
  perfil: {
    identidad: 'Tu perfil',
    cambiarFoto: 'Cambiar la foto de perfil',
    fotoInvalida: 'Esa imagen no se puede usar. Prueba con un JPEG, PNG o WebP.',
    cambiarNombre: 'Cambiar tu nombre',
    resumen: '{edad} años · {altura} cm · objetivo {meta} kg',
    pasos: 'pasos'
  },
  bienvenida: {
    pasoDe: (n: number, total: number) => `Paso ${n} de ${total}`,
    sobreTi: 'Sobre ti',
    sobreTiSub: 'Solo lo necesario para calcular tus objetivos.',
    cuerpo: 'Tu cuerpo',
    cuerpoSub: 'Puedes cambiarlo cuando quieras desde Perfil.',
    metas: 'Tus metas diarias',
    metasSub: 'Un punto de partida; NB SelfCare las ajusta contigo.',
    siguiente: 'Siguiente',
    atras: 'Atrás',
    telefono: 'Desde el teléfono',
    copia: 'Desde una copia'
  },
  ajustes: {
    general: 'General',
    bandejaAyuda:
      'Al cerrar la ventana, NB SelfCare puede seguir en la bandeja para que los avisos sigan llegando. Desactívalo para que cerrar sea salir.',
    hub: 'NB Hub',
    permisos: 'Permisos',
    privacidad: 'Privacidad y red',
    atajos: 'Atajos y controles',
    atajosSub: 'Atajos de teclado disponibles en toda la aplicación.',
    escala: 'Tamaño de la interfaz',
    lenguaje: 'Estilo de la interfaz',
    lenguajeSub: 'Cambia las formas, los bordes y la barra lateral. Los colores los pone el tema.',
    muestraTexto: 'Aa Bb 123',
    apagado: 'Apagado',
    cadaMin: (m: number) => `Cada ${m} min`,
    pausa: 'Pausa activa',
    vista: 'Descanso para la vista',
    agua: 'Recordatorio de agua',
    crearCopia: 'Crear una copia ahora',
    restaurarCopia: 'Restaurar una copia',
    frecuencia: 'Copia automática',
    frecuenciaSub:
      'Se guarda en la carpeta de copias de la aplicación. NB Hub también puede cambiarla si le das permiso.',
    frecuenciaConflicto: 'NB Hub cambió la frecuencia justo antes: se muestra la suya.',
    nunca: 'Nunca',
    diaria: 'Diaria',
    semanal: 'Semanal',
    mensual: 'Mensual',
    acercaLicencia: 'Licencia Apache-2.0. Código local sin nube obligatoria.',
    acercaTerceros:
      'Incluye componentes de código abierto cuyas licencias y avisos se distribuyen junto con la aplicación.'
  },
  lenguajes: {
    // Los mismos nombres que NB Sound, NB Hub y NB Books.
    material: { nombre: 'Tonal', texto: 'Píldoras, lienzo flotante y superficies por tono.' },
    cupertino: { nombre: 'Suave', texto: 'Barra lateral flotante y tarjetas agrupadas.' },
    fluent: { nombre: 'Nítido', texto: 'Fondo continuo, trazos rectos y barra de acento.' }
  },
  gruposTemas: {
    nb_selfcare: 'NB SelfCare',
    nb_hub: 'NB Hub',
    nb_books: 'NB Books',
    nb_sound: 'NB Sound',
    nb_capital: 'NB Capital',
    nb_vault: 'NB Vault',
    nb_memory: 'NB Memory',
    personal: 'Estilos personales'
  },
  atajos: [
    { accion: 'Registro rápido de comida', teclas: 'Ctrl + K' },
    { accion: 'Pantalla completa', teclas: 'F11' },
    { accion: 'Salir de pantalla completa o cerrar un panel', teclas: 'Esc' },
    { accion: 'Moverse entre pestañas y opciones', teclas: '← → ↑ ↓' },
    { accion: 'Ir al contenido', teclas: 'Tab' }
  ],
  permisos: {
    titulo: 'Permisos',
    ayuda:
      'Lo que NB SelfCare necesita del sistema. Se comprueba solo, y si algo falta se pide desde aquí con la ventana de tu sistema.',
    telefono: 'Tu teléfono',
    para: 'Que tu teléfono vinculado llegue a este equipo por tu red local.',
    estados: {
      abierto: 'Permitido',
      bloqueado: 'Bloqueado por el cortafuegos',
      sinCortafuegos: 'Permitido',
      desconocido: 'No se puede comprobar'
    },
    comprobando: 'Comprobando',
    permitir: 'Permitir',
    pidiendo: 'Esperando al sistema',
    cortafuegos: (nombre: string) =>
      `Cortafuegos del sistema: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'cortafuegos', macos: 'cortafuegos' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'NB SelfCare no usa el micrófono, la cámara ni tu ubicación. Las fotos y los archivos solo se leen cuando tú los eliges.',
    bloqueadoTitulo: 'El cortafuegos lo está bloqueando',
    bloqueadoTelefono:
      'Tu teléfono no puede llegar a este equipo. Permítelo y el sistema te pedirá confirmarlo.'
  },
  hub: {
    gestionadoTitulo: 'Gestionado en NB Hub',
    gestionadoCopia:
      'NB Hub protege las copias de seguridad de NB SelfCare. Tus registros siguen siendo de NB SelfCare y no cambian.',
    abrirHub: 'Ver la sección NB Hub',
    instalacion: 'Esta instalación',
    administrada: 'NB Hub administra esta copia.',
    administradaSub:
      'Las actualizaciones las instala NB Hub. Abrir al iniciar sesión no está disponible en esta copia, porque cada actualización cambia su ubicación.',
    independiente: 'Esta copia es independiente.',
    independienteSub: 'NB SelfCare se actualiza por su cuenta. Funciona igual con o sin NB Hub.',
    enlace: 'Conexión local',
    descripcion:
      'NB Hub puede consultar y cambiar la frecuencia de tus copias, solo si tú lo permites. Nunca accede a tus registros de salud.',
    disponible: 'NB Hub puede pedir permiso en esta sesión.',
    noDisponible: 'NB Hub no está conectado ahora.',
    solicitud: 'Permitir acceso desde NB Hub',
    alcance: (cambiar: boolean, observar: boolean) =>
      `NB Hub pide consultar la frecuencia de tus copias${cambiar ? ', cambiarla' : ''}${observar ? ' y recibir sus cambios' : ''}. NB SelfCare recordará este permiso en este equipo. Puedes revocarlo en Ajustes → NB Hub.`,
    permitir: 'Permitir y recordar',
    recordadas: (n: number) => (n === 1 ? '1 permiso recordado' : `${n} permisos recordados`),
    ninguna: 'No hay permisos recordados.',
    revocadas: 'Hay permisos revocados: esas conexiones no pueden volver a entrar.',
    revocar: 'Revocar los permisos',
    efectoRevocar: 'Las conexiones abiertas con estos permisos se cerrarán.',
    permitirSolicitudes: 'Volver a aceptar solicitudes',
    sinHub: 'Sin NB Hub, NB SelfCare funciona igual y sin conexión.',
    fallo: 'No se pudo confirmar el permiso de NB Hub.'
  },
  suite: {
    puentes: 'Funciones con otras apps',
    puentesAyuda:
      'Todas son opcionales y nunca comparten tratamientos, síntomas, diario ni medidas del cuerpo.',
    puente: {
      preciosCapital: 'Usar los precios de NB Capital en la lista de la compra',
      metasCapital: 'Mostrar aquí las metas de ahorro de NB Capital (sin montos)',
      presupuestoCapital:
        'Enviar el costo de la compra de la semana al presupuesto de comida de NB Capital',
      sesionesSound:
        'Compartir tus rutinas, la respiración y las pausas con NB Sound para que proponga música',
      escuchaSound: 'Contar la música de NB Sound como hábito de relajación (10 min al día)',
      lecturaBooks:
        'Contar la lectura de NB Books como el hábito «Leer» (su meta diaria, o 10 min)',
      lecturasBooks:
        'Compartir tus temas de salud de interés con NB Books para que proponga lecturas',
      agendaTomas: 'Añadir las tomas de medicamentos a la agenda de NB Hub (sin nombre ni dosis)'
    },
    escuchaHoy: 'Música de hoy: {min} min · racha de {dias} días',
    lecturaHoy: 'Lectura de hoy: {min} min · racha de {dias} días',
    metasTitulo: 'Metas de ahorro de NB Capital',
    metasHasta: 'hasta {fecha}',
    requiere: {
      hub: 'Requiere NB Hub instalado en este equipo.',
      capital: 'Requiere NB Capital instalado en este equipo.',
      sound: 'Requiere NB Sound instalado en este equipo.',
      books: 'Requiere NB Books instalado en este equipo.'
    },
    titulo: 'Tablero, búsqueda y agenda de NB Hub',
    descripcion:
      'NB SelfCare publica en el tablero de NB Hub tus metas del día, el anillo del día, la racha y el estado de las copias; responde a la búsqueda de toda la suite y añade tus chequeos y el ayuno en curso a la agenda. Nunca publica tratamientos, tomas, síntomas, diario ni medidas del cuerpo.',
    contrato: (v: string) => `Contrato de integración de la suite ${v}`,
    modulos: 'También incluye',
    modulo: {
      mesh: 'NB Mesh',
      copias: 'Copias cifradas',
      modelos: 'Modelos de IA',
      continuidad: 'Continuidad',
      entrada: 'Control remoto'
    },
    incluido: 'Incluido',
    meshNota:
      'El vínculo único con tus dispositivos (NB Mesh) lo gestiona NB Hub. NB SelfCare Mobile sigue usando su propio enlace cifrado con este equipo.',
    modelosNota:
      'NB SelfCare no usa modelos de IA: no ocupa espacio en la carpeta compartida de modelos.',
    tablero: 'Tablero de NB Hub',
    tableroActivo: (fecha: string) => `Publicado por última vez: ${fecha}.`,
    tableroEsperando: 'Se publicará en cuanto haya datos del día.',
    tableroSinCarpeta: 'Esta copia de prueba no publica en el tablero.',
    precios: 'Precios de NB Capital',
    preciosActivos: (n: number, moneda: string) =>
      n === 1
        ? `1 precio por kilo en ${moneda} disponible para la lista de la compra.`
        : `${n} precios por kilo en ${moneda} disponibles para la lista de la compra.`,
    preciosSinKilo:
      'NB Capital publica precios, pero ninguno por kilo: la lista de la compra solo puede usar precios por kilo.',
    preciosAusentes:
      'NB Capital no publica precios en este equipo. Puedes activarlo en NB Capital → Ajustes → NB Hub; mientras tanto la lista usa los precios que anotes.',
    cifrada: 'Copias cifradas .nbbackup',
    cifradaDescripcion:
      'Además de la copia automática, NB SelfCare puede guardar una copia cifrada con tu Llave Soberana, la misma de NB Hub, en la carpeta que elijas. Se hace con la misma frecuencia y se conservan las 5 más recientes.',
    llaveLista:
      'La clave de copias de NB SelfCare, derivada de tu Llave Soberana, está en el llavero del sistema.',
    llaveAusente:
      'Pega la clave de copias que te da NB Hub o, si no lo tienes a mano, escribe las 12 o 24 palabras de tu Llave Soberana. La frase no se guarda: solo la clave derivada para NB SelfCare, en el llavero del sistema.',
    frase: 'Llave Soberana',
    desdeHub: 'Pedir la clave a NB Hub',
    desdeHubFallo:
      'NB Hub no entregó la clave. Vincula NB SelfCare en NB Hub y desbloquea tu Llave Soberana, o escríbela abajo como respaldo.',
    desdeHubAyuda: 'Con NB SelfCare vinculado, NB Hub entrega la clave de copias sola.',
    guardarLlave: 'Guardar la llave',
    olvidarLlave: 'Olvidar la llave',
    olvidarAviso: 'NB Hub sigue abriendo con tu Llave Soberana las copias cifradas que ya existen.',
    llaveInvalida: 'No es una Llave Soberana ni una clave de copias de NB Hub válida.',
    sinLlavero: 'Este equipo no tiene llavero del sistema: no se puede guardar la llave.',
    carpeta: (nombre: string) => `Carpeta: ${nombre}`,
    sinCarpeta: 'Aún no has elegido una carpeta.',
    elegirCarpeta: 'Elegir carpeta',
    tituloCarpeta: 'Carpeta para las copias cifradas',
    quitarCarpeta: 'Dejar de usar esta carpeta',
    ultima: (fecha: string) => `Última copia cifrada: ${fecha}.`,
    hacerAhora: 'Hacer una copia cifrada ahora',
    hecha: 'Copia cifrada guardada.',
    faltaAlgo: 'Elige una carpeta y guarda tu llave para hacer copias cifradas.',
    fallo: 'No se pudo completar la acción.'
  },
  espacios: {
    diario: 'Diario',
    diaAnterior: 'Día anterior',
    diaSiguiente: 'Día siguiente',
    anadirA: (momento: string) => `Añadir a ${momento}`,
    anadiendoA: (momento: string) => `Lo que elijas se anota en ${momento}.`,
    volverAlDiario: 'Volver al diario',
    hidratacion: 'Hidratación',
    micronutrientes: 'Micronutrientes',
    masMl: (ml: number) => `+${ml} ml`,
    verNutricion: 'Ver la nutrición completa',
    resultadosDe: (consulta: string) => `Resultados de «${consulta}»`,
    buscarEnLinea: 'Buscar también en el catálogo abierto de alimentos',
    buscarEnLineaAyuda:
      'Solo se envía lo que escribiste; los productos quedan guardados en este equipo.',
    enLinea: 'En línea',
    escribeArriba:
      'Escribe en la barra superior para buscar en el catálogo. Debajo, tus favoritos y lo más reciente.',
    otrasFormas: 'Otras formas de anotar',
    filtros: 'Filtros',
    limpiarFiltros: 'Quitar filtros',
    ordenarPorCasa: 'Primero lo que puedo preparar con lo que hay',
    categoria: 'Categoría',
    pasos: 'Pasos',
    producto: 'Producto',
    cantidad: 'Cantidad',
    coste: 'Coste',
    bloquesComposicion: { masa: 'Masa', grasa: 'Grasa', metabolismo: 'Metabolismo' },
    cambio30: (kg: string) => `${kg} kg en 30 días`,
    empezoHace: (minutos: number) =>
      `Empezó hace ${Math.floor(minutos / 60)} h ${minutos % 60} min.`,
    rutinaVaciaSub: 'Añade ejercicios desde el catálogo del centro con un solo clic.',
    buscaArriba: 'Busca en la barra superior o toca un músculo del mapa para filtrar.',
    anadirEjercicio: (nombre: string) => `Añadir ${nombre} al día elegido`,
    tocaMusculo:
      'Toca un músculo para filtrar el catálogo; vuelve a tocarlo para quitar el filtro.',
    empuje: 'Empuje',
    tiron: 'Tirón',
    diasConDatos: 'Días con datos',
    diarioPersonal: 'Diario',
    planYCompra: 'Plan y compra',
    pesoYMedidas: 'Peso y medidas',
    cuidadosDiarios: 'Cuidados diarios',
    carpetaYBienestar: 'Carpeta médica y bienestar',
    patrones: 'Patrones y simuladores',
    tendencias: 'Tendencias e historial',
    guia: 'Guía del cuerpo y comida',
    fasesDelAyuno: 'Fases metabólicas',
    faseActual: 'Fase actual',
    sinCambiosReceta: 'Elige una receta de la parrilla para ver sus ingredientes y pasos.',
    tocaParaRegistrar: 'Toca cualquier forma visual para registrar de una vez.',
    verMasDias: 'Rango',
    diasCount: (n: number) => `${n} d`,
    sinResultadosMomento: 'Nada anotado en este momento.',
    panelCocina: 'Detalle y cocina',
    cerrarPanel: 'Cerrar panel'
  }
};

export type TextosEscritorio = typeof esEscritorio;
