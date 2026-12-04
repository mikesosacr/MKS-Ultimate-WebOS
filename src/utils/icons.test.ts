import { describe, it, expect } from 'vitest';
import { SVG_ICONS } from './icons';

describe('SVG_ICONS', () => {
  it('expone los iconos de todas las apps integradas', () => {
    const required = [
      'explorer',
      'sysmon',
      'media',
      'terminal',
      'notepad',
      'calculator',
      'paint',
      'viewer',
      'settings',
      'clock',
      'browser',
      'ssh',
      'scanner',
      'installer',
    ];

    for (const id of required) {
      expect(SVG_ICONS[id], `Falta el icono: ${id}`).toBeDefined();
    }
  });

  it('todos los iconos son SVG válidos con viewBox', () => {
    for (const [id, svg] of Object.entries(SVG_ICONS)) {
      expect(svg.startsWith('<svg'), `${id} no empieza con <svg>`).toBe(true);
      expect(svg.endsWith('</svg>'), `${id} no termina con </svg>`).toBe(true);
      expect(svg).toContain('viewBox="0 0 36 36"');
    }
  });

  it('no contiene scripts inyectables', () => {
    for (const [id, svg] of Object.entries(SVG_ICONS)) {
      expect(svg.toLowerCase().includes('<script'), `${id} contiene script`).toBe(false);
      expect(svg.toLowerCase().includes('onload='), `${id} contiene onload`).toBe(false);
      expect(svg.toLowerCase().includes('onerror='), `${id} contiene onerror`).toBe(false);
    }
  });

  it('tiene el atributo de clase w-7 h-7 para tamaño consistente', () => {
    for (const [id, svg] of Object.entries(SVG_ICONS)) {
      expect(svg, `${id} no tiene la clase de tamaño`).toContain('class="w-7 h-7"');
    }
  });
});
