# Ajustes y copias

> **Estado:** Aplicable.

Ajustes tiene un índice a la izquierda y la sección abierta a la derecha; cada columna se desplaza por su cuenta
y la sección elegida se recuerda. **Apariencia** reúne en una sola tarjeta el idioma, el estilo de la interfaz,
los temas por grupo, la tipografía y el tamaño; los cambios se aplican al momento. Los avisos tienen jornada, días e
intervalos configurables; el inicio con el sistema es opcional. La red tiene un interruptor general y permisos
por servicio.

Exportar crea una copia SQLite sin cifrar. Importar inspecciona la copia antes de confirmarla. Restaurar sustituye
el historial y crea un respaldo previo; no combina dos bases. Guardar una copia en un destino compartido puede
exponer sus datos. Las actualizaciones requieren consentimiento y un artefacto oficial firmado disponible.

**NB Hub** explica qué puede hacer NB Hub con esta copia y muestra los permisos recordados, con la opción de
revocarlos o de volver a aceptar solicitudes. **Atajos y controles** lista los atajos de teclado.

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

Si el mismo registro cambió en los dos equipos, aparece en **Cambios por revisar** con los datos que difieren;
elige qué versión conservar. **Desvincular** retira la autorización del teléfono y conserva los datos ya recibidos.
