# Análisis, carpeta médica e importador

> **Estado:** Implementado.

NB SelfCare no es un dispositivo médico. Estas vistas orientan el autocuidado y no sustituyen a un profesional.

**Patrones y simuladores** (en **Análisis**) compara tus días de los últimos meses (café después de la hora límite, fibra, agua,
movimiento, ultraprocesados, ayuno y sueño) y solo cuenta un hallazgo cuando hay al menos cinco días en cada grupo y
la diferencia se nota. Incluye la curva de cafeína de hoy (vida media de 5,5 horas), un simulador sencillo y el
**Resumen de vida** en PDF, además de las pestañas **Tendencias e historial** y **Guía del cuerpo y comida**.

**Carpeta médica y bienestar** (en **Salud**) guarda resultados de análisis con rangos orientativos (manda el del laboratorio), una referencia
opcional al nombre del documento en NB Vault y las preguntas para la consulta. **Hoja para la consulta** genera un PDF
de una página con tratamientos, últimas mediciones, tendencia del peso, análisis y preguntas.

**Importar historial** (en **Perfil**) lee exportaciones XML estándar de salud, CSV de actividad y JSON genérico. Muestra antes qué
traerá, no duplica lo ya importado y no pisa lo anotado a mano.
