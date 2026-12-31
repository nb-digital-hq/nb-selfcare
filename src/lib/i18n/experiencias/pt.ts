import type { Forma } from '../forma';
import type { TextosExperiencias } from './es';

export const ptExperiencias: Forma<TextosExperiencias> = {
  perfil: {
    tu: 'Você',
    peso: 'Peso',
    objetivo: (n: string) => `Meta: ${n} kg`,
    movimiento: 'Movimento este ano',
    sueno: 'Meta de sono',
    metas: 'Suas metas de hoje',
    usas: 'O que você usa',
    usasSub: 'Ative só o que ajuda você. Desativar esconde; não apaga nada.',
    ver: 'Ver seu ano',
    edades: (n: number) => `${n} anos`,
    desc: {
      cicloActivo: 'Fases, próxima data e metas que se adaptam.',
      ayunoActivo: 'Janela de jejum e suas etapas.',
      treatments: 'Doses, lembretes e estoque.',
      pelvic_floor: 'Exercícios guiados por níveis.',
      active_breaks: 'Avisos para levantar e alongar.',
      symptoms: 'Como você se sente e quando acontece.',
      checkups: 'Seus exames, para não esquecer.',
      habits: 'Pequenas coisas que você quer repetir.',
      substances: 'Cafeína, álcool e outros consumos.',
      quit: 'Contadores do que você está deixando.'
    }
  },
  plantillas: {
    listas: 'Prontos para começar',
    listasSub: 'Adicione um e mude como quiser.',
    anadir: 'Adicionar aos seus',
    anadida: (n: string) => `“${n}” já está nos seus treinos.`,
    empezar: 'Começar',
    n: {
      primeros: { titulo: 'Primeiros passos', texto: 'Corpo inteiro, sem equipamento.' },
      mancuernas: { titulo: 'Força com halteres', texto: 'Três dias com um par de halteres.' },
      movilidad: { titulo: 'Mobilidade suave', texto: 'Alongamentos para soltar as costas.' },
      activar: { titulo: 'Dez minutos e pronto', texto: 'Curto e animado, de segunda a sexta.' }
    }
  },
  bienvenida: {
    titulo: 'Um espaço para se cuidar',
    sub: 'Coma, mexa-se, descanse e respire no seu ritmo. Sem contas e sem culpa.',
    a: { titulo: 'Registre em segundos', texto: 'Escreva “dois ovos e um café” e fica anotado.' },
    b: {
      titulo: 'Mexa-se e respire',
      texto: 'Treinos com uma figura que guia você e uma sala de calma.'
    },
    c: { titulo: 'Só seu', texto: 'Seus dados ficam neste computador.' },
    empezar: 'Começar',
    traer: 'Já uso o NB SelfCare'
  },
  guia: {
    ver: (n: string) => `Ver como se faz ${n}`
  },
  sesion: {
    hoy: (n: number) => `Hoje você já fez ${n} min.`,
    pausar: 'Pausar',
    seguir: 'Continuar',
    terminar: 'Terminar',
    hecho: 'Feito!',
    restantes: (time: string) => `${time} restantes`,
    pasoDe: (current: number, total: number) => `${current} de ${total}`,
    luego: (move: string) => `Depois: ${move}`,
    empezar: 'Começar',
    otraVez: 'De novo',
    volver: 'Voltar',
    guardada: 'Fica anotado no seu dia.',
    corta: 'Foi curta demais para anotar, mas conta para você.',
    minutos: (n: string) => `${n} min`,
    segundos: (n: string) => `${n} s`,
    prepararse: 'Prepare-se'
  },
  respiracion: {
    inhale: 'Inspire',
    holdIn: 'Segure',
    exhale: 'Expire',
    holdOut: 'Pausa',
    de: (cycle: number, total: number) => `Respiração ${cycle} de ${total}`,
    resumen: (cycles: number, time: string) => `${cycles} respirações · ${time}`,
    patrones: {
      box: {
        nombre: 'Caixa',
        pista: 'Calma e foco: quatro tempos iguais.'
      },
      triangle: {
        nombre: 'Triângulo',
        pista: 'A mais simples, para começar.'
      },
      relax: {
        nombre: 'Relaxante',
        pista: 'Expiração longa, ideal antes de dormir.'
      },
      coherence: {
        nombre: 'Coerência',
        pista: 'Seis respirações por minuto, sem pausas.'
      }
    }
  },
  calma: {
    empezar: 'Começar a respirar',
    sinSonido: 'Este computador não conseguiu tocar o som. A sessão continua em silêncio.',
    titulo: 'Sala de calma',
    sub: 'Uma paisagem que se abre e se fecha com a sua respiração.',
    ritmo: 'Ritmo',
    duracion: 'Duração',
    paisaje: 'Paisagem',
    sonido: 'Som',
    volumen: 'Volume',
    paisajes: {
      mar: 'Mar',
      bosque: 'Floresta',
      noche: 'Noite',
      montana: 'Montanha'
    },
    sonidos: {
      ninguno: 'Silêncio',
      olas: 'Ondas',
      lluvia: 'Chuva',
      viento: 'Vento'
    },
    nota: 'Respire à vontade. Se sentir tontura, volte à sua respiração normal.',
    local: 'O som é gerado no seu computador.'
  },
  movimiento: {
    comoFue: 'Como foi? Fica guardado como treino.',
    anotar: 'Salvar treino',
    sinAnotar: 'Sair sem salvar',
    dia: 'Dia',
    ejercicios: (n: number) => (n === 1 ? '1 exercício' : `${n} exercícios`),
    aprox: (min: number) => `cerca de ${min} min`,
    editar: 'Editar em Corpo',
    titulo: 'Movimento',
    sub: 'Siga a figura, no seu ritmo e sem dor.',
    pausas: 'Pausas curtas',
    tusRutinas: 'Seus treinos',
    sinRutinas: 'Você ainda não tem treinos. Crie um em Corpo e siga-o aqui passo a passo.',
    crear: 'Criar um treino',
    empezarRutina: 'Começar treino',
    movimientos: (n: number) => (n === 1 ? '1 movimento' : `${n} movimentos`),
    descanso: 'Descanse',
    serie: (a: number, b: number) => `Série ${a} de ${b}`,
    repeticiones: (n: number) => (n === 1 ? '1 repetição' : `${n} repetições`),
    siguiente: 'Próximo',
    anterior: 'Anterior',
    listo: 'Feita',
    seguridad: 'Se um movimento doer, pule.'
  },
  rutinas: {
    neck_shoulders: 'Pescoço e ombros',
    back: 'Costas',
    wrists: 'Punhos e mãos',
    hips_legs: 'Quadris e pernas',
    eyes: 'Descanso visual'
  },
  movimientos: {
    neckTiltRight: 'Incline a cabeça para a direita, orelha em direção ao ombro',
    neckTiltLeft: 'Agora para a esquerda, sem levantar o ombro',
    lookRight: 'Gire a cabeça para a direita, devagar',
    lookLeft: 'Gire a cabeça para a esquerda',
    shoulderShrug: 'Suba os ombros em direção às orelhas e solte',
    shoulderRolls: 'Gire os ombros para trás em círculos',
    armsOverhead: 'Estique os braços acima da cabeça',
    sideBendRight: 'Incline-se para a direita com o braço esquerdo para cima',
    sideBendLeft: 'Incline-se para a esquerda com o braço direito para cima',
    chestOpener: 'Abra o peito levando os braços para trás',
    twistRight: 'Sentado, gire o tronco para a direita',
    twistLeft: 'Agora gire o tronco para a esquerda',
    wristExtensionRight: 'Braço direito à frente: com a outra mão leve os dedos para trás',
    wristExtensionLeft: 'Agora com o braço esquerdo',
    wristFlexionRight: 'Braço direito à frente: dobre o punho para baixo',
    wristFlexionLeft: 'Agora o punho esquerdo',
    fistOpen: 'Feche as mãos e abra bem os dedos, várias vezes',
    shakeHands: 'Sacuda as mãos, soltas',
    marchInPlace: 'Marche no lugar subindo os joelhos',
    quadStretchRight: 'Segure o pé direito por trás e aproxime do glúteo',
    quadStretchLeft: 'Agora o pé esquerdo; apoie-se se precisar',
    calfRaises: 'Fique na ponta dos pés e desça devagar',
    hipCircles: 'Mãos na cintura: círculos com o quadril',
    lookFar: 'Olhe para algo a seis metros ou mais (uma janela é ideal)',
    slowBlinks: 'Pisque devagar e por completo',
    palming: 'Esfregue as mãos e cubra os olhos sem pressionar',
    eyeFigureEight: 'Desenhe um oito grande com o olhar'
  },
  pelvico: {
    titulo: 'Assoalho pélvico',
    nivel: (level: number) => `Nível ${level}`,
    soloRelajar: 'Só relaxar',
    pista:
      'Como se segurasse o xixi e um gás ao mesmo tempo, sem apertar glúteos nem abdômen. Respire normalmente.',
    subir: (count: number, level: number, next: number) =>
      `Você fez ${count} sessões no nível ${level}. Vamos tentar o ${next}?`,
    indicaciones: {
      squeeze: 'Contraia e suba',
      release: 'Solte totalmente',
      quickSqueeze: 'Contraia!',
      quickRelease: 'Solte',
      lengthenInhale: 'Inspire e deixe descer',
      lengthenExhale: 'Expire sem apertar',
      rest: 'Descanse'
    }
  },
  anio: {
    titulo: 'Seu ano de cuidado',
    sub: 'Cada dia em que você fez algo por si. Os outros simplesmente não estão aqui.',
    anterior: 'Ano anterior',
    siguiente: 'Próximo ano',
    todo: 'Tudo',
    clases: {
      comida: 'Comida',
      agua: 'Água',
      movimiento: 'Movimento',
      calma: 'Calma',
      habitos: 'Hábitos',
      diario: 'Diário',
      sueno: 'Sono',
      peso: 'Peso'
    },
    dias: (n: number) => (n === 1 ? '1 dia' : `${n} dias`),
    diasConAlgo: (n: number) =>
      n === 1 ? '1 dia com algo para você' : `${n} dias com algo para você`,
    sinNada: 'Sem registros',
    vacioTitulo: 'Seu ano começa quando você quiser',
    vacio: 'O que você registrar vai aparecer aqui, dia a dia.',
    guardarImagen: 'Salvar imagem',
    guardada: 'Imagem salva.',
    privada:
      'A imagem leva só os dias e os totais: nem seu nome, nem seu peso, nem seus tratamentos.',
    menos: 'Uma coisa',
    mas: 'Várias',
    totales: {
      veces: (n: number, texto: string) => (n === 1 ? '1 registro' : `${texto} registros`),
      litros: (n: string) => `${n} L`,
      horas: (n: string) => `${n} h`,
      minutos: (n: string) => `${n} min`
    }
  },
  libre: {
    cita: (s: string) => `“${s}”`,
    recuerda: 'Lembre por que você começou',
    empiezaDeNuevo: 'Começar de novo',
    archivado: 'Arquivado: o que você conquistou continua guardado.',
    alcanzado: 'Alcançado',
    faltan: (span: string) => `em ${span}`,
    contadores: 'Seus contadores',
    fecha: 'Data de início',
    titulo: 'Livre',
    sub: 'Hábitos que você está deixando',
    vacioTitulo: 'Comece hoje, no seu ritmo',
    vacio:
      'Escolha um hábito da lista ou escreva o seu. Você verá quanto tempo já passou, o que seu corpo recupera, o dinheiro que economiza e cada marco que supera.',
    nuevo: 'Novo contador',
    editar: 'Editar contador',
    que: 'O que você quer deixar?',
    nombrePropio: 'Nome do hábito',
    nombreEjemplo: 'Ex.: comer à noite, comprar por impulso…',
    desde: 'Desde quando?',
    unidades: {
      tobacco: 'Cigarros por dia',
      vape: 'Vezes por dia que você vaporizava',
      alcohol: 'Doses por dia (média)',
      porciones: 'Porções por dia',
      soda: 'Copos ou latas por dia',
      caffeine: 'Xícaras ou bebidas por dia',
      veces: 'Vezes por dia'
    },
    minutosAlDia: 'Minutos por dia que você dedicava',
    costeAlDia: 'Quanto você gastava por dia',
    opcional: 'Opcional: para ver quanto você economiza',
    porque: 'Seu porquê',
    porqueEjemplo: 'Ex.: quero respirar melhor e brincar com meus filhos',
    alcohol:
      'Se você bebe muito todos os dias, parar de repente pode ser perigoso (tremores, convulsões). Fale antes com um profissional de saúde: há acompanhamento que torna isso seguro.',
    dias: (days: number) => (days === 1 ? 'dia' : 'dias'),
    proximo: (span: string, left: string) => `Próximo marco: ${span} · faltam ${left}`,
    todos: 'Você superou todos os marcos! Cada dia continua somando.',
    rachaDesde: (date: string) => `Sequência desde ${date}`,
    tengoGanas: 'Estou com vontade',
    ganado: 'O que você já ganhou',
    dinero: 'Dinheiro economizado',
    evitado: 'Que você evitou',
    tiempo: 'Tempo recuperado',
    mejor: 'Melhor sequência',
    total: 'Tempo livre no total',
    ganas: 'Vontades superadas',
    evitados: {
      tobacco: (count: string) => `${count} cigarros`,
      alcohol: (count: string) => `${count} doses`,
      soda: (count: string) => `${count} copos`,
      caffeine: (count: string) => `${count} xícaras`,
      porciones: (count: string) => `${count} porções`,
      veces: (count: string) => `${count} vezes`
    },
    cuerpo: 'O que seu corpo recupera',
    cuerpoSub: 'Segundo fontes de saúde pública. Cada corpo tem seu ritmo.',
    hitos: 'Marcos',
    hitosSub: (reached: number, total: number) =>
      `${reached} de ${total} alcançados nesta sequência`,
    hito: (span: string) => `${span} livre!`,
    fuentes:
      'Fontes: OMS, CDC, NHS, Sociedade Americana do Câncer e estudos clínicos. É informação geral, não um conselho médico.',
    reiniciarCuerpo:
      'Um tropeço não apaga o que você conquistou: o tempo que já passou soma ao seu total e sua melhor sequência continua sendo sua. Amanhã é um bom dia para continuar.',
    lapso: {
      minutos: (n: number) => `${n} min`,
      horas: (n: number) => `${n} h`,
      dias: (n: number) => (n === 1 ? '1 dia' : `${n} dias`),
      semanas: (n: number) => (n === 1 ? '1 semana' : `${n} semanas`),
      meses: (n: number) => (n === 1 ? '1 mês' : `${n} meses`),
      anios: (n: number) => (n === 1 ? '1 ano' : `${n} anos`)
    },
    corto: {
      diasHoras: (days: number, hours: number) => `${days} d ${hours} h`,
      horasMinutos: (hours: number, minutes: number) => `${hours} h ${minutes} min`,
      minutos: (minutes: number) => `${minutes} min`
    },
    ola: {
      titulo: 'Surfe a onda',
      cuerpo:
        'A vontade é como uma onda: sobe, chega ao ponto mais alto e desce em poucos minutos. Você não precisa brigar com ela, só deixá-la passar.',
      paso: 'A onda passou',
      consejo: (name: string) =>
        `Beba um copo de água, mexa-se ou mude de lugar: alguns minutos sem ${name} e a vontade diminui sozinha.`,
      superado: 'A onda passou: superei',
      gracias: 'Você conseguiu! Cada onda que passa enfraquece a próxima.'
    },
    beneficios: {
      tobacco_20m: 'Seus batimentos e sua pressão arterial começam a baixar.',
      tobacco_12h: 'O monóxido de carbono no seu sangue volta a níveis normais.',
      tobacco_2d: 'As terminações nervosas se recuperam: olfato e paladar melhoram.',
      tobacco_3d:
        'A nicotina já saiu do seu corpo. A vontade costuma ser mais forte nestes dias e a partir daqui começa a ceder.',
      tobacco_2w:
        'A circulação e a função pulmonar melhoram: caminhar e subir escadas fica mais fácil.',
      tobacco_1m:
        'A tosse e a falta de ar diminuem (entre 1 e 9 meses); os cílios dos pulmões se reparam.',
      tobacco_1y: 'Seu risco extra de doença coronariana é a metade do de uma pessoa que fuma.',
      tobacco_5y: 'O risco de AVC pode se igualar ao de quem nunca fumou (entre 5 e 15 anos).',
      tobacco_10y:
        'O risco de morrer de câncer de pulmão é cerca da metade do que seria se você continuasse fumando.',
      vape_20m: 'Seus batimentos e sua pressão arterial começam a baixar.',
      vape_3d:
        'A nicotina já saiu do seu corpo. A abstinência chega ao auge e a partir daqui diminui.',
      vape_2w: 'Você respira melhor e a circulação melhora.',
      vape_4w: 'A maioria dos sintomas de abstinência da nicotina já passou (2 a 4 semanas).',
      vape_3m: 'A vontade aparece muito menos e seus pulmões continuam se recuperando.',
      alcohol_1d: 'Seu corpo terminou de eliminar o álcool e sua hidratação melhora.',
      alcohol_3d:
        'O mais difícil costuma passar entre o dia 1 e o 3; a partir daqui, menos ansiedade e irritabilidade.',
      alcohol_1w:
        'Você dorme mais profundamente: o sono REM se recupera e você acorda mais descansado.',
      alcohol_2w:
        'Menos azia e melhor digestão, e você já deixou para trás muitas calorias vazias.',
      alcohol_1m:
        'A gordura do fígado pode diminuir, e a pressão arterial e a sensibilidade à insulina melhoram.',
      alcohol_3m:
        'Se o dano era leve, as enzimas do fígado costumam voltar ao normal. Mais energia e melhor humor.',
      alcohol_1y:
        'Diminuem seus riscos de hipertensão, de doença hepática e de vários tipos de câncer.',
      sugar_3d: 'A vontade de doce costuma chegar ao auge e depois começa a ceder.',
      sugar_2w: 'Sua energia fica mais estável: menos quedas depois de comer.',
      sugar_1m: 'Seu paladar se adapta: as frutas e o natural começam a parecer mais doces.',
      sugar_3m: 'O muito doce parece mais intenso e a vontade aparece bem menos.',
      caffeine_1d:
        'A abstinência começa entre 12 e 24 h: uma dor de cabeça leve é normal e passageira. Beba água.',
      caffeine_2d: 'Os sintomas costumam chegar ao auge entre 20 e 51 h; a partir daqui, melhoram.',
      caffeine_9d: 'A abstinência termina em 2 a 9 dias: sua energia já não depende de uma xícara.',
      caffeine_2w: 'Você adormece com mais facilidade e o sono fica mais profundo.',
      screen_1d: 'Você recuperou o tempo que antes escorria rolando a tela.',
      screen_1w:
        'Muitas pessoas notam que dormem melhor e comparam menos a própria vida com a dos outros.',
      screen_3w:
        'Limitar as redes por 3 semanas reduziu a solidão e o desânimo em um estudo controlado.',
      gambling_1d: 'Um dia inteiro em que seu dinheiro ficou com você.',
      gambling_1w: 'O impulso de “recuperar o que perdeu” começa a perder força.',
      gambling_1m: 'Você dorme melhor e a ansiedade pelos resultados diminui.',
      gambling_3m: 'A vontade aparece cada vez menos e suas finanças respiram.',
      cannabis_2d:
        'Podem aparecer irritabilidade, pouco apetite e sono ruim: é abstinência e é temporária.',
      cannabis_1w: 'O mais intenso costuma passar entre o dia 2 e o 6.',
      cannabis_2w: 'A maioria dos sintomas já cedeu e a mente está mais clara.',
      cannabis_4w:
        'Seus receptores canabinoides voltam ao nível normal (≈ 4 semanas). Os sonhos vívidos se acalmam.',
      nails_1w: 'A pele ao redor das unhas começa a cicatrizar.',
      nails_1m: 'As unhas crescem cerca de 3 mm por mês: a diferença já aparece.',
      nails_4m: 'Suas unhas se renovaram quase por completo.'
    }
  }
};
