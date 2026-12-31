/** Los momentos de comida, con las claves que comparten el motor y el teléfono. */
export type MomentoComida = 'breakfast' | 'lunch' | 'dinner' | 'snack';

/**
 * El momento que toca a una hora. Es la misma tabla que `comida_por_hora` del motor:
 * desayuno de 5 a 11, almuerzo de 11 a 16, merienda de 16 a 19 y cena desde las 19.
 * Con otra tabla aquí, lo anotado a las cinco de la tarde proponía la cena.
 */
export function momentoPorHora(hora: number = new Date().getHours()): MomentoComida {
  if (hora >= 5 && hora < 11) return 'breakfast';
  if (hora >= 11 && hora < 16) return 'lunch';
  if (hora >= 19) return 'dinner';
  return 'snack';
}
