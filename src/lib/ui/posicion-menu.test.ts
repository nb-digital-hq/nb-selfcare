import { expect, it } from 'vitest';
import { colocarMenu } from './posicion-menu';

it('voltea el selector junto al borde inferior y lo limita en el borde derecho', () => {
  const menu = {
    scrollHeight: 180,
    offsetHeight: 184,
    clientHeight: 180,
    offsetWidth: 200,
    style: {} as CSSStyleDeclaration
  };
  const capa = { style: {} as CSSStyleDeclaration };
  const ventana = { innerHeight: 480, innerWidth: 640 };
  colocarMenu({ top: 410, bottom: 450, left: 550 }, menu, capa, ventana, 320);
  expect(capa.style.top).toBe('222px');
  expect(capa.style.left).toBe('432px');

  colocarMenu({ top: 16, bottom: 56, left: 16 }, menu, capa, ventana, 320);
  expect(capa.style.top).toBe('60px');
  expect(capa.style.left).toBe('16px');
});

it('respeta la altura máxima del menú con la escala ampliada', () => {
  const menu = {
    scrollHeight: 500,
    offsetHeight: 480,
    clientHeight: 480,
    offsetWidth: 200,
    style: {} as CSSStyleDeclaration
  };
  const capa = { style: {} as CSSStyleDeclaration };
  colocarMenu(
    { top: 350, bottom: 390, left: 16 },
    menu,
    capa,
    { innerHeight: 830, innerWidth: 640 },
    480
  );
  expect(menu.style.maxHeight).toBe('428px');
});
