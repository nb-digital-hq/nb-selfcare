/** Rutinas listas para añadir: todo se puede hacer en casa y la figura enseña cada ejercicio. */
import type { Bloque } from '#lib/bindings/Bloque.ts';

type Serie = readonly [ejercicio: string, series: number, cantidad: number, descansoS: number];
const semana = (dias: readonly number[], series: readonly Serie[]): readonly Bloque[] =>
  dias.flatMap((dia) =>
    series.map(([ejercicio, n, repeticiones, descansoS]) => ({
      ejercicio,
      dia,
      series: n,
      repeticiones,
      descansoS
    }))
  );

export const PLANTILLAS = {
  primeros: semana(
    [1, 3, 5],
    [
      ['Bodyweight_Squat', 2, 10, 45],
      ['Pushups', 2, 8, 60],
      ['Butt_Lift_Bridge', 2, 12, 45],
      ['Plank', 2, 20, 45]
    ]
  ),
  mancuernas: [
    ...semana(
      [1, 5],
      [
        ['Dumbbell_Squat', 3, 10, 60],
        ['Bent_Over_Two-Dumbbell_Row', 3, 10, 60],
        ['Dumbbell_Shoulder_Press', 3, 8, 60],
        ['Plank', 3, 30, 45]
      ]
    ),
    ...semana(
      [3],
      [
        ['Stiff-Legged_Dumbbell_Deadlift', 3, 10, 60],
        ['Pushups', 3, 10, 60],
        ['Dumbbell_Lunges', 3, 10, 60],
        ['Dumbbell_Bicep_Curl', 2, 12, 45]
      ]
    )
  ],
  movilidad: semana(
    [2, 4, 6],
    [
      ['Cat_Stretch', 2, 30, 0],
      ['Childs_Pose', 2, 45, 0],
      ['Superman', 2, 15, 30],
      ['Standing_Toe_Touches', 2, 30, 0]
    ]
  ),
  activar: semana(
    [1, 2, 3, 4, 5],
    [
      ['Star_Jump', 2, 15, 30],
      ['Bodyweight_Squat', 2, 12, 30],
      ['Mountain_Climbers', 2, 20, 30],
      ['Crunches', 2, 12, 30]
    ]
  )
} as const satisfies Record<string, readonly Bloque[]>;
export type ClavePlantilla = keyof typeof PLANTILLAS;
export const CLAVES_PLANTILLA = Object.keys(PLANTILLAS) as ClavePlantilla[];
