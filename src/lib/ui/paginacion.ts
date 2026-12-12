export function calcularPagina(total: number, limite: number, indice: number) {
  const ultima = Math.max(0, Math.ceil(total / limite) - 1);
  const pagina = Math.min(Math.max(0, indice), ultima);
  const inicio = pagina * limite;
  return { pagina, ultima, inicio, fin: inicio + limite };
}
