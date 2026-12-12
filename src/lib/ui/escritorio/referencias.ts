/**
 * Referencias diarias orientativas de adultos para la vista de vitaminas y
 * minerales. Son las cifras de etiquetado nutricional habituales: sirven para
 * comparar el día, no para fijar una dieta. El sodio es un máximo, no una meta.
 */
export interface Referencia {
  readonly clave:
    | 'fibra'
    | 'sodio'
    | 'potasio'
    | 'magnesio'
    | 'calcio'
    | 'hierro'
    | 'zinc'
    | 'vitaminaC'
    | 'vitaminaD'
    | 'vitaminaB12';
  readonly referencia: number;
  readonly unidad: string;
  readonly maximo?: boolean;
}

export const REFERENCIAS_DIARIAS: readonly Referencia[] = [
  { clave: 'fibra', referencia: 28, unidad: 'g' },
  { clave: 'sodio', referencia: 2300, unidad: 'mg', maximo: true },
  { clave: 'potasio', referencia: 3400, unidad: 'mg' },
  { clave: 'magnesio', referencia: 400, unidad: 'mg' },
  { clave: 'calcio', referencia: 1000, unidad: 'mg' },
  { clave: 'hierro', referencia: 14, unidad: 'mg' },
  { clave: 'zinc', referencia: 10, unidad: 'mg' },
  { clave: 'vitaminaC', referencia: 90, unidad: 'mg' },
  { clave: 'vitaminaD', referencia: 15, unidad: 'µg' },
  { clave: 'vitaminaB12', referencia: 2.4, unidad: 'µg' }
];
