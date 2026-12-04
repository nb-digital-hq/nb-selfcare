import { afterEach, expect, it, vi } from 'vitest';
import { observarRelojVisible } from './reloj-visible';

afterEach(() => vi.useRealTimers());

it('Ayuno suspende el reloj oculto, recupera la hora real y limpia al terminar', () => {
  vi.useFakeTimers();
  vi.setSystemTime(0);
  const documento = Object.assign(new EventTarget(), { visibilityState: 'visible' });
  const actualizar = vi.fn();
  const cerrar = observarRelojVisible(documento as unknown as Document, actualizar);
  vi.advanceTimersByTime(1000);
  expect(actualizar.mock.calls).toEqual([[0], [1000]]);
  documento.visibilityState = 'hidden';
  documento.dispatchEvent(new Event('visibilitychange'));
  vi.advanceTimersByTime(5000);
  expect(actualizar).toHaveBeenCalledTimes(2);
  documento.visibilityState = 'visible';
  documento.dispatchEvent(new Event('visibilitychange'));
  expect(actualizar).toHaveBeenLastCalledWith(6000);
  cerrar();
  documento.dispatchEvent(new Event('visibilitychange'));
  expect(vi.getTimerCount()).toBe(0);
  expect(actualizar).toHaveBeenCalledTimes(3);
});
