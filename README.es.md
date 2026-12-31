# NB SelfCare

<p align="center">
  <img src="docs/assets/branding/NB_SelfCare.svg" alt="NB SelfCare" width="112" height="112">
</p>

<p align="center">
  <strong>Tu salud, tu semana y tus hábitos en un solo lugar. En tus equipos, y en ningún otro sitio.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>Español</strong>
</p>

---

## En pocas palabras

NB SelfCare es una aplicación de escritorio libre y de código abierto para el autocuidado diario: alimentación,
medidas del cuerpo, hábitos, tratamientos, ayuno y pausas guiadas. El teléfono registra el día con NB SelfCare Mobile;
el escritorio reúne los dos equipos por tu red local y te da espacio para mirar atrás: tu semana frente a la anterior,
tendencias de meses, patrones entre hábitos y un historial que puedes corregir. Funciona **sin conexión**, **sin
cuenta**, y **no envía nada** a ningún sitio salvo que enciendas un servicio concreto. Forma parte de la suite NB
Digital.

## Funciones

| Área | Qué tienes |
|---|---|
| **Hoy** | Disposición del día con desglose de sueño/pulso/actividad, anillo de energía con barras de macros, acciones rápidas, línea temporal de hoy y registro rápido con Ctrl + K |
| **Nutrición** | Cuatro pestañas integradas: diario de comidas, nutrientes y menú sugerido (con lector en lenguaje natural y código de barras bajo consentimiento), Cocina paso a paso con temporizadores y despensa, y Plan semanal con lista de compra |
| **Cuerpo** | Peso con gráfica interactiva frente a meta, composición corporal, cinta métrica, bloques de actividad, estudio semanal de rutinas con mapa anatómico de empuje/tirón y cronómetro/fases de ayuno |
| **Experiencias** | Movimiento guiado con una figura animada para tus rutinas y pausas, una sala de calma con respiración y sonido sintetizado, Tu año, y Libre, contadores para dejar hábitos sin culpa |
| **Cuidado** | Cuidados diarios (tratamientos y tomas nunca premiadas, hábitos, pausas guiadas, descanso visual 20-20-20, signos vitales, escala digestiva y contadores para dejar hábitos) y Carpeta médica y bienestar (análisis, preguntas y hoja PDF) |
| **Análisis** | Patrones y simuladores (hallazgos cotidianos, curva de cafeína, simulador y resumen de vida en PDF), Tendencias e historial (comparativa semanal, series a 180 días, historial y diario) y Guía del cuerpo y comida |
| **Perfil** | Identidad con foto editable, objetivos, salud y dispositivos, macros manuales, ciclo opcional, plan de referencia e Importador de historial (XML/CSV/JSON sin duplicados) |
| **Dispositivos** | Sincronización en vivo con NB SelfCare Mobile por la red local: vinculación con QR, certificado fijado, revisión de cambios simultáneos y comprobación del cortafuegos en Ajustes > Permisos |
| **Suite NB Digital** | Con NB Hub: tablero con las metas y la racha del día, búsqueda Spotlight, Agenda de Vida y copias cifradas `.nbbackup` con la Llave Soberana. Puentes opcionales, apagados de fábrica, con NB Capital, NB Sound y NB Books (entre ellos el hábito «Leer» con tu lectura del día) |
| **Interfaz** | Español, inglés y portugués, con cambio al momento; los 100 temas de la suite con Modo Papel, tres lenguajes de diseño (Tonal, Suave y Nítido), cinco tipografías y escala de la interfaz |

Las fórmulas y rangos de salud son estimaciones de autocuidado, no diagnósticos ni prescripciones.

## Garantías de privacidad

Las aplica el código y las comprueban pruebas automáticas, no las promesas. La declaración completa está en
[PRIVACY.md](PRIVACY.md).

* **Cero telemetría.** Sin analítica, sin informes de fallos y sin seguimiento de uso. Los registros se quedan en tu
  disco y nunca contienen nombres, rutas, textos del diario ni tratamientos.
* **Una sola puerta de red.** Toda conexión saliente pasa por un único módulo con interruptor general y
  consentimiento por servicio; cualquier cliente de red fuera de él hace fallar las comprobaciones.
* **Solo tus equipos.** El enlace con el teléfono no sale de tu red local y va cifrado con certificado fijado. Sin
  nube y sin cuenta.
