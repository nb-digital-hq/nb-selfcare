# Arquitectura de información

> **Estado:** Aceptado.

## Contexto

La distribución debe sentirse parte de la suite, permitir encontrar cada registro y aprovechar la pantalla grande sin
sobrecargar la barra lateral.

## Decisión

La barra lateral agrupa los destinos en tres secciones, con Perfil y Ajustes al pie:

| Sección | Destinos |
|---|---|
| Tu día | Hoy, Comida, Cuerpo, Cuidado, Ayuno |
| Planifica | Cocina, Semana y compra, Rutinas |
| Entiende | ¿Por qué me siento así?, Carpeta médica, Aprender |

Ajustes queda al pie; Perfil es el botón redondo de la barra superior. Importar historial se abre desde Causa y
efecto y desde Ajustes → Copias: así la barra lateral cabe sin desplazarse. El logotipo es estático y no navega. Diario y sueño se integran en Hoy; la nutrición ampliada en Comida; la
composición corporal en Cuerpo; el registro digestivo y «Libre» en Cuidado; las fases y el protocolo semanal en Ayuno.
Copias, avisos, red, NB Hub y atajos viven en Ajustes. El compañero con monedas del teléfono no tiene vista en el
escritorio: sus tablas se conservan para la sincronización y las copias.

## Alternativas descartadas

Se descartan modos experto/simple, vistas de diagnóstico, destinos sueltos sin grupo y un destino para el compañero
con monedas, cuyo lugar natural es el teléfono.

## Consecuencias

Cada vista nueva llega por importación diferida para respetar el presupuesto de arranque. Añadir un destino exige
revisar esta tabla.
