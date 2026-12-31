/**
 * El `step` de un campo numérico que puede traer un valor de otro sitio.
 *
 * Con un paso fijo, el navegador rechaza el formulario entero si un valor no cae justo
 * en él: un ritmo de -0,25 kg o 2450 ml puestos en el teléfono impedían guardar el
 * perfil aunque se cambiara otra cosa. Aquí el paso cómodo (el de las flechas) solo se
 * exige mientras el valor cae en él; si no, el campo admite cualquier decimal, o
 * cualquier entero con `libre = 1`.
 */
export function pasoDe(
  valor: number | null | undefined,
  paso: number,
  minimo = 0,
  libre: number | 'any' = 'any'
): number | 'any' {
  if (valor === null || valor === undefined || !Number.isFinite(valor)) return paso;
  const veces = (valor - minimo) / paso;
  return Math.abs(veces - Math.round(veces)) < 1e-6 ? paso : libre;
}
