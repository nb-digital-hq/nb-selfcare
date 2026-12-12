# Arquitectura de información

> **Estado:** Aceptado.

## Contexto

La distribución debe sentirse parte de la suite, permitir encontrar cada registro y aprovechar la pantalla grande sin
sobrecargar la barra lateral.

## Decisión

La barra lateral reúne la aplicación en cinco espacios y dos secciones, con Perfil y Ajustes al pie:

| Sección | Espacios |
|---|---|
| Tu día | Hoy, Nutrición, Cuerpo, Salud |
| Entiende | Análisis |

Cada espacio agrupa sus vistas relacionadas con pestañas en cabecera: **Nutrición** (Diario, Nutrición, Cocina, Plan y compra), **Cuerpo** (Peso y medidas, Rutinas, Ayuno), **Salud** (Cuidados diarios, Carpeta médica y bienestar) y **Análisis** (Patrones y simuladores, Tendencias e historial, Guía del cuerpo y comida). **Importar historial** queda integrado como pestaña en **Perfil** (y enlazado desde Análisis y Ajustes → Copias); así la barra lateral mantiene 5 destinos principales sin desplazarse, coherente con NB Books, NB Sound y NB Hub. Las rutas heredadas (`/cocina`, `/semana`, `/rutinas`, `/ayuno`, `/carpeta`, `/aprender`, `/importar`) redirigen a su espacio y pestaña correspondiente.

Ajustes queda al pie; Perfil vive justo encima, con identidad y objetivos. El logotipo es estático y no navega. Diario y sueño se integran en Hoy; el registro digestivo y «Libre» en Salud → Cuidados diarios; las fases y el protocolo semanal en Cuerpo → Ayuno. Copias, avisos, red, NB Hub y atajos viven en Ajustes. El compañero con monedas del teléfono no tiene vista en el escritorio: sus tablas se conservan para la sincronización y las copias.

## Alternativas descartadas

Se descartan modos experto/simple, vistas de diagnóstico, destinos sueltos sin grupo y un destino para el compañero
con monedas, cuyo lugar natural es el teléfono.

## Consecuencias

Cada vista nueva llega por importación diferida para respetar el presupuesto de arranque. Añadir un destino exige
revisar esta tabla.
