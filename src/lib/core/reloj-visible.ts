/** Actualiza desde la hora real para recuperar el tiempo transcurrido en segundo plano. */
export function observarRelojVisible(documento: Document, actualizar: (hora: number) => void) {
  let intervalo: ReturnType<typeof setInterval> | undefined;
  const detener = () => {
    clearInterval(intervalo);
    intervalo = undefined;
  };
  const sincronizar = () => {
    detener();
    if (documento.visibilityState !== 'visible') return;
    actualizar(Date.now());
    intervalo = setInterval(() => actualizar(Date.now()), 1000);
  };
  documento.addEventListener('visibilitychange', sincronizar);
  sincronizar();
  return () => {
    detener();
    documento.removeEventListener('visibilitychange', sincronizar);
  };
}
