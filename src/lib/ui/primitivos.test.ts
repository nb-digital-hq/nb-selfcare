import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';
import BloqueTelefono from './BloqueTelefono.svelte';
import Boton from './Boton.svelte';
import DialogoConfirmar from './DialogoConfirmar.svelte';
import EstadoVacio from './EstadoVacio.svelte';
import MenuSelector from './MenuSelector.svelte';

describe('Boton', () => {
  it('mantiene icono y etiqueta al bloquear un envío ocupado', () => {
    const props = {
      etiqueta: 'Registrar',
      icono: 'mas',
      type: 'submit',
      variante: 'primario'
    } as const;
    const libre = render(Boton, { props }).body;
    const ocupado = render(Boton, { props: { ...props, ocupado: true } }).body;
    expect(libre).toContain('type="submit"');
    expect(ocupado).toContain('aria-busy="true"');
    expect(ocupado).toContain(' disabled');
    expect(ocupado.slice(ocupado.indexOf('<svg'))).toBe(libre.slice(libre.indexOf('<svg')));
  });

  it('expone un nombre para controles de solo icono y usa button por defecto', () => {
    const { body } = render(Boton, {
      props: { icono: 'cerrar', 'aria-label': 'Cerrar', deshabilitado: true }
    });
    expect(body).toContain('type="button"');
    expect(body).toContain('aria-label="Cerrar"');
    expect(body).toContain(' disabled');
  });
});

describe('primitivos de la carcasa', () => {
  it('monta el selector cerrado con valor y nombre accesible', () => {
    const { body } = render(MenuSelector, {
      props: {
        valor: 'b',
        opciones: [
          { valor: 'a', etiqueta: 'Uno' },
          { valor: 'b', etiqueta: 'Dos' }
        ],
        rotulo: 'Modo'
      }
    });
    expect(body).toContain('aria-label="Modo"');
    expect(body).toContain('aria-expanded="false"');
    expect(body).toContain('Dos');
    expect(body).not.toContain('role="option"');
  });

  it('coloca la salida segura antes de la acción destructiva', () => {
    const { body } = render(DialogoConfirmar, {
      props: {
        abierto: true,
        titulo: 'Teléfono de prueba',
        mensaje: 'Desvincular',
        destructivo: true,
        onconfirmar: vi.fn(),
        oncerrar: vi.fn()
      }
    });
    expect(body).toContain('aria-label="Teléfono de prueba"');
    expect(
      [...body.matchAll(/<button[^>]*class="([^"]+)"/g)].map((m) => m[1]?.split(' ')[0])
    ).toEqual(['contorno', 'peligro']);
  });

  it('conserva el estado vacío fuera del orden de tabulación', () => {
    const { body } = render(EstadoVacio, { props: { titulo: 'Sin registros' } });
    expect(body).toContain('Sin registros');
    expect(body).not.toContain('tabindex');
  });

  it('mantiene la revisión de conflictos y el QR cerrados durante el montaje inicial', () => {
    const { body } = render(BloqueTelefono);
    expect(body).toContain('-telefonos');
    expect(body).not.toContain('-conflictos');
    expect(body).not.toContain('shape-rendering');
  });
});
