# Convenciones de interfaz

> **Estado:** Aplicable.

La carcasa usa navegación lateral, cabecera y lienzo redondeado, como las apps de escritorio de la suite.
Los colores se consumen mediante tokens. Los campos tienen etiqueta, los botones nombre accesible y el foco
es visible. Ningún gesto de ratón debe ser el único camino a una acción.
En Material, el disparador de los selectores usa el mismo radio de cápsula que los botones de acción. El menú se ajusta
a los bordes de la ventana y recalcula su posición al desplazar o redimensionar el lienzo. Con el foco en el
disparador, las flechas abren la lista. Dentro del menú, las flechas, Inicio y Fin recorren las opciones.
Escape y la selección devuelven el foco al disparador.

Los formularios bloquean envíos duplicados, mantienen datos si falla la escritura y confirman operaciones
irreversibles. Una lectura fallida ofrece reintento; no debe aparentar una lista vacía válida. Las respuestas de
búsquedas antiguas no pueden reemplazar resultados recientes.

Las métricas estimadas se identifican como estimaciones. La medicación no ofrece monedas. El modo de papel y
la preferencia de movimiento reducido suprimen transiciones y sombras innecesarias.

## Distribución por tarea

La cabecera ofrece búsqueda contextual (alimentos, recetas o ejercicios según el espacio) y registro directo; la consulta vive en memoria y no entra en URL,
almacenamiento web ni registros. El lateral mantiene los cinco espacios principales (Hoy, Nutrición, Cuerpo, Salud y Análisis), con Perfil y Ajustes al pie. Hoy prioriza la
disposición del día y la energía con macros semánticos, además de métricas secundarias y acciones rápidas en cajones contextuales. Un dato de
salud ausente se presenta como ausente; los aportes de una puntuación no se rotulan como medidas físicas.

Nutrición, Cuerpo, Salud, Análisis y Perfil agrupan tareas con pestañas navegables por teclado. Ajustes usa navegación interna, con un índice horizontal desplazable en ancho compacto, y
muestras de los 24 temas, agrupadas en oscuros, claros y papel. Los lenguajes se muestran como Tonal, Suave y Nítido.
Actualizaciones se consulta en Acerca de. Los formularios conservan sus validaciones y
las escrituras confirmadas siguen siendo la fuente de estado. Los módulos de salud, copias y la representación
de las vistas de pantalla grande se cargan cuando se necesitan, con estado de carga, error canónico y reintento. El presupuesto de
arranque sigue siendo 250 KiB; el rediseño no amplía ese límite.

### Botones, diálogos y revisión del enlace

`Boton` conserva el elemento HTML y distingue las variantes primario, secundario, contorno, peligro y texto.
La acción ocupada conserva su contenido y tamaño, expone `aria-busy` y bloquea nuevos envíos.
Los controles que muestran solo un icono llevan un nombre accesible. Los cajones abren con foco
en el cierre o en el campo inicial del formulario. La confirmación enfoca Cancelar. El diálogo
nativo contiene el foco y lo devuelve al cerrar. El cajón entra animando `right` y respeta la
preferencia de movimiento reducido.

Dispositivos obtiene el estado y el contador de cambios por revisar al abrir. El detalle se
consulta al desplegar la revisión y se actualiza mientras está abierta. La carcasa actualiza
el resumen tras escrituras confirmadas, avisos de cambios del runtime y cambios de hora o fecha
al recuperar el foco. La apariencia se
recarga tras restaurar una copia.

### Consultas y registros diarios

Hoy muestra la disposición, el balance, las acciones rápidas y lo de hoy. El desglose de
disposición, la revisión del enlace y el historial del diario se abren cuando se solicitan. La
paginación acota las filas montadas y cada foto del diario se carga por separado.

Nutrición conserva el diario de comidas con balance, la vista ampliada de nutrientes, Cocina y Plan y compra. El catálogo abre frase,
código y alimento propio en cajones. La fecha identifica los datos del día. Cuerpo agrupa Peso y medidas (gráfica interactiva de tendencia frente a meta), Rutinas y Ayuno; el reloj de ayuno se actualiza durante una sesión visible y recupera la hora real al volver. Salud muestra Cuidados diarios (pendientes primero, pausas y digestión) y la Carpeta médica y bienestar.

### Cocina, Plan y compra y Rutinas

Cocina pagina el catálogo filtrado y ordenado por el runtime con los filtros principales visibles y panel lateral de despensa. El detalle conserva
la página y la posición de origen y distingue la escala de preparación de la ración registrada.

Plan y compra comparte la fecha entre la rejilla semanal y la lista por categorías con precio por kilo inline.
El selector de recetas abre un cajón con búsqueda y ocho opciones por página. Compra ordena
los pendientes primero.

Rutinas abre en Guardadas y el estudio de edición muestra días, bloques, catálogo en línea y mapa corporal de empuje/tirón simultáneamente sin tapar la rutina. Los cambios de
borrador y el cierre del editor invalidan las respuestas pendientes.

## Revisión y preparación

En Análisis, Patrones y simuladores presenta los hallazgos con el respaldo de días de cada grupo junto a la curva de cafeína y los simuladores; Tendencias e historial reúne resumen semanal, evolución, historial y diario; Guía del cuerpo y comida enlaza el mapa anatómico interactivo y los alimentos por grupo. Carpeta médica y bienestar presenta resultados con barras orientativas antes de las preguntas y la hoja para consulta. Importar historial en Perfil presenta los formatos antes de elegir el archivo y limpia el lote temporal si se abandona la revisión. Ajustes consulta avisos, autoinicio, red y versión en las secciones que los necesitan.


## Rejillas de escritorio y foto de perfil

Hoy coloca disposición y balance en la primera fila en ancho amplio, dedica una fila a las tres métricas y
empareja los accesos rápidos con los movimientos recientes. Los desgloses de disposición y balance
se reorganizan según el ancho de cada tarjeta. Cuidados conserva la altura natural de cada panel y
Peso y medidas empareja Composición con Pesajes y Entrenamiento con Hitos en ancho amplio.

Cocina y Plan y compra ajustan sus columnas al ancho útil del panel. Las tarjetas de recetas conservan
el ancho de su columna en las filas incompletas. El plan semanal pasa de una o dos columnas a dos
filas de cuatro y tres días, y finalmente a una fila de siete. En ancho amplio, el detalle de receta y
el resumen de costes acompañan el desplazamiento.

La foto de perfil se precarga al iniciar la interfaz y se conserva en memoria al navegar. El círculo
muestra la inicial hasta disponer de una foto. El avatar grande se reduce en memoria a un máximo de
256 píxeles por lado, conserva la proporción y se decodifica antes de sustituir la imagen visible.
