-- Índices por día para las lecturas de «Hoy» y del historial: sin ellos, cada
-- consulta por `date_key` recorría las tablas enteras. Locales del escritorio:
-- no cambian las tablas compartidas con el teléfono.
CREATE INDEX IF NOT EXISTS "idx_vital_readings_date" ON "vital_readings" ("date_key");
CREATE INDEX IF NOT EXISTS "idx_habit_logs_date" ON "habit_logs" ("date_key", "habit_id");
