import { describe, it, expect, beforeEach } from 'vitest';
import { useDesktopStore } from './desktopStore';

describe('desktopStore', () => {
  beforeEach(() => {
    useDesktopStore.setState({
      desktopIcons: [
        { id: 'ico-1', appId: 'explorer', label: 'Explorador', x: 18, y: 18 },
        { id: 'ico-2', appId: 'terminal', label: 'Terminal', x: 18, y: 118 },
        { id: 'ico-3', appId: 'paint', label: 'Paint', x: 122, y: 18 },
      ],
      selectedIcons: new Set<string>(),
      windows: [],
      zCounter: 30,
      snapTargetWinId: null,
      aeroPeekActive: false,
    });
  });

  describe('selección de iconos', () => {
    it('selecciona un solo icono con click normal', () => {
      const store = useDesktopStore.getState();
      store.toggleIconSelection('ico-1', { ctrlKey: false, metaKey: false, shiftKey: false } as any);

      const selected = useDesktopStore.getState().selectedIcons;
      expect(selected.size).toBe(1);
      expect(selected.has('ico-1')).toBe(true);
    });

    it('reemplaza la selección al hacer click en otro icono', () => {
      const store = useDesktopStore.getState();
      store.toggleIconSelection('ico-1', { ctrlKey: false, metaKey: false, shiftKey: false } as any);
      store.toggleIconSelection('ico-2', { ctrlKey: false, metaKey: false, shiftKey: false } as any);

      const selected = useDesktopStore.getState().selectedIcons;
      expect(selected.size).toBe(1);
      expect(selected.has('ico-2')).toBe(true);
      expect(selected.has('ico-1')).toBe(false);
    });

    it('agrega con Ctrl+Click', () => {
      const store = useDesktopStore.getState();
      store.toggleIconSelection('ico-1', { ctrlKey: true, metaKey: false, shiftKey: false } as any);
      store.toggleIconSelection('ico-2', { ctrlKey: true, metaKey: false, shiftKey: false } as any);

      const selected = useDesktopStore.getState().selectedIcons;
      expect(selected.size).toBe(2);
    });

    it('quita con Ctrl+Click sobre un icono ya seleccionado', () => {
      const store = useDesktopStore.getState();
      store.toggleIconSelection('ico-1', { ctrlKey: true, metaKey: false, shiftKey: false } as any);
      store.toggleIconSelection('ico-1', { ctrlKey: true, metaKey: false, shiftKey: false } as any);

      expect(useDesktopStore.getState().selectedIcons.size).toBe(0);
    });
  });

  describe('organizar iconos', () => {
    it('posiciona los iconos en columna y reasigna posiciones', () => {
      const store = useDesktopStore.getState();
      store.arrangeIcons();

      const icons = useDesktopStore.getState().desktopIcons;
      expect(icons).toHaveLength(3);
      // Primer icono arriba a la izquierda
      expect(icons[0].x).toBe(18);
      expect(icons[0].y).toBe(18);
      // Los siguientes en columna, separados por 100px
      expect(icons[1].y).toBe(118);
      expect(icons[2].y).toBe(218);
    });
  });

  describe('actualizar posición de icono', () => {
    it('actualiza las coordenadas', () => {
      const store = useDesktopStore.getState();
      store.updateIconPosition('ico-1', 250, 400);

      const icon = useDesktopStore.getState().desktopIcons.find((i) => i.id === 'ico-1');
      expect(icon?.x).toBe(250);
      expect(icon?.y).toBe(400);
    });

    it('clampea a los límites mínimos', () => {
      const store = useDesktopStore.getState();
      store.updateIconPosition('ico-1', -500, -500);

      const icon = useDesktopStore.getState().desktopIcons.find((i) => i.id === 'ico-1');
      expect(icon?.x).toBeGreaterThanOrEqual(8);
      expect(icon?.y).toBeGreaterThanOrEqual(8);
    });
  });

  describe('gestión de ventanas', () => {
    it('abre una ventana con tamaño por defecto', () => {
      const store = useDesktopStore.getState();
      store.openApp('explorer');

      const windows = useDesktopStore.getState().windows;
      expect(windows).toHaveLength(1);
      expect(windows[0].appId).toBe('explorer');
      expect(windows[0].w).toBe(760);
      expect(windows[0].h).toBe(480);
      expect(windows[0].minimized).toBe(false);
    });

    it('incrementa el z-counter al abrir', () => {
      const before = useDesktopStore.getState().zCounter;
      useDesktopStore.getState().openApp('terminal');

      expect(useDesktopStore.getState().zCounter).toBe(before + 1);
    });

    it('enfoca una ventana existente (singleton)', () => {
      const store = useDesktopStore.getState();
      store.openApp('settings');
      const firstId = useDesktopStore.getState().windows[0].id;

      store.openApp('settings');
      const windows = useDesktopStore.getState().windows;

      expect(windows).toHaveLength(1);
      expect(windows[0].id).toBe(firstId);
    });

    it('minimiza una ventana', () => {
      const store = useDesktopStore.getState();
      store.openApp('paint');
      const id = useDesktopStore.getState().windows[0].id;

      store.minimizeWindow(id);
      expect(useDesktopStore.getState().windows[0].minimized).toBe(true);
    });

    it('cierra una ventana', () => {
      const store = useDesktopStore.getState();
      store.openApp('paint');
      const id = useDesktopStore.getState().windows[0].id;

      store.closeWindow(id);
      expect(useDesktopStore.getState().windows).toHaveLength(0);
    });

    it('maximiza y restaura una ventana', () => {
      const store = useDesktopStore.getState();
      store.openApp('notepad');
      const id = useDesktopStore.getState().windows[0].id;
      const original = { ...useDesktopStore.getState().windows[0] };

      store.toggleMaximizeWindow(id);
      const maximized = useDesktopStore.getState().windows[0];
      expect(maximized.maximized).toBe(true);
      expect(maximized.w).toBeGreaterThan(original.w);

      store.toggleMaximizeWindow(id);
      const restored = useDesktopStore.getState().windows[0];
      expect(restored.maximized).toBe(false);
      expect(restored.w).toBe(original.w);
      expect(restored.h).toBe(original.h);
    });

    it('enfocar una ventana sube su z-index', () => {
      const store = useDesktopStore.getState();
      store.openApp('explorer');
      store.openApp('terminal');

      const windows = useDesktopStore.getState().windows;
      const explorer = windows.find((w) => w.appId === 'explorer')!;
      const terminal = windows.find((w) => w.appId === 'terminal')!;

      expect(terminal.z).toBeGreaterThan(explorer.z);

      store.focusWindow(explorer.id);
      const updated = useDesktopStore.getState().windows;
      expect(updated.find((w) => w.id === explorer.id)!.z).toBeGreaterThan(
        updated.find((w) => w.id === terminal.id)!.z,
      );
    });

    it('ignora apps inexistentes', () => {
      useDesktopStore.getState().openApp('no-existe');
      expect(useDesktopStore.getState().windows).toHaveLength(0);
    });
  });

  describe('snap layouts', () => {
    it('aplica layout izquierdo a la mitad del ancho', () => {
      const store = useDesktopStore.getState();
      store.openApp('explorer');
      const id = useDesktopStore.getState().windows[0].id;
      useDesktopStore.getState().setSnapTargetWinId(id);

      useDesktopStore.getState().applySnapLayout('left');
      const win = useDesktopStore.getState().windows[0];

      expect(win.w).toBeLessThan(window.innerWidth);
      expect(win.x).toBe(8);
      expect(useDesktopStore.getState().snapTargetWinId).toBeNull();
    });

    it('aplica maximize a pantalla completa', () => {
      const store = useDesktopStore.getState();
      store.openApp('explorer');
      const id = useDesktopStore.getState().windows[0].id;
      useDesktopStore.getState().setSnapTargetWinId(id);

      useDesktopStore.getState().applySnapLayout('maximize');
      const win = useDesktopStore.getState().windows[0];

      expect(win.maximized).toBe(true);
      expect(win.w).toBeGreaterThan(300);
    });
  });

  describe('aero peek', () => {
    it('activa y desactiva el peek', () => {
      useDesktopStore.getState().setAeroPeekActive(true);
      expect(useDesktopStore.getState().aeroPeekActive).toBe(true);

      useDesktopStore.getState().setAeroPeekActive(false);
      expect(useDesktopStore.getState().aeroPeekActive).toBe(false);
    });
  });
});
