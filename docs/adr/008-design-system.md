# Sistema de diseño y Modo Papel

> **Estado:** Aceptado.

## Contexto

La identidad de la suite y la legibilidad deben mantenerse con varios temas.

## Decisión

Se reutilizan tokens Material 3, tipografías locales (Inter de fábrica, como el resto de la suite), iconos vectoriales propios con trazo 1,5 y superficies opacas. El color sale del catálogo único de cien temas de la suite (`src/lib/ui/temas_suite.json`): primero los diez de NB SelfCare (`selfcare_pulso_nocturno` oscuro y `selfcare_lino_carmesi` claro de fábrica), después el resto de la suite en orden canónico y al final los treinta estilos personales. Los identificadores del catálogo anterior se migran al leerlos. La geometría la pone uno de tres lenguajes de diseño (`data-style`: material, cupertino, fluent; en pantalla, Tonal, Flotante y Continuo), ortogonal al tema; Modo Papel (`data-paper`) pertenece al tema y elimina movimiento y sombras. La carcasa sigue la línea base de la suite: barra lateral de 15 rem con riel de 5 rem, barra superior de 4 rem con una única acción primaria y lienzo redondeado.

## Alternativas descartadas

Se descartan colores literales en componentes, desenfoques permanentes, animación en reposo y dependencias de fuentes remotas.

## Consecuencias

Cada control tiene nombre accesible, foco visible y operación por teclado. Las verificaciones estáticas no sustituyen una revisión visual ni un lector de pantalla.
