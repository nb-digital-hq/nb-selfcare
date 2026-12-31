import type { Forma } from '../forma';
import type { TextosEscritorio } from './es';

interface Cifras {
  con: number;
  sin: number;
  diasCon: number;
  diasSin: number;
}
const n1 = (v: number) => v.toLocaleString('pt-BR', { maximumFractionDigits: 1 });

export const ptEscritorio: Forma<TextosEscritorio> = {
  comun: {
    noEsDiagnostico:
      'O NB SelfCare não é um dispositivo médico. O que você vê aqui orienta seu autocuidado e não substitui a opinião de um profissional de saúde.',
    pdfGuardado: 'PDF salvo.'
  },
  categorias: {
    proteinas: 'Proteínas',
    lacteos: 'Laticínios',
    frutasYVerduras: 'Frutas e verduras',
    cereales: 'Cereais e pães',
    legumbres: 'Leguminosas',
    despensa: 'Despensa'
  },
  cocina: {
    sub: 'Receitas simples com seus números por porção. Marque o que você tem e mostramos o que dá para preparar hoje.',
    recetas: 'Receitas',
    nevera: 'O que tem na geladeira',
    buscar: 'Buscar por prato ou ingrediente',
    todos: 'Todas',
    tiempo: 'Tempo',
    hasta: (m: number) => `Até ${m} min`,
    cualquiera: 'Qualquer',
    proteina: 'Proteína',
    alMenos: (g: number) => `Pelo menos ${g} g`,
    dificultad: 'Dificuldade',
    facil: 'Fácil',
    media: 'Fácil ou média',
    presupuesto: 'Orçamento',
    economica: 'Econômica',
    moderada: 'Econômica ou média',
    queHay: 'O que você tem em casa',
    marcados: (n: number) => (n === 1 ? '1 ingrediente marcado' : `${n} ingredientes marcados`),
    neveraSub:
      'Toque no que você tem. As receitas ficam ordenadas pelo que já existe: em cima, o que dá para preparar hoje; embaixo, o que falta comprar.',
    sinRecetas: 'Nenhuma receita com esses filtros.',
    proteinaCorta: 'de proteína',
    tienesTodo: 'Você tem tudo para prepará-la hoje.',
    faltan: (porcentaje: number, lista: string) =>
      porcentaje === 0
        ? `Para fazer, você precisa de: ${lista}.`
        : `Você já tem ${porcentaje}%. Ajudaria ter: ${lista}.`,
    volver: 'Voltar às receitas',
    resumenReceta: (min: number, raciones: number) =>
      `${min} min · ${raciones === 1 ? '1 porção' : `${raciones} porções`}`,
    porRacion: 'por porção',
    veces: (v: number) => `${v}x`,
    escala: 'Quantidade',
    ingredientes: 'Ingredientes',
    comiEsto: 'Comi isto',
    raciones: 'Porções',
    registrar: 'Anotar em Comida',
    temporizador: (paso: number) => `Timer do passo ${paso}`,
    temporizadorListo: (paso: number, receta: string) =>
      `O timer do passo ${paso} de “${receta}” terminou.`
  },
  semana: {
    unidades: (n: number) => (n === 1 ? '1 unidade' : `${n} unidades`),
    anotarPrecios: 'Anotar preços',
    ocultarPrecios: 'Ocultar preços',
    sub: 'Planeje as refeições da semana e a lista de compras se monta sozinha, somando o repetido e descontando o que você já tem.',
    plan: 'Plano de refeições',
    compra: 'Lista de compras',
    anterior: 'Semana anterior',
    siguiente: 'Próxima semana',
    estaSemana: 'Esta semana',
    rellenar: 'Completar lacunas',
    rellenado: (n: number) =>
      n === 0
        ? 'Não havia lacunas.'
        : n === 1
          ? '1 refeição adicionada.'
          : `${n} refeições adicionadas.`,
    alMovil: 'Levar ao celular',
    tituloLista: (semana: string) => `NB SelfCare · Compras da semana de ${semana}`,
    guardarLista: 'Salvar a lista de compras',
    listaGuardada: 'Lista salva. Abra no celular a partir da pasta onde você a salvou.',
    totalSemana: (kcal: string) => `Total planejado na semana: ${kcal} kcal.`,
    quitar: (nombre: string) => `Remover ${nombre}`,
    listaVacia: 'Ainda não há nada para comprar.',
    listaVaciaSub: 'Adicione receitas ao plano da semana e a lista se preenche sozinha.',
    porComprar: (n: number) => (n === 1 ? '1 produto para comprar' : `${n} produtos para comprar`),
    enCasa: 'Em casa',
    precio: 'Preço/kg',
    precioKg: (nombre: string) => `Preço por quilo de ${nombre}`,
    costoEstimado: 'Custo estimado',
    sinPrecio: (n: number) =>
      n === 1
        ? '1 produto sem preço não entra no total.'
        : `${n} produtos sem preço não entram no total.`,
    capital:
      'Os preços que você anota ficam neste computador e têm prioridade. Onde você não anotou nenhum, é usado o do NB Capital, se ele o publicar neste computador.',
    deCapital: (n: number, moneda: string) =>
      n === 1
        ? `1 preço vem do NB Capital (${moneda}).`
        : `${n} preços vêm do NB Capital (${moneda}).`,
    precioCapital: (nombre: string) => `Preço por quilo de ${nombre} segundo o NB Capital`,
    deNbCapital: 'NB Capital',
    elegirReceta: 'Escolher uma receita'
  },
  rutinas: {
    verMas: 'Ver mais',
    sub: 'Monte sua semana de exercícios em casa ou na academia. O mapa avisa se alguma parte do corpo fica sem trabalho.',
    nueva: 'Novo treino',
    nombre: 'Nome',
    nombreEjemplo: 'Por exemplo: Força em casa',
    lugar: 'Onde você treina',
    casa: 'Em casa',
    gimnasio: 'Na academia',
    anadirAl: 'Adicionar exercícios a',
    vacia: 'Não há exercícios para este dia.',
    vaciaSub: 'Abra o catálogo para adicionar exercícios ao dia selecionado.',
    minutos: (m: number) => `cerca de ${m} min`,
    series: 'Séries',
    nSeries: (n: number) => (n === 1 ? '1 série' : `${n} séries`),
    repeticiones: 'Repetições',
    nRepeticiones: (n: number) => (n === 1 ? '1 vez' : `${n} vezes`),
    segundos: 'Segundos',
    nSegundos: (n: number) => `${n} s`,
    descanso: 'Descanso',
    nDescanso: (s: number) => (s === 0 ? 'Sem descanso' : `${s} s de descanso`),
    guardar: 'Salvar treino',
    alMovil: 'Enviar ao celular',
    enviada: 'Os dias de treino chegarão ao celular na próxima sincronização.',
    exportar: 'Salvar como arquivo',
    guardarArchivo: 'Salvar o treino',
    archivoGuardado: 'Treino salvo como arquivo.',
    equilibrio: 'Equilíbrio da sua semana',
    mapa: 'Mapa do corpo: toque numa área para ver seus exercícios',
    empujeTiron: (empuje: number, tiron: number) =>
      `Séries de empurrar: ${empuje} · Séries de puxar: ${tiron}`,
    ejercicios: 'Exercícios',
    ejerciciosDe: (zona: string) => `Exercícios para ${zona.toLowerCase()}`,
    buscar: 'Buscar exercício',
    fuente: 'Catálogo de exercícios de domínio público. Os menos comuns mantêm o nome original.',
    guardadas: 'Seus treinos',
    ningunaGuardada: 'Você ainda não salvou nenhum treino.',
    salir: 'Sair sem salvar?',
    salirAviso: 'As alterações deste treino serão perdidas.',
    salirConfirmar: 'Sair sem salvar',
    resumen: (ejercicios: number, dias: number) =>
      `${ejercicios} exercícios · ${dias === 1 ? '1 dia' : `${dias} dias`} por semana`
  },
  avisosRutina: {
    muchoEmpujePocaEspalda:
      'Muito empurrar e pouca costas: adicione um exercício de puxar, como uma remada.',
    muchoTironPocoPecho: 'Muito puxar e pouco empurrar: adicione flexões ou algum supino.',
    sinPiernas: 'Suas pernas não têm trabalho nesta semana.',
    sinTronco: 'Você pode incluir algo para o abdômen e a região central.',
    diaLargo: 'Há um dia com mais de 75 minutos: talvez valha dividi-lo.',
    sinDescanso: 'Não há nenhum dia de descanso: o corpo também melhora descansando.'
  },
  zonas: {
    pecho: 'Peito',
    espalda: 'Costas',
    hombros: 'Ombros',
    brazos: 'Braços',
    tronco: 'Abdômen',
    gluteos: 'Glúteos',
    piernas: 'Pernas',
    cuello: 'Pescoço'
  },
  niveles: {
    beginner: 'Para começar',
    intermediate: 'Intermediário',
    expert: 'Avançado'
  },
  causas: {
    sub: 'Cruzamos seus próprios registros dos últimos meses e contamos, em palavras simples, quais coisas costumam andar juntas.',
    exportar: 'Resumo de vida em PDF',
    titulo: 'O que seus dias dizem',
    sinHallazgos: 'Ainda não há nada claro.',
    sinHallazgosSub: (dias: number) =>
      `Com ${dias} dias de dados ainda não aparece um padrão. Continue anotando sono, energia, comida e café: em algumas semanas eles vão surgir.`,
    basadoEn: (con: number, sin: number) => `Com base em ${con} dias contra ${sin} dias.`,
    masDatos: 'Tem dados de outro aparelho? Importe seu histórico',
    cafe: 'O café de hoje no seu corpo',
    cafeSub: (limite: string) =>
      `A cafeína leva cerca de 5,5 horas para cair pela metade. Para dormir melhor, tente tomar a última xícara antes das ${limite}.`,
    dormir: 'Dormir',
    limite: 'Horário limite',
    simulador: 'E se eu mudar isto?',
    simuladorSub: 'Um cálculo simples para você ter uma ideia. Não é uma previsão exata.',
    ultimaTaza: 'Última xícara do dia',
    tazas: 'Xícaras por dia',
    tipoTaza: 'Tipo de bebida',
    te: 'Chá',
    expreso: 'Café expresso',
    filtrado: 'Café coado',
    grande: 'Café grande',
    cambioComida: 'Mudança no que você come',
    kcalDia: (v: number) => (v === 0 ? 'Igual a agora' : `${v > 0 ? '+' : ''}${v} kcal por dia`),
    durante: 'Durante',
    semanas: (n: number) => `${n} semanas`,
    alDormir: 'Cafeína na hora de dormir',
    puedeCostar: 'Pode dificultar o sono.',
    noDeberiaNotarse: 'Não deve ser notada na hora de dormir.',
    peso: 'Mudança de peso aproximada',
    pesoSub: (s: number) => `Em ${s} semanas, se você mantiver a mudança.`,
    resumenTitulo: 'NB SelfCare · Resumo de vida',
    resumenSub: 'Os últimos 90 dias, calculados neste computador.',
    medias: 'Suas médias',
    guardarResumen: 'Salvar o resumo de vida',
    etiquetas: {
      sueno: 'Horas de sono',
      pasos: 'Passos por dia',
      kcal: 'Calorias por dia',
      agua: 'Água por dia (ml)',
      energia: 'Energia (1 a 5)',
      animo: 'Humor (1 a 5)'
    }
  },
  hallazgos: {
    cafeTardeSueno: (h: Cifras) =>
      `Nos dias com café depois do horário limite você dormiu ${n1(h.con)} h; nos outros, ${n1(h.sin)} h.`,
    fibraEnergia: (h: Cifras) =>
      `Nos dias com bastante fibra sua energia foi ${n1(h.con)} de 5; nos outros, ${n1(h.sin)}.`,
    entrenoAnimo: (h: Cifras) =>
      `Nos dias em que você se mexeu pelo menos 20 minutos seu humor foi ${n1(h.con)}; nos outros, ${n1(h.sin)}.`,
    aguaEnergia: (h: Cifras) =>
      `Nos dias em que você bebeu pelo menos um litro e meio de água sua energia foi ${n1(h.con)}; nos outros, ${n1(h.sin)}.`,
    ultraprocesadoDigestion: (h: Cifras) =>
      `Depois de dias com muitos ultraprocessados seu desconforto digestivo foi ${n1(h.con)}; depois dos outros, ${n1(h.sin)}.`,
    ayunoEnergia: (h: Cifras) =>
      `No dia seguinte a completar um jejum sua energia foi ${n1(h.con)}; nos outros, ${n1(h.sin)}.`,
    suenoEnergia: (h: Cifras) =>
      `Depois de dormir 7 horas ou mais sua energia foi ${n1(h.con)}; depois de dormir menos, ${n1(h.sin)}.`
  },
  carpeta: {
    sub: 'Seus exames e check-ups num só lugar, com a evolução e as perguntas para a próxima consulta.',
    anotar: 'Anotar um resultado',
    hoja: 'Folha para a consulta',
    resultados: 'Seus resultados',
    vacia: 'Você ainda não anotou nenhum resultado.',
    vaciaSub:
      'Copie aqui os valores dos seus exames de sangue ou check-ups para ver como mudam com o tempo.',
    orientativo: (rango: string) => `Faixa de referência: ${rango}. Vale a do seu laboratório.`,
    enVault: (nombre: string) => `No NB Vault: ${nombre}`,
    preguntas: 'Perguntas para a consulta',
    preguntasSub: 'Anote o que quer perguntar para não esquecer; vai aparecer na folha.',
    preguntaEjemplo: 'Devo repetir algum exame?',
    marcador: 'O que foi medido',
    valor: (unidad: string) => `Valor (${unidad})`,
    vault: 'Nome do documento no NB Vault (opcional)',
    vaultEjemplo: 'Por exemplo: Exame de março',
    vaultSub:
      'É só um lembrete de onde você guardou o laudo. O NB SelfCare não abre nem lê esse arquivo.',
    hojaTitulo: 'Resumo para a consulta médica',
    generado: 'Gerado com o NB SelfCare',
    edad: 'Idade',
    tratamientos: 'Tratamentos que tomo agora',
    sinTratamientos: 'Nenhum tratamento anotado.',
    signos: 'Últimas medições',
    sinSignos: 'Nenhuma medição anotada.',
    tendencias: 'Tendências',
    peso: 'Peso (tendência, 90 dias)',
    analisis: 'Últimos exames',
    sinAnalisis: 'Nenhum exame anotado.',
    sinPreguntas: 'Nenhuma pergunta pendente.',
    guardarHoja: 'Salvar a folha para a consulta'
  },
  marcadores: {
    glucosaAyunas: 'Glicose em jejum',
    hba1c: 'Hemoglobina glicada (HbA1c)',
    colesterolTotal: 'Colesterol total',
    ldl: 'Colesterol LDL',
    hdl: 'Colesterol HDL',
    trigliceridos: 'Triglicerídeos',
    tsh: 'Tireoide (TSH)',
    vitaminaD: 'Vitamina D',
    vitaminaB12: 'Vitamina B12',
    ferritina: 'Ferritina (reservas de ferro)',
    hemoglobina: 'Hemoglobina',
    creatinina: 'Creatinina (rim)',
    acidoUrico: 'Ácido úrico',
    alt: 'Fígado (ALT)',
    ast: 'Fígado (AST)',
    pcr: 'Proteína C reativa (inflamação)',
    sodio: 'Sódio',
    potasio: 'Potássio'
  },
  posiciones: {
    dentro: 'Dentro da faixa',
    debajo: 'Abaixo',
    encima: 'Acima',
    sinRango: 'Sem faixa'
  },
  aprender: {
    sinEjercicios: 'Não há exercícios recomendados para esta região.',
    sub: 'O básico, sem enrolação: como se mexer com boa postura e o que é verdade sobre o que você come.',
    cuerpo: 'Seu corpo',
    comida: 'Sua comida',
    toca: 'Toque numa área do corpo.',
    claves: 'Dicas de boa postura',
    empieza: 'Para começar em casa',
    armaRutina: 'Monte seu treino com estes exercícios',
    mito: 'Mito:',
    guias: {
      pecho: {
        para: 'O peito ajuda você a empurrar: levantar do chão, abrir uma porta pesada ou mover um móvel.',
        claves: [
          'Mantenha os ombros longe das orelhas.',
          'Desça devagar e suba com controle, sem quicar.',
          'Se as flexões forem difíceis, apoie as mãos numa mesa ou na parede.'
        ]
      },
      espalda: {
        para: 'Costas fortes mantêm você ereto e protegem a coluna ao carregar coisas.',
        claves: [
          'Junte as escápulas como se segurasse um lápis entre elas.',
          'Não arqueie a lombar: contraia um pouco o abdômen.',
          'Puxe com os cotovelos, não com as mãos.'
        ]
      },
      hombros: {
        para: 'Os ombros permitem alcançar o que está no alto e carregar sacolas sem incômodo.',
        claves: [
          'Comece com pouco peso: é uma articulação delicada.',
          'Levante os braços sem encolher o pescoço.',
          'Se algo beliscar ou doer, pare e diminua o peso.'
        ]
      },
      brazos: {
        para: 'Braços fortes facilitam carregar as compras, cuidar de alguém ou do próprio peso.',
        claves: [
          'Cotovelos colados ao corpo nas roscas.',
          'Mova só a articulação que trabalha, sem balançar.',
          'Respire: solte o ar ao fazer força.'
        ]
      },
      tronco: {
        para: 'O abdômen e a região central sustentam todo o corpo e cuidam das costas.',
        claves: [
          'Na prancha, corpo reto da cabeça aos calcanhares.',
          'Não prenda a respiração.',
          'Poucos segundos bem feitos valem mais que muito tempo mal feito.'
        ]
      },
      gluteos: {
        para: 'Os glúteos ajudam a subir escadas, caminhar com firmeza e proteger joelhos e costas.',
        claves: [
          'Na ponte, empurre com os calcanhares.',
          'Contraia os glúteos em cima por um segundo.',
          'Não arqueie as costas para subir mais.'
        ]
      },
      piernas: {
        para: 'Pernas fortes são independência: levantar da cadeira, caminhar e não cair.',
        claves: [
          'Joelhos na direção das pontas dos pés.',
          'Desça como se fosse sentar numa cadeira.',
          'Se for difícil, use uma cadeira de verdade como apoio.'
        ]
      },
      cuello: {
        para: 'Um pescoço relaxado diminui dores de cabeça e a tensão de muitas horas de tela.',
        claves: [
          'Movimentos lentos e pequenos, nunca bruscos.',
          'Tela na altura dos olhos.',
          'Faça pausas curtas a cada hora.'
        ]
      }
    },
    fichas: [
      {
        titulo: 'Proteína',
        texto:
          'Ajuda a manter os músculos, sobretudo com a idade. Distribuí-la nas refeições funciona melhor que tomá-la toda de uma vez.',
        mito: 'Mais proteína nem sempre é melhor: o que sobra não vira músculo.'
      },
      {
        titulo: 'Fibra',
        texto:
          'Está em verduras, frutas, leguminosas e cereais integrais. Dá saciedade, ajuda o intestino a funcionar e cuida dele.',
        mito: 'Pão «multigrãos» nem sempre é integral: veja se o primeiro ingrediente diz integral.'
      },
      {
        titulo: 'Água',
        texto:
          'A necessidade muda com o calor e o exercício. Um bom indicador é a cor da urina: amarelo claro.',
        mito: 'Não é preciso beber por obrigação se você não tem sede e a urina está clara.'
      },
      {
        titulo: 'Açúcar',
        texto:
          'O problema é o açúcar adicionado em bebidas, doces e produtos processados, não o da fruta inteira.',
        mito: 'Mel e rapadura também são açúcar adicionado.'
      },
      {
        titulo: 'Gorduras',
        texto: 'Azeite, castanhas, abacate e peixe trazem gorduras de que o corpo precisa.',
        mito: 'Comer gordura não engorda por si só: conta o total do que você come.'
      },
      {
        titulo: 'Ultraprocessados',
        texto:
          'São produtos com listas longas de ingredientes que você não usaria em casa. Melhor que sejam exceção.',
        mito: '«Light» ou «sem açúcar» não significa saudável.'
      },
      {
        titulo: 'Sal',
        texto: 'A maior parte do sal vem de produtos prontos, não do saleiro.',
        mito: 'O sal rosa ou marinho tem o mesmo sódio que o de mesa.'
      },
      {
        titulo: 'Café da manhã',
        texto: 'Não há hora mágica para comer. O que importa é o que você come ao longo do dia.',
        mito: 'Pular o café da manhã não «desliga» o metabolismo.'
      }
    ]
  },
  importar: {
    sub: 'Traga seu histórico de relógios, balanças ou apps de saúde. Primeiro você vê o que será importado e nada se duplica.',
    elegir: 'Escolher arquivo',
    xml: {
      titulo: 'Exportação XML padrão de saúde',
      texto: 'Peso, passos, sono, pulso em repouso, pressão e glicose.'
    },
    csv: {
      titulo: 'CSV de atividade',
      texto: 'Uma linha por dia com colunas como data, passos, peso ou sono.'
    },
    json: { titulo: 'JSON genérico', texto: 'Uma lista de medições com data, tipo e valor.' },
    previa: 'Antes de salvar',
    formatoLeido: (f: string) => `Arquivo lido como: ${f}.`,
    formatos: {
      xmlSalud: 'Exportação XML padrão de saúde',
      csvActividad: 'CSV de atividade',
      json: 'JSON genérico'
    },
    tipos: {
      peso: 'Peso',
      pasos: 'Passos',
      sueno: 'Sono',
      pulsoReposo: 'Pulso em repouso',
      tension: 'Pressão arterial',
      glucosa: 'Glicose'
    },
    rango: (desde: string, hasta: string) => `De ${desde} a ${hasta}`,
    nuevas: (nuevas: string, total: string) => `${nuevas} novas de ${total}`,
    nada: 'O arquivo não tem medições que o NB SelfCare reconheça.',
    ignoradas: (n: number) => `${n} medições com valores impossíveis ficaram de fora.`,
    recortado:
      'O arquivo é muito grande: foi lido só até o limite. Você pode importar o resto depois.',
    confirmar: (n: number) => (n === 1 ? 'Salvar 1 medição' : `Salvar ${n} medições`),
    guardadas: (n: number) => (n === 1 ? '1 medição salva.' : `${n} medições salvas.`),
    privacidad:
      'O arquivo é lido neste computador e não é enviado a lugar nenhum. O que você anotou à mão nunca é sobrescrito.'
  },
  nutricion: {
    cubre: (p: string) => `cobre ${p} %`,
    pestana: 'Nutrição',
    menu: 'Cardápio sugerido do dia',
    menuSub: (kcal: string, meta: string, prot: string) =>
      `${kcal} de ${meta} kcal e ${prot} g de proteína, com receitas do catálogo.`,
    ayudante: 'O que falta hoje',
    falta: (nutriente: string, cantidad: string) => `${nutriente}: faltam ${cantidad}`,
    todoCubierto: 'Hoje você já cobriu proteína, fibra, potássio e magnésio.',
    banco: 'Banco semanal de calorias',
    bancoSub: (consumido: string, meta: string, porDia: string) =>
      `Você já consumiu ${consumido} de ${meta} kcal nesta semana. Restam cerca de ${porDia} kcal por dia.`,
    micros: 'Vitaminas, minerais e fibra',
    nova: 'Nível de processamento',
    novaSub: (ultra: number) => `Hoje ${ultra}% das suas calorias vieram de ultraprocessados.`,
    sinNova: 'Hoje ainda não há alimentos com nível de processamento conhecido.',
    referencias: 'Valores de referência para adultos. O sódio é um máximo, não uma meta.'
  },
  nutrientes: {
    proteina: 'Proteína (g)',
    fibra: 'Fibra',
    sodio: 'Sódio',
    potasio: 'Potássio',
    magnesio: 'Magnésio',
    calcio: 'Cálcio',
    hierro: 'Ferro',
    zinc: 'Zinco',
    vitaminaC: 'Vitamina C',
    vitaminaD: 'Vitamina D',
    vitaminaB12: 'Vitamina B12'
  },
  composicion: {
    titulo: 'Composição corporal',
    anotar: 'Anotar balança',
    anotarSub:
      'Copie o que sua balança mostra. O que ficar vazio é estimado com sua altura e idade.',
    ultima: (dia: string) => `Última medição: ${dia}.`,
    vacia: 'Ainda não há medições de composição.',
    somatotipo: 'Tipo de corpo',
    somatotipos: { ectomorph: 'Magro', mesomorph: 'Atlético', endomorph: 'Robusto' },
    campos: {
      pesoKg: 'Peso',
      imc: 'IMC',
      grasaPct: 'Gordura corporal',
      musculoKg: 'Massa muscular',
      aguaPct: 'Água corporal',
      grasaVisceral: 'Gordura abdominal (índice)',
      huesoKg: 'Massa óssea',
      proteinaPct: 'Proteína',
      metabolismoBasal: 'Energia em repouso',
      edadMetabolica: 'Idade metabólica',
      masaMagraKg: 'Massa sem gordura',
      puntuacion: 'Pontuação',
      impedancia: 'Impedância'
    }
  },
  digestion: {
    nota: 'Nota (opcional)',
    pestana: 'Digestão',
    titulo: 'Como vai o intestino',
    sub: 'Escolha a forma mais parecida. 3 e 4 são o ideal; 1 e 2 indicam prisão de ventre; 6 e 7, que está rápido demais.',
    escala: 'Escala visual de 1 a 7',
    tipos: [
      'Bolinhas duras',
      'Duro e granuloso',
      'Com rachaduras',
      'Macio e liso',
      'Pedaços moles',
      'Pastoso',
      'Líquido'
    ],
    molestia: 'Desconforto (1 nenhum, 5 muito)',
    molestiaN: (n: number) => `desconforto ${n}`
  },
  foto: {
    anadir: 'Adicionar foto de progresso',
    elegir: 'Escolher foto de progresso',
    ver: 'Ver foto',
    ocultar: 'Ocultar foto',
    quitar: 'Remover foto',
    alt: 'Foto de progresso'
  },
  ayuno: {
    fases: 'Fases do jejum',
    nombresFase: [
      'Digestão',
      'Usando reservas',
      'Mais gordura como energia',
      'Gordura como energia principal',
      'Renovação'
    ],
    textosFase: [
      'O corpo usa o que você acabou de comer.',
      'Começa a usar as reservas de açúcar.',
      'As reservas caem e aumenta o uso de gordura.',
      'A gordura passa a ser a fonte principal.',
      'Fase de jejum longo: faça só se tiver conversado com um profissional.'
    ],
    romper: 'Como quebrar o jejum com suavidade',
    pasosRomper: [
      'Comece com água ou um caldo.',
      'Siga com algo pequeno e leve: iogurte, fruta, ovo ou legumes cozidos.',
      'Espere uns 30 minutos antes de uma refeição completa.',
      'Evite exageros e doces muito açucarados no começo.'
    ],
    romperLargo:
      'Depois de um jejum de 18 horas ou mais, vá ainda mais devagar e priorize proteína e legumes.',
    protocolo: 'Seu plano semanal',
    protocoloSub: 'O mesmo plano do celular: é salvo ao tocar e viaja com a sincronização.',
    diasAyuno: 'Dias de jejum',
    horas: 'Horas de jejum',
    diasEntreno: 'Dias de treino',
    franja: 'Horário do treino',
    franjas: { morning: 'Manhã', afternoon: 'Tarde', evening: 'Noite' }
  },
  perfil: {
    identidad: 'O teu perfil',
    cambiarFoto: 'Mudar a foto de perfil',
    fotoInvalida: 'Essa imagem não pode ser usada. Experimenta um JPEG, PNG ou WebP.',
    cambiarNombre: 'Mudar o teu nome',
    resumen: '{edad} anos · {altura} cm · objetivo {meta} kg',
    pasos: 'passos'
  },
  bienvenida: {
    pasoDe: (n: number, total: number) => `Passo ${n} de ${total}`,
    sobreTi: 'Sobre você',
    sobreTiSub: 'Só o necessário para calcular suas metas.',
    cuerpo: 'Seu corpo',
    cuerpoSub: 'Você pode mudar quando quiser em Perfil.',
    metas: 'Suas metas diárias',
    metasSub: 'Um ponto de partida; o NB SelfCare as ajusta com você.',
    siguiente: 'Próximo',
    atras: 'Voltar',
    telefono: 'Do telefone',
    copia: 'De uma cópia'
  },
  ajustes: {
    general: 'Geral',
    bandejaAyuda:
      'Ao fechar a janela, o NB SelfCare pode continuar na bandeja para que os avisos continuem chegando. Desative para que fechar encerre o aplicativo.',
    hub: 'NB Hub',
    permisos: 'Permissões',
    privacidad: 'Privacidade e rede',
    atajos: 'Atalhos e controles',
    atajosSub: 'Atalhos de teclado disponíveis em todo o app.',
    escala: 'Tamanho da interface',
    lenguaje: 'Estilo da interface',
    lenguajeSub: 'Muda as formas, as bordas e a barra lateral. As cores vêm do tema.',
    muestraTexto: 'Aa Bb 123',
    apagado: 'Desligado',
    cadaMin: (m: number) => `A cada ${m} min`,
    pausa: 'Pausa ativa',
    vista: 'Descanso para os olhos',
    agua: 'Lembrete de água',
    crearCopia: 'Criar uma cópia agora',
    restaurarCopia: 'Restaurar uma cópia',
    frecuencia: 'Backup automático',
    frecuenciaSub:
      'É salvo na pasta de backups do app. O NB Hub também pode alterá-lo se você permitir.',
    frecuenciaConflicto: 'O NB Hub mudou a frequência logo antes: o valor dele é mostrado.',
    nunca: 'Nunca',
    diaria: 'Diário',
    semanal: 'Semanal',
    mensual: 'Mensal',
    acercaLicencia: 'Licença Apache-2.0. Aplicativo local sem nuvem obrigatória.',
    acercaTerceros:
      'Inclui componentes de código aberto cujas licenças e avisos são distribuídos junto com o aplicativo.'
  },
  lenguajes: {
    // Los mismos nombres que NB Sound, NB Hub y NB Books.
    material: { nombre: 'Tonal', texto: 'Pílulas, tela flutuante e superfícies tonais.' },
    cupertino: { nombre: 'Suave', texto: 'Barra lateral flutuante e cartões agrupados.' },
    fluent: { nombre: 'Nítido', texto: 'Fundo contínuo, traços retos e barra de destaque.' }
  },
  gruposTemas: {
    nb_selfcare: 'NB SelfCare',
    nb_hub: 'NB Hub',
    nb_books: 'NB Books',
    nb_sound: 'NB Sound',
    nb_capital: 'NB Capital',
    nb_vault: 'NB Vault',
    nb_memory: 'NB Memory',
    personal: 'Estilos pessoais'
  },
  atajos: [
    { accion: 'Registro rápido de comida', teclas: 'Ctrl + K' },
    { accion: 'Tela cheia', teclas: 'F11' },
    { accion: 'Sair da tela cheia ou fechar um painel', teclas: 'Esc' },
    { accion: 'Mover-se entre abas e opções', teclas: '← → ↑ ↓' },
    { accion: 'Ir ao conteúdo', teclas: 'Tab' }
  ],
  permisos: {
    titulo: 'Permissões',
    ayuda:
      'O que o NB SelfCare precisa do sistema. É verificado automaticamente e, se faltar algo, é pedido daqui com a janela do seu sistema.',
    telefono: 'Seu celular',
    para: 'Que seu celular vinculado chegue a este computador pela sua rede local.',
    estados: {
      abierto: 'Permitido',
      bloqueado: 'Bloqueado pelo firewall',
      sinCortafuegos: 'Permitido',
      desconocido: 'Não é possível verificar'
    },
    comprobando: 'Verificando',
    permitir: 'Permitir',
    pidiendo: 'Aguardando o sistema',
    cortafuegos: (nombre: string) =>
      `Firewall do sistema: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'firewall', macos: 'firewall' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'O NB SelfCare não usa o microfone, a câmera nem sua localização. Fotos e arquivos só são lidos quando você os escolhe.',
    bloqueadoTitulo: 'O firewall está bloqueando',
    bloqueadoTelefono:
      'Seu celular não consegue chegar a este computador. Permita e o sistema pedirá sua confirmação.'
  },
  hub: {
    gestionadoTitulo: 'Gerenciado no NB Hub',
    gestionadoCopia:
      'O NB Hub protege as cópias de segurança do NB SelfCare. Seus registros continuam sendo do NB SelfCare e não mudam.',
    abrirHub: 'Ver a seção NB Hub',
    instalacion: 'Esta instalação',
    administrada: 'O NB Hub administra esta cópia.',
    administradaSub:
      'As atualizações são instaladas pelo NB Hub. Abrir ao iniciar sessão não está disponível nesta cópia, porque cada atualização muda sua localização.',
    independiente: 'Esta cópia é independente.',
    independienteSub: 'O NB SelfCare se atualiza sozinho. Funciona igual com ou sem o NB Hub.',
    enlace: 'Conexão local',
    descripcion:
      'O NB Hub pode consultar e alterar a frequência dos seus backups, só se você permitir. Ele nunca acessa seus registros de saúde.',
    disponible: 'O NB Hub pode pedir permissão nesta sessão.',
    noDisponible: 'O NB Hub não está conectado agora.',
    solicitud: 'Permitir acesso do NB Hub',
    alcance: (cambiar: boolean, observar: boolean) =>
      `O NB Hub pede para consultar a frequência dos seus backups${cambiar ? ', alterá-la' : ''}${observar ? ' e receber suas mudanças' : ''}. O NB SelfCare vai lembrar esta permissão neste computador. Você pode revogá-la em Configurações → NB Hub.`,
    permitir: 'Permitir e lembrar',
    recordadas: (n: number) => (n === 1 ? '1 permissão lembrada' : `${n} permissões lembradas`),
    ninguna: 'Não há permissões lembradas.',
    revocadas: 'Há permissões revogadas: essas conexões não podem voltar a entrar.',
    revocar: 'Revogar as permissões',
    efectoRevocar: 'As conexões abertas com essas permissões serão fechadas.',
    permitirSolicitudes: 'Voltar a aceitar pedidos',
    sinHub: 'Sem o NB Hub, o NB SelfCare funciona igual e sem conexão.',
    fallo: 'Não foi possível confirmar a permissão do NB Hub.'
  },
  suite: {
    puentes: 'Funções com outros apps',
    puentesAyuda:
      'Todas são opcionais e nunca compartilham tratamentos, sintomas, diário nem medidas do corpo.',
    puente: {
      preciosCapital: 'Usar os preços do NB Capital na lista de compras',
      metasCapital: 'Mostrar aqui as metas de poupança do NB Capital (sem valores)',
      presupuestoCapital:
        'Enviar o custo das compras da semana ao orçamento de comida do NB Capital',
      sesionesSound:
        'Compartilhar suas rotinas, respiração e pausas com o NB Sound para que ele sugira música',
      escuchaSound: 'Contar a música do NB Sound como hábito de relaxamento (10 min por dia)',
      lecturaBooks: 'Contar a leitura do NB Books como o hábito «Ler» (sua meta diária, ou 10 min)',
      lecturasBooks:
        'Compartilhar seus temas de saúde de interesse com o NB Books para que ele sugira leituras',
      agendaTomas: 'Adicionar as doses de medicamentos à agenda do NB Hub (sem nome nem dose)'
    },
    escuchaHoy: 'Música de hoje: {min} min · sequência de {dias} dias',
    lecturaHoy: 'Leitura de hoje: {min} min · sequência de {dias} dias',
    metasTitulo: 'Metas de poupança do NB Capital',
    metasHasta: 'até {fecha}',
    requiere: {
      hub: 'Requer o NB Hub instalado neste computador.',
      capital: 'Requer o NB Capital instalado neste computador.',
      sound: 'Requer o NB Sound instalado neste computador.',
      books: 'Requer o NB Books instalado neste computador.'
    },
    titulo: 'Painel, busca e agenda do NB Hub',
    descripcion:
      'O NB SelfCare publica no painel do NB Hub suas metas do dia, o anel do dia, a sequência e o estado das cópias; responde à busca de toda a suíte e adiciona seus check-ups e o jejum em andamento à agenda. Nunca publica tratamentos, doses, sintomas, diário nem medidas do corpo.',
    contrato: (v: string) => `Contrato de integração da suíte ${v}`,
    modulos: 'Também inclui',
    modulo: {
      mesh: 'NB Mesh',
      copias: 'Cópias criptografadas',
      modelos: 'Modelos de IA',
      continuidad: 'Continuidade',
      entrada: 'Controle remoto'
    },
    incluido: 'Incluído',
    meshNota:
      'O vínculo único com seus dispositivos (NB Mesh) é gerenciado pelo NB Hub. O NB SelfCare Mobile continua usando seu próprio vínculo criptografado com este computador.',
    modelosNota:
      'O NB SelfCare não usa modelos de IA: não ocupa espaço na pasta compartilhada de modelos.',
    tablero: 'Painel do NB Hub',
    tableroActivo: (fecha: string) => `Publicado pela última vez: ${fecha}.`,
    tableroEsperando: 'Será publicado assim que houver dados do dia.',
    tableroSinCarpeta: 'Esta cópia de teste não publica no painel.',
    precios: 'Preços do NB Capital',
    preciosActivos: (n: number, moneda: string) =>
      n === 1
        ? `1 preço por quilo em ${moneda} disponível para a lista de compras.`
        : `${n} preços por quilo em ${moneda} disponíveis para a lista de compras.`,
    preciosSinKilo:
      'O NB Capital publica preços, mas nenhum por quilo: a lista de compras só pode usar preços por quilo.',
    preciosAusentes:
      'O NB Capital não publica preços neste computador. Você pode ativá-lo em NB Capital → Ajustes → NB Hub; enquanto isso, a lista usa os preços que você anotar.',
    cifrada: 'Cópias criptografadas .nbbackup',
    cifradaDescripcion:
      'Além da cópia automática, o NB SelfCare pode salvar uma cópia criptografada com sua Chave Soberana, a mesma do NB Hub, na pasta que você escolher. Ela segue a mesma frequência e as 5 mais recentes são mantidas.',
    llaveLista:
      'A chave de cópias do NB SelfCare, derivada da sua Chave Soberana, está no chaveiro do sistema.',
    llaveAusente:
      'Cole a chave de cópias que o NB Hub lhe dá ou, se não a tiver à mão, digite as 12 ou 24 palavras da sua Chave Soberana. A frase não é guardada: só a chave derivada para o NB SelfCare, no chaveiro do sistema.',
    frase: 'Chave Soberana',
    desdeHub: 'Pedir a chave ao NB Hub',
    desdeHubFallo:
      'O NB Hub não entregou a chave. Vincule o NB SelfCare no NB Hub e desbloqueie sua Chave Soberana, ou digite-a abaixo como alternativa.',
    desdeHubAyuda: 'Com o NB SelfCare vinculado, o NB Hub entrega a chave de cópias sozinho.',
    guardarLlave: 'Guardar a chave',
    olvidarLlave: 'Esquecer a chave',
    olvidarAviso:
      'O NB Hub continua abrindo as cópias criptografadas existentes com a sua Chave Soberana.',
    llaveInvalida: 'Não é uma Chave Soberana nem uma chave de cópias do NB Hub válida.',
    sinLlavero: 'Este computador não tem chaveiro do sistema: não é possível guardar a chave.',
    carpeta: (nombre: string) => `Pasta: ${nombre}`,
    sinCarpeta: 'Você ainda não escolheu uma pasta.',
    elegirCarpeta: 'Escolher pasta',
    tituloCarpeta: 'Pasta para as cópias criptografadas',
    quitarCarpeta: 'Deixar de usar esta pasta',
    ultima: (fecha: string) => `Última cópia criptografada: ${fecha}.`,
    hacerAhora: 'Fazer uma cópia criptografada agora',
    hecha: 'Cópia criptografada salva.',
    faltaAlgo: 'Escolha uma pasta e guarde sua chave para fazer cópias criptografadas.',
    fallo: 'Não foi possível concluir a ação.'
  },
  espacios: {
    diario: 'Diário',
    diaAnterior: 'Dia anterior',
    diaSiguiente: 'Dia seguinte',
    anadirA: (momento: string) => `Adicionar a ${momento}`,
    anadiendoA: (momento: string) => `O que escolher é registrado em ${momento}.`,
    volverAlDiario: 'Voltar ao diário',
    hidratacion: 'Hidratação',
    micronutrientes: 'Micronutrientes',
    masMl: (ml: number) => `+${ml} ml`,
    verNutricion: 'Ver a nutrição completa',
    resultadosDe: (consulta: string) => `Resultados de “${consulta}”`,
    buscarEnLinea: 'Buscar também no catálogo aberto de alimentos',
    buscarEnLineaAyuda:
      'Só o que você digitou é enviado; os produtos ficam salvos neste computador.',
    enLinea: 'On-line',
    escribeArriba:
      'Digite na barra superior para buscar no catálogo. Abaixo, seus favoritos e o mais recente.',
    otrasFormas: 'Outras formas de registrar',
    filtros: 'Filtros',
    limpiarFiltros: 'Limpar filtros',
    ordenarPorCasa: 'Primeiro o que posso preparar com o que tenho',
    categoria: 'Categoria',
    pasos: 'Passos',
    producto: 'Produto',
    cantidad: 'Quantidade',
    coste: 'Custo',
    bloquesComposicion: { masa: 'Massa', grasa: 'Gordura', metabolismo: 'Metabolismo' },
    cambio30: (kg: string) => `${kg} kg em 30 dias`,
    empezoHace: (minutos: number) =>
      `Começou há ${Math.floor(minutos / 60)} h ${minutos % 60} min.`,
    rutinaVaciaSub: 'Adicione exercícios do catálogo central com um só clique.',
    buscaArriba: 'Busque na barra superior ou toque num músculo do mapa para filtrar.',
    anadirEjercicio: (nombre: string) => `Adicionar ${nombre} ao dia escolhido`,
    tocaMusculo: 'Toque num músculo para filtrar o catálogo; toque de novo para limpar o filtro.',
    empuje: 'Empurrar',
    tiron: 'Puxar',
    diasConDatos: 'Dias com dados',
    diarioPersonal: 'Diário',
    planYCompra: 'Plano e compras',
    pesoYMedidas: 'Peso e medidas',
    cuidadosDiarios: 'Cuidados diários',
    carpetaYBienestar: 'Pasta de saúde e bem-estar',
    patrones: 'Padrões e simuladores',
    tendencias: 'Tendências e histórico',
    guia: 'Guia do corpo e comida',
    fasesDelAyuno: 'Fases metabólicas',
    faseActual: 'Fase atual',
    sinCambiosReceta: 'Escolha uma receita da grade para ver seus ingredientes e passos.',
    tocaParaRegistrar: 'Toque em qualquer forma abaixo para registrar na hora.',
    verMasDias: 'Período',
    diasCount: (n: number) => `${n} d`,
    sinResultadosMomento: 'Nada registrado neste momento.',
    panelCocina: 'Detalhe e cozinha',
    cerrarPanel: 'Fechar painel'
  }
};
