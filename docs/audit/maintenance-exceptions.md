# Evaluación de avisos de mantenimiento

> **Estado:** Aplicable. Una excepción de mantenimiento declarada en `deny.toml`.

## Vulnerabilidades corregidas

El archivo de bloqueo fija `cookie` 0.18.3 y `url` 2.5.9. Corrigen respectivamente
[RUSTSEC-2026-0594](https://rustsec.org/advisories/RUSTSEC-2026-0594) y
[RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592). Tauri y sus componentes compatibles se
actualizan a la rama estable 2.12.7 y sus revisiones coordinadas. No se añadieron excepciones para estos avisos.

## Avisos que conserva el árbol estable

| Aviso | Componente resuelto | Ruta y alcance |
|---|---|---|
| [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620) | `curve25519-dalek` 4.1.3 | `ed25519-dalek` del contrato local `nb-protocol` (ADR-015, `vendor/nb-suite`); sin el backend AVX-512 afectado |

El aviso es de mantenimiento; no describe una vulnerabilidad de memoria concreta.

Hasta el 24/12/2026 también se ignoraban RUSTSEC-2024-0370 (`proc-macro-error`), RUSTSEC-2026-0370 (`zvariant`),
RUSTSEC-2026-0371 (`zbus_names`) y RUSTSEC-2026-0372 (`zvariant_derive`). Esos paquetes siguen en el árbol de Linux,
pero la base de avisos ya no los señala en las versiones resueltas (`cargo deny` los marcaba como «advisory not
encountered»), así que las excepciones se retiraron: si vuelven a señalarse, `cargo deny` fallará y se decidirá de
nuevo.

## Decisión

Se acepta únicamente este identificador de mantenimiento, con esta justificación,
manteniendo bloqueados otros avisos y cualquier vulnerabilidad nueva. No implica aceptar una dependencia nueva,
licencia distinta, una versión alfa de Tauri ni cambiar el almacén seguro. La excepción de `chrono` ya existente
se documenta en [cadena de suministro](supply-chain.md).

La excepción es específica de esos identificadores y no cambia el rechazo de nuevas vulnerabilidades.
Licencias, fuentes y restricciones de dependencias se verifican junto a los avisos del árbol resuelto. Al actualizar los consumidores estables se vuelve a comprobar si las excepciones siguen siendo necesarias.
