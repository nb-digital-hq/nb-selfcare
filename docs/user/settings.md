# Ajustes y copias

> **Estado:** Aplicable.

Ajustes tiene un índice a la izquierda y la sección abierta a la derecha; cada columna se desplaza por su cuenta
y la sección elegida y su desplazamiento se recuerdan. **General**, la primera sección, decide si cerrar la ventana
deja NB SelfCare en la bandeja (para que los avisos sigan llegando) o la cierra del todo, y si se abre al iniciar
sesión. **Apariencia** reúne en una sola tarjeta el idioma, el estilo de la interfaz,
los temas por grupo, la tipografía y el tamaño; los cambios se aplican al momento. Los avisos tienen jornada, días e
intervalos configurables. La red tiene un interruptor general y permisos
por servicio.

Exportar crea una copia SQLite sin cifrar. Importar inspecciona la copia antes de confirmarla. Restaurar sustituye
el historial y crea un respaldo previo; no combina dos bases. Guardar una copia en un destino compartido puede
exponer sus datos. Las actualizaciones requieren consentimiento y un artefacto oficial firmado disponible.

**NB Hub** explica qué puede hacer NB Hub con esta copia y muestra los permisos recordados, con la opción de
revocarlos o de volver a aceptar solicitudes. Con un permiso recordado, **Copias** muestra «Gestionado en NB Hub»:
NB Hub protege las copias y NB SelfCare no ofrece un segundo mando para lo mismo. Sin NB Hub vinculado, todo funciona
de forma autónoma. **Atajos y controles** lista los atajos de teclado.

## NB Hub

Además del permiso de NB Hub sobre la frecuencia de las copias, esta sección muestra:

* **Tablero, búsqueda y agenda.** NB SelfCare publica en el tablero de NB Hub las metas del día, el anillo del día, los
  hábitos, la racha y el estado de las copias; responde a la búsqueda de toda la suite y añade los chequeos y el ayuno
  en curso a la Agenda de Vida. Nunca publica tratamientos, síntomas, diario ni medidas del cuerpo.
* **Módulos incluidos.** Qué módulos de NB Hub trae esta copia (copias cifradas sí; NB Mesh, modelos de IA,
  continuidad y control remoto no: los gestiona NB Hub).
* **Funciones con otras apps.** Todas apagadas de fábrica y solo disponibles si la otra app está instalada en el
  equipo; si no, el interruptor queda deshabilitado con la explicación, y si la app se desinstala la función se apaga sola. Precios de NB Capital en la lista de la compra, metas de ahorro de NB Capital (título, avance y fecha, sin montos), los minutos de música de NB Sound como hábito de relajación (10 minutos al día),
  costo de la compra semanal para el presupuesto de comida de NB Capital, rutinas y respiración para la música de NB
  Sound, temas de salud para las lecturas de NB Books y tomas de medicamentos en la agenda de NB Hub (sin nombre ni
  dosis).
* **Copias cifradas `.nbbackup`.** Con tu Llave Soberana (la de NB Hub) y una carpeta elegida, NB SelfCare guarda
  además una copia cifrada con la misma frecuencia que la copia automática y conserva las cinco últimas. La frase se
  guarda solo en el llavero del sistema.

## Permisos

Lo único que NB SelfCare necesita del sistema es que el cortafuegos deje llegar al teléfono vinculado por la red
local. **Permisos** lo comprueba al abrirse y cada pocos segundos mientras está a la vista, sin pedir nada. Si está
bloqueado, **Permitir** abre la ventana de administrador del sistema (`pkexec` en Linux, el control de cuentas en
Windows y el diálogo de administrador en macOS) y solo abre el puerto del enlace y el del anuncio en la red local. Al encender el enlace se hace la
misma comprobación y, si hace falta, se pide una vez; si se dice que no, el aviso queda en **Dispositivos** con su
botón. NB SelfCare no usa el micrófono, la cámara ni la ubicación.

## Dispositivos

**Dispositivos**, en la barra superior, vincula NB SelfCare Mobile para que lo que registras en el teléfono
aparezca aquí. Pulsa **Permitir la conexión con el teléfono**, después **Vincular un teléfono** y escanea el código desde el teléfono (Ajustes > Tu ordenador).
El código vale cinco minutos y un solo uso; si el teléfono no puede usar la cámara, **Usa el código en texto** lo
muestra para copiarlo en el teléfono. En un equipo nuevo, la pantalla de bienvenida ofrece vincular el teléfono en
lugar de crear un perfil: el perfil y los registros llegan desde él. La conexión queda dentro de tu red local, cifrada y con el certificado
de este equipo fijado; no hay nube ni cuentas. El teléfono se sincroniza al abrirse, cada pocos minutos en primer
plano y poco después de cada registro, siempre que este equipo tenga NB SelfCare abierto o en la bandeja.

Si el mismo registro cambió en los dos equipos, aparece en **Cambios por revisar**: cada dato que difiere se muestra como una tarjeta con su nombre traducido y los
valores de «Este equipo» y «Teléfono» lado a lado (fechas, horas, sí/no y cifras ya formateadas);
elige qué versión conservar. **Desvincular** retira la autorización del teléfono y conserva los datos ya recibidos.

## Ventana y primera ejecución

La ventana se abre con el tamaño, la posición, el maximizado y la pantalla completa de la última vez, siempre
encajada en los monitores conectados ahora. Cada vista recuerda hasta dónde se desplazó. La primera vez, un
asistente de cuatro pasos crea el perfil; al final permite traer los datos del teléfono o de una copia.
