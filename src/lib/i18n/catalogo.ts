import { textos } from './index';
/** Las claves técnicas nunca se muestran como texto de producto. */
export function nombreCatalogo(clave: string): string {
  const catalogo = textos.catalogo as Readonly<Record<string, string>>;
  const nombre = catalogo[clave];
  return typeof nombre === 'string' ? nombre : textos.ui.tipo;
}

/**
 * Un síntoma del catálogo por su nombre, o el que la persona escribió con sus palabras en
 * el teléfono, tal cual. Solo se oculta lo que tiene forma de clave técnica (`otra_clave`).
 */
export function nombreSintoma(clave: string): string {
  const catalogo = textos.catalogo as Readonly<Record<string, string>>;
  return clave in catalogo || !/^[a-z0-9]+(?:_[a-z0-9]+)+$/.test(clave)
    ? (catalogo[clave] ?? clave)
    : textos.ui.tipo;
}
