/**
 * Formularios que parten de un dato confirmado y conviven con sus cambios.
 *
 * El dato puede volver a leerse mientras alguien escribe: al recuperar el foco en
 * otra hora, al sincronizar con el teléfono o al guardar otra cosa. Reescribir el
 * borrador entero borraba lo que se estaba escribiendo, así que cada lectura nueva
 * solo actualiza los campos que nadie ha tocado.
 */

const igual = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** `borrador` con lo nuevo en los campos sin tocar; los editados se respetan. */
export function mezclarBorrador<T extends object>(borrador: T, base: T | null, nuevo: T): T {
  if (!base) return nuevo;
  const mezcla = { ...nuevo };
  for (const campo of Object.keys(nuevo) as (keyof T)[])
    if (!igual(borrador[campo], base[campo])) mezcla[campo] = borrador[campo];
  return mezcla;
}
