import { describe, it, expect, beforeEach } from 'vitest';
import { useConfigStore } from './configStore';

describe('configStore', () => {
  beforeEach(() => {
    useConfigStore.getState().resetToDefaults();
    document.documentElement.style.removeProperty('--accent');
    document.documentElement.style.removeProperty('--night-light');
    document.documentElement.style.removeProperty('--desktop-brightness');
    document.documentElement.style.removeProperty('--radius-win');
  });

  describe('tema', () => {
    it('cambia entre claro y oscuro', () => {
      useConfigStore.getState().setTheme('light');
      expect(useConfigStore.getState().theme).toBe('light');

      useConfigStore.getState().setTheme('dark');
      expect(useConfigStore.getState().theme).toBe('dark');
    });
  });

  describe('acento', () => {
    it('aplica las variables CSS del acento', () => {
      useConfigStore.getState().setAccent({
        id: 'fluent-violet',
        name: 'Violeta Fluent',
        hex: '#7c3aed',
        glow: 'rgba(196, 181, 253, 0.55)',
      });

      const style = document.documentElement.style;
      expect(style.getPropertyValue('--accent')).toBe('#7c3aed');
      expect(style.getPropertyValue('--accent-soft')).toBe('#7c3aed36');
      expect(style.getPropertyValue('--accent-glow')).toBe('rgba(196, 181, 253, 0.55)');
    });
  });

  describe('luz nocturna', () => {
    it('activa y desactiva la variable CSS', () => {
      useConfigStore.getState().setNightLight(true);
      expect(document.documentElement.style.getPropertyValue('--night-light')).toBe('1');
      expect(useConfigStore.getState().nightLight.enabled).toBe(true);

      useConfigStore.getState().setNightLight(false);
      expect(document.documentElement.style.getPropertyValue('--night-light')).toBe('0');
    });

    it('permite configurar la intensidad', () => {
      useConfigStore.getState().setNightLightConfig({ temperature: 4500, intensity: 0.8 });
      const nl = useConfigStore.getState().nightLight;
      expect(nl.temperature).toBe(4500);
      expect(nl.intensity).toBe(0.8);
    });
  });

  describe('brillo', () => {
    it('acepta valores en rango', () => {
      useConfigStore.getState().setBrightness(75);
      expect(useConfigStore.getState().brightness).toBe(75);
      expect(document.documentElement.style.getPropertyValue('--desktop-brightness')).toBe('0.75');
    });

    it('clampea el valor mínimo a 45', () => {
      useConfigStore.getState().setBrightness(10);
      expect(useConfigStore.getState().brightness).toBe(45);
    });

    it('clampea el valor máximo a 120', () => {
      useConfigStore.getState().setBrightness(200);
      expect(useConfigStore.getState().brightness).toBe(120);
    });
  });

  describe('radio de esquina', () => {
    it('aplica el radio a la variable CSS', () => {
      useConfigStore.getState().setCornerRadius(20);
      expect(document.documentElement.style.getPropertyValue('--radius-win')).toBe('20px');
    });

    it('clampea entre 0 y 32', () => {
      useConfigStore.getState().setCornerRadius(100);
      expect(useConfigStore.getState().cornerRadius).toBe(32);

      useConfigStore.getState().setCornerRadius(-5);
      expect(useConfigStore.getState().cornerRadius).toBe(0);
    });
  });

  describe('dock', () => {
    it('limita el tamaño del dock', () => {
      useConfigStore.getState().setDockSize(100);
      expect(useConfigStore.getState().dockSize).toBe(80);

      useConfigStore.getState().setDockSize(10);
      expect(useConfigStore.getState().dockSize).toBe(32);
    });

    it('cambia la posición del dock', () => {
      useConfigStore.getState().setDockPosition('left');
      expect(useConfigStore.getState().dockPosition).toBe('left');
    });
  });

  describe('hosts SSH', () => {
    it('agrega, actualiza y elimina hosts', () => {
      const host = {
        id: 'h1',
        name: 'VPS',
        host: '1.2.3.4',
        port: 22,
        username: 'ubuntu',
        authType: 'key' as const,
        forwardAgent: false,
        forwardX11: false,
        localForwards: [],
        remoteForwards: [],
        createdAt: new Date().toISOString(),
      };

      useConfigStore.getState().addSshHost(host);
      expect(useConfigStore.getState().sshHosts).toHaveLength(1);

      useConfigStore.getState().updateSshHost('h1', { name: 'VPS Prod' });
      expect(useConfigStore.getState().sshHosts[0].name).toBe('VPS Prod');

      useConfigStore.getState().removeSshHost('h1');
      expect(useConfigStore.getState().sshHosts).toHaveLength(0);
    });
  });

  describe('exportar / importar configuración', () => {
    it('exporta JSON válido sin funciones', () => {
      useConfigStore.getState().setBrightness(88);
      const json = useConfigStore.getState().exportConfig();

      expect(() => JSON.parse(json)).not.toThrow();
      const parsed = JSON.parse(json);
      expect(parsed.brightness).toBe(88);
      expect(parsed.setBrightness).toBeUndefined();
    });

    it('importa una configuración y aplica los CSS', () => {
      const config = useConfigStore.getState().exportConfig();
      const modified = JSON.parse(config);
      modified.brightness = 66;
      modified.accent = {
        id: 'emerald',
        name: 'Esmeralda',
        hex: '#10b981',
        glow: 'rgba(16, 185, 129, 0.55)',
      };

      useConfigStore.getState().importConfig(JSON.stringify(modified));

      expect(useConfigStore.getState().brightness).toBe(66);
      expect(document.documentElement.style.getPropertyValue('--accent')).toBe('#10b981');
    });

    it('ignora JSON inválido sin romper el estado', () => {
      const before = useConfigStore.getState().brightness;
      expect(() => useConfigStore.getState().importConfig('{ no es json')).not.toThrow();
      expect(useConfigStore.getState().brightness).toBe(before);
    });
  });

  describe('CSS personalizado', () => {
    it('crea el tag style con el CSS', () => {
      useConfigStore.getState().setCustomCss('.desktop { filter: blur(2px); }');
      const el = document.getElementById('mks-custom-css');
      expect(el).not.toBeNull();
      expect(el?.textContent).toContain('blur(2px)');
    });

    it('elimina el tag al limpiar', () => {
      useConfigStore.getState().setCustomCss('.x {}');
      useConfigStore.getState().setCustomCss('');
      expect(document.getElementById('mks-custom-css')).toBeNull();
    });
  });

  describe('restablecer a defaults', () => {
    it('vuelve a los valores iniciales', () => {
      useConfigStore.getState().setBrightness(60);
      useConfigStore.getState().setTheme('light');
      useConfigStore.getState().resetToDefaults();

      expect(useConfigStore.getState().brightness).toBe(100);
      expect(useConfigStore.getState().theme).toBe('system');
      expect(document.documentElement.style.getPropertyValue('--desktop-brightness')).toBe('1');
    });
  });
});