* **Tus secretos en tu llavero.** La identidad del enlace y los teléfonos vinculados viven en el llavero del sistema.

## Capturas y video

[![NB SelfCare en menos de un minuto](docs/assets/screenshots/es/demo-poster.webp)](docs/assets/video/nb-selfcare-demo-es.mp4)

*Un recorrido corto grabado de la aplicación real ([MP4](docs/assets/video/nb-selfcare-demo-es.mp4)).*

| Hoy | Comida | Cuerpo |
|---|---|---|
| ![Hoy: disposición, energía, el teléfono y la semana](docs/assets/screenshots/es/today.webp) | ![Comida: totales, registros y nutrientes](docs/assets/screenshots/es/food.webp) | ![Cuerpo: peso, tendencia y actividad](docs/assets/screenshots/es/body.webp) |

| Cuidado | Ayuno | Cocina |
|---|---|---|
| ![Cuidado: pausas, tratamientos y hábitos](docs/assets/screenshots/es/care.webp) | ![Ayuno: duración e historial](docs/assets/screenshots/es/fasting.webp) | ![Cocina: recetas por momento del día y proteína](docs/assets/screenshots/es/kitchen.webp) |

| Semana y compra | Rutinas | ¿Por qué me siento así? |
|---|---|---|
| ![Plan semanal y lista de la compra](docs/assets/screenshots/es/week.webp) | ![Constructor de rutinas con equilibrio corporal](docs/assets/screenshots/es/routines.webp) | ![Patrones, curva de cafeína y estimador](docs/assets/screenshots/es/why.webp) |

| Carpeta médica | Aprender | Perfil |
|---|---|---|
| ![Analíticas y preguntas para la próxima consulta](docs/assets/screenshots/es/medical-folder.webp) | ![Postura y ejercicios de inicio](docs/assets/screenshots/es/learn.webp) | ![Perfil: foto, nombre, semana y tendencias](docs/assets/screenshots/es/profile.webp) |

| Movimiento guiado | Sala de calma | Tu año |
|---|---|---|
| ![Una figura enseña cada ejercicio de la rutina](docs/assets/screenshots/es/session.webp) | ![Sala de calma: respiración sobre un paisaje dibujado](docs/assets/screenshots/es/calm.webp) | ![Tu año: cada día con algo para ti](docs/assets/screenshots/es/year.webp) |

| Libre | Movimiento | Ajustes |
|---|---|---|
| ![Libre: un contador con sus hitos](docs/assets/screenshots/es/free.webp) | ![Movimiento: rutinas y pausas cortas](docs/assets/screenshots/es/movement.webp) | ![Ajustes: apariencia, idioma y temas](docs/assets/screenshots/es/settings.webp) |

Los nombres y registros de estas imágenes se generaron para la demostración; no son de nadie.

## Instalación

Descarga el paquete de tu sistema desde la [página de publicaciones](https://github.com/nb-digital-hq/nb-selfcare/releases)
y verifícalo con `SHA256SUMS` y su firma Ed25519 `SHA256SUMS.sig` ([cómo](docs/developer/releases.md#verificar-una-descarga)).
Los detalles por sistema están en [instalación](docs/user/installation.md).

Linux es la plataforma verificada. Windows y macOS se publican **sin haberse probado en un equipo real**. No llevan
firma de Microsoft ni de Apple: Windows muestra el aviso de SmartScreen y macOS pide autorizar la aplicación la
primera vez. Los informes desde esas plataformas son bienvenidos.

Para compilarlo: [puesta en marcha](docs/developer/setup.md).

## Documentación

| Si quieres... | Lee |
|---|---|
| Usar la aplicación | [Guía de uso](docs/user/README.md) |
| Entender cómo está hecha | [Arquitectura](docs/architecture/README.md) |
| Saber por qué está hecha así | [ADR](docs/adr/README.md) |
| Evaluarla para una institución | [Instituciones](docs/institution/README.md) |
| Contribuir | [CONTRIBUTING.md](CONTRIBUTING.md) y la [guía de desarrollo](docs/developer/README.md) |
| Trabajar en ella con un agente de IA | [AGENTS.md](AGENTS.md) |

## Licencia

NB SelfCare se publica bajo la licencia Apache 2.0. Ver [LICENSE](LICENSE), [NOTICE](NOTICE) y
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). "NB", "NB Digital" y "NB SelfCare" son marcas de NB Digital
([marcas](docs/legal/trademark.md)).
