-- Esquema 10: tablas propias del escritorio.
--
-- Ninguna viaja por el enlace con el teléfono ni forma parte del esquema 9
-- compartido: están registradas como locales en `sincronizacion/dominio-v1.json`.
-- Todas usan el prefijo `esc_` para que la restauración de una copia del teléfono
-- (que no las trae) las conserve en lugar de rechazar la copia, y `IF NOT EXISTS`
-- para que reaplicar el esquema sobre una copia del escritorio sea inocuo.

-- Lo que hay en la nevera y la despensa, por ingrediente normalizado.
CREATE TABLE IF NOT EXISTS "esc_despensa" (
  "ingrediente" TEXT NOT NULL PRIMARY KEY,
  "cantidad" REAL NULL,
  "unidad" TEXT NULL,
  "actualizado_en" TEXT NOT NULL
);

-- El plan semanal de comidas: una receta del catálogo por día y momento.
CREATE TABLE IF NOT EXISTS "esc_plan_comidas" (
  "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  "fecha" TEXT NOT NULL,
  "momento" TEXT NOT NULL CHECK ("momento" IN ('breakfast', 'lunch', 'dinner', 'snack')),
  "receta" TEXT NOT NULL,
  "raciones" REAL NOT NULL DEFAULT 1.0 CHECK ("raciones" > 0 AND "raciones" <= 12),
  UNIQUE ("fecha", "momento")
);

-- Precio estimado por ingrediente, para la lista de la compra.
CREATE TABLE IF NOT EXISTS "esc_precios" (
  "ingrediente" TEXT NOT NULL PRIMARY KEY,
  "precio_por_unidad" REAL NOT NULL CHECK ("precio_por_unidad" >= 0),
  "actualizado_en" TEXT NOT NULL
);

-- Lo ya comprado de la lista de una semana.
CREATE TABLE IF NOT EXISTS "esc_compra_hecha" (
  "semana" TEXT NOT NULL,
  "ingrediente" TEXT NOT NULL,
  PRIMARY KEY ("semana", "ingrediente")
);

-- Rutinas de ejercicio y sus ejercicios por día de la semana (1 = lunes).
CREATE TABLE IF NOT EXISTS "esc_rutinas" (
  "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  "nombre" TEXT NOT NULL,
  "lugar" TEXT NOT NULL DEFAULT 'casa' CHECK ("lugar" IN ('casa', 'gimnasio')),
  "creada_en" TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS "esc_rutina_ejercicios" (
  "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  "rutina_id" INTEGER NOT NULL REFERENCES "esc_rutinas" ("id") ON DELETE CASCADE,
  "dia" INTEGER NOT NULL CHECK ("dia" BETWEEN 1 AND 7),
  "ejercicio" TEXT NOT NULL,
  "series" INTEGER NOT NULL CHECK ("series" BETWEEN 1 AND 10),
  "repeticiones" INTEGER NOT NULL CHECK ("repeticiones" BETWEEN 1 AND 100),
  "descanso_s" INTEGER NOT NULL CHECK ("descanso_s" BETWEEN 0 AND 600),
  "orden" INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "esc_rutina_ejercicios_rutina" ON "esc_rutina_ejercicios" ("rutina_id", "dia", "orden");

-- Resultados de análisis y chequeos, con un campo opcional para nombrar el
-- documento guardado en NB Vault (solo un texto: nunca una ruta ni un enlace).
CREATE TABLE IF NOT EXISTS "esc_analiticas" (
  "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  "fecha" TEXT NOT NULL,
  "marcador" TEXT NOT NULL,
  "valor" REAL NOT NULL,
  "nota" TEXT NULL,
  "referencia_vault" TEXT NULL
);
CREATE INDEX IF NOT EXISTS "esc_analiticas_marcador" ON "esc_analiticas" ("marcador", "fecha");

-- Preguntas que la persona quiere llevar a su próxima consulta.
CREATE TABLE IF NOT EXISTS "esc_preguntas_consulta" (
  "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  "texto" TEXT NOT NULL,
  "creada_en" TEXT NOT NULL,
  "resuelta" INTEGER NOT NULL DEFAULT 0 CHECK ("resuelta" IN (0, 1))
);

-- Huellas de lo ya importado desde archivos de otros aparatos: deduplicación.
CREATE TABLE IF NOT EXISTS "esc_importados" (
  "huella" TEXT NOT NULL PRIMARY KEY,
  "tipo" TEXT NOT NULL,
  "importado_en" TEXT NOT NULL
);

-- Identidad estable de esta instalación para el enlace con NB Hub (ADR-015)
-- y la revisión de cada recurso compartido. La copia del teléfono no la trae.
INSERT OR IGNORE INTO "instalacion" ("clave", "valor") VALUES ('id_instalacion', lower(hex(randomblob(16))));
CREATE TABLE IF NOT EXISTS "esc_revision_de_recursos" (
  "recurso" TEXT NOT NULL PRIMARY KEY,
  "secuencia" INTEGER NOT NULL CHECK ("secuencia" >= 0)
);
INSERT OR IGNORE INTO "esc_revision_de_recursos" ("recurso", "secuencia") VALUES ('copia_frecuencia', 0);
