import { useEffect, useRef, useCallback } from 'react';
import { listen } from '@tauri-apps/api/event';
import { DesktopIcons } from './DesktopIcons';
import { WindowsLayer } from './WindowsLayer';
import { StartMenu } from './StartMenu';
import { QuickSettings } from './QuickSettings';
import { ContextMenu } from './ContextMenu';
import { Dock } from './Dock';
import { SnapLayoutsPopover } from './SnapLayoutsPopover';
import { DockHoverPreview } from './DockHoverPreview';
import { SelectionMarquee } from './SelectionMarquee';
import { SnapPreviewOverlay } from './SnapPreviewOverlay';
import { useDesktopStore } from '../stores/desktopStore';
import { useConfigStore } from '../stores/configStore';
import { SVG_ICONS } from '../utils/icons';

export function Desktop() {
  const {
    desktopIcons,
    selectedIcons,
    toggleIconSelection,
    arrangeIcons,
    createDesktopNote,
    windows,
    focusWindow,
    minimizeWindow,
    closeWindow,
    openApp,
    snapTargetWinId,
    setSnapTargetWinId,
    applySnapLayout,
    setAeroPeekActive,
    updateIconPosition,
  } = useDesktopStore();

  const {
    theme,
    accent,
    nightLight,
    brightness,
    setTheme,
    setAccent,
    setNightLight,
    setBrightness,
  } = useConfigStore();

  const startMenuRef = useRef<HTMLElement | null>(null);
  const quickSettingsRef = useRef<HTMLElement | null>(null);
  const contextMenuRef = useRef<HTMLDivElement | null>(null);
  const snapPopoverRef = useRef<HTMLDivElement | null>(null);
  const dockPreviewRef = useRef<HTMLDivElement | null>(null);
  const marqueeRef = useRef<HTMLDivElement | null>(null);
  const snapOverlayRef = useRef<HTMLDivElement | null>(null);

  // ───────────────────────────────────────────────────────────────────────────
  // Reloj de la bandeja
  // ───────────────────────────────────────────────────────────────────────────
  const updateTrayClock = useCallback(() => {
    const now = new Date();
    const timeEl = document.getElementById('tray-clock-time');
    const dateEl = document.getElementById('tray-clock-date');
    if (timeEl) {
      timeEl.textContent = now.toLocaleTimeString('es-ES', {
        hour: '2-digit',
        minute: '2-digit',
      });
    }
    if (dateEl) {
      dateEl.textContent = now.toLocaleDateString('es-ES', {
        day: '2-digit',
        month: '2-digit',
        year: 'numeric',
      });
    }
  }, []);

  // ───────────────────────────────────────────────────────────────────────────
  // Inicialización
  // ───────────────────────────────────────────────────────────────────────────
  useEffect(() => {
    let clockInterval: ReturnType<typeof setInterval> | undefined;

    const init = async () => {
      try {
        // Aplicar tema guardado
        document.documentElement.classList.toggle('dark', theme === 'dark');
        document.documentElement.style.setProperty('--accent', accent.hex);
        document.documentElement.style.setProperty('--accent-soft', accent.hex + '36');
        document.documentElement.style.setProperty('--accent-glow', accent.glow);
        document.documentElement.style.setProperty(
          '--night-light',
          nightLight.enabled ? '1' : '0',
        );
        document.documentElement.style.setProperty(
          '--desktop-brightness',
          (brightness / 100).toFixed(2),
        );

        // Eventos globales de Tauri → eventos de ventana
        await listen('terminal-output', (event) => {
          window.dispatchEvent(
            new CustomEvent('terminal-output', { detail: event.payload }),
          );
        });

        // Reloj
        updateTrayClock();
        clockInterval = setInterval(updateTrayClock, 1000);
      } catch (error) {
        console.error('Init error:', error);
      }
    };

    void init();

    return () => {
      if (clockInterval) clearInterval(clockInterval);
    };
    // Solo en el montaje inicial.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // ───────────────────────────────────────────────────────────────────────────
  // Menú de inicio
  // ───────────────────────────────────────────────────────────────────────────
  const renderStartMenuApps = useCallback((query: string) => {
    const grid = document.getElementById('start-menu-grid');
    if (!grid) return;

    const q = query.trim().toLowerCase();
    const apps = [
      { id: 'explorer', name: 'Explorador', desc: 'Archivos, unidades y PC real', icon: SVG_ICONS.explorer },
      { id: 'sysmon', name: 'Monitor Sistema', desc: 'CPU, RAM, red, batería y FPS', icon: SVG_ICONS.sysmon },
      { id: 'media', name: 'Multimedia', desc: 'Web Audio API, espectro y local', icon: SVG_ICONS.media },
      { id: 'terminal', name: 'Terminal MKS', desc: 'Consola interactiva de comandos', icon: SVG_ICONS.terminal },
      { id: 'notepad', name: 'Bloc de notas', desc: 'Editor de texto .txt', icon: SVG_ICONS.notepad },
      { id: 'calculator', name: 'Calculadora', desc: 'Cálculo científico y estándar', icon: SVG_ICONS.calculator },
      { id: 'paint', name: 'Paint', desc: 'Lienzo vectorial/raster y PNG', icon: SVG_ICONS.paint },
      { id: 'viewer', name: 'Visor Imágenes', desc: 'Zoom, rotación y galería', icon: SVG_ICONS.viewer },
      { id: 'clock', name: 'Reloj y Agenda', desc: 'Reloj analógico y calendario', icon: SVG_ICONS.clock },
      { id: 'settings', name: 'Configuración', desc: 'Temas, acentos, brillo y luz', icon: SVG_ICONS.settings },
    ];

    const list = apps.filter(
      (app) =>
        !q ||
        app.name.toLowerCase().includes(q) ||
        app.desc.toLowerCase().includes(q),
    );

    grid.innerHTML = list
      .map(
        (app) => `
      <button onclick="window.dispatchEvent(new CustomEvent('open-app', { detail: '${app.id}' }))"
              class="p-2.5 rounded-xl flex items-center gap-2.5 text-left border transition hover:scale-[1.01]"
              style="background: var(--surface-subtle); border-color: var(--border-subtle);">
        <div class="w-9 h-9 rounded-xl flex items-center justify-center shrink-0" style="background: var(--surface-hover);">${app.icon}</div>
        <div class="min-w-0">
          <div class="text-xs font-semibold truncate">${app.name}</div>
          <div class="text-[10.5px] truncate" style="color: var(--text-muted);">${app.desc}</div>
        </div>
      </button>`,
      )
      .join('');
  }, []);

  const toggleStartMenu = useCallback(
    (force?: boolean) => {
      const menu = document.getElementById('start-menu');
      const qs = document.getElementById('quick-settings-panel');
      if (qs) qs.classList.remove('open');
      if (!menu) return;

      const next = typeof force === 'boolean' ? force : !menu.classList.contains('open');
      menu.classList.toggle('open', next);

      if (next) {
        renderStartMenuApps(
          (document.getElementById('start-search-input') as HTMLInputElement | null)?.value || '',
        );
        setTimeout(() => document.getElementById('start-search-input')?.focus(), 40);
      }
    },
    [renderStartMenuApps],
  );

  const toggleQuickSettings = useCallback((force?: boolean) => {
    const qs = document.getElementById('quick-settings-panel');
    const menu = document.getElementById('start-menu');
    if (menu) menu.classList.remove('open');
    if (!qs) return;

    const next = typeof force === 'boolean' ? force : !qs.classList.contains('open');
    qs.classList.toggle('open', next);
  }, []);

  // ───────────────────────────────────────────────────────────────────────────
  // Apariencia
  // ───────────────────────────────────────────────────────────────────────────
  const toggleTheme = useCallback(() => {
    const newTheme = theme === 'dark' ? 'light' : 'dark';
    setTheme(newTheme);
    document.documentElement.classList.toggle('dark', newTheme === 'dark');
    document.documentElement.setAttribute('data-theme', newTheme);
  }, [theme, setTheme]);

  const handleAccentChange = useCallback(
    (newAccent: typeof accent) => {
      setAccent(newAccent);
      document.documentElement.style.setProperty('--accent', newAccent.hex);
      document.documentElement.style.setProperty('--accent-soft', newAccent.hex + '36');
      document.documentElement.style.setProperty('--accent-glow', newAccent.glow);
    },
    [setAccent],
  );

  const toggleNightLight = useCallback(() => {
    const newValue = !nightLight.enabled;
    setNightLight(newValue);
    document.documentElement.style.setProperty('--night-light', newValue ? '1' : '0');
  }, [nightLight.enabled, setNightLight]);

  const handleBrightnessChange = useCallback(
    (value: number) => {
      const num = Math.max(45, Math.min(120, value));
      setBrightness(num);
      document.documentElement.style.setProperty(
        '--desktop-brightness',
        (num / 100).toFixed(2),
      );
    },
    [setBrightness],
  );

  const setAeroPeek = useCallback(
    (active: boolean) => {
      setAeroPeekActive(active);
      document.body.classList.toggle('aero-peek-active', active);
    },
    [setAeroPeekActive],
  );

  // ───────────────────────────────────────────────────────────────────────────
  // Eventos de ventana
  // ───────────────────────────────────────────────────────────────────────────
  useEffect(() => {
    const onOpenApp = (event: Event) => {
      openApp((event as CustomEvent<string>).detail);
    };
    const onSetAccent = (event: Event) => {
      handleAccentChange((event as CustomEvent<typeof accent>).detail);
    };
    const onShowToast = (event: Event) => {
      const { message, type = 'info' } = (event as CustomEvent<any>).detail;
      window.dispatchEvent(new CustomEvent('show-toast', { detail: { message, type } }));
    };

    window.addEventListener('open-app', onOpenApp);
    window.addEventListener('set-accent', onSetAccent);
    window.addEventListener('mks-toast', onShowToast);

    return () => {
      window.removeEventListener('open-app', onOpenApp);
      window.removeEventListener('set-accent', onSetAccent);
      window.removeEventListener('mks-toast', onShowToast);
    };
  }, [openApp, handleAccentChange]);

  // ───────────────────────────────────────────────────────────────────────────
  // Swatches de acento
  // ───────────────────────────────────────────────────────────────────────────
  useEffect(() => {
    const wrap = document.getElementById('qs-accent-swatches');
    if (!wrap) return;

    const accents = [
      { id: 'zorin-blue', name: 'Azul Zorin', hex: '#0078d4', glow: 'rgba(56, 189, 248, 0.55)' },
      { id: 'zorin-teal', name: 'Teal Zorin', hex: '#0d9488', glow: 'rgba(45, 212, 191, 0.55)' },
      { id: 'fluent-violet', name: 'Violeta Fluent', hex: '#7c3aed', glow: 'rgba(196, 181, 253, 0.55)' },
      { id: 'amber-warm', name: 'Ámbar', hex: '#d97706', glow: 'rgba(251, 191, 36, 0.55)' },
      { id: 'emerald', name: 'Esmeralda', hex: '#10b981', glow: 'rgba(16, 185, 129, 0.55)' },
      { id: 'rose', name: 'Rosa', hex: '#e11d48', glow: 'rgba(225, 29, 72, 0.55)' },
      { id: 'indigo', name: 'Índigo', hex: '#4f46e5', glow: 'rgba(79, 70, 229, 0.55)' },
      { id: 'orange', name: 'Naranja', hex: '#ea580c', glow: 'rgba(234, 88, 12, 0.55)' },
    ];

    wrap.innerHTML = accents
      .map(
        (a) => `
      <button onclick="window.dispatchEvent(new CustomEvent('set-accent', { detail: ${JSON.stringify(a)} }))"
              class="h-8 rounded-lg flex items-center justify-center text-[11px] font-semibold text-white border transition ${
                accent.id === a.id ? 'scale-105 ring-2 ring-white' : 'opacity-85 hover:opacity-100'
              }"
              style="background:${a.hex}; border-color: rgba(255,255,255,0.45);" title="${a.name}">
        ${accent.id === a.id ? '✓' : ''}
      </button>`,
      )
      .join('');
  }, [accent]);

  // ───────────────────────────────────────────────────────────────────────────
  // Render
  // ───────────────────────────────────────────────────────────────────────────
  return (
    <>
      <DesktopIcons
        icons={desktopIcons}
        selectedIcons={selectedIcons}
        onIconClick={toggleIconSelection}
        onIconDoubleClick={openApp}
        onIconDrag={(iconId, dx, dy) => {
          const icon = desktopIcons.find((i) => i.id === iconId);
          if (icon) updateIconPosition(iconId, icon.x + dx, icon.y + dy);
        }}
      />

      <WindowsLayer
        windows={windows}
        onFocus={focusWindow}
        onMinimize={minimizeWindow}
        onClose={closeWindow}
      />

      <StartMenu
        ref={startMenuRef}
        isOpen={false}
        onClose={toggleStartMenu}
        onAppClick={openApp}
      />

      <QuickSettings
        ref={quickSettingsRef}
        isOpen={false}
        onClose={toggleQuickSettings}
        onThemeToggle={toggleTheme}
        onNightLightToggle={toggleNightLight}
        onBrightnessChange={handleBrightnessChange}
        onAeroPeekToggle={setAeroPeek}
        onAccentChange={handleAccentChange}
        theme={theme}
        accent={accent}
        nightLight={nightLight.enabled}
        brightness={brightness}
      />

      <ContextMenu
        ref={contextMenuRef}
        onCreateNote={createDesktopNote}
        onArrangeIcons={arrangeIcons}
        onToggleTheme={toggleTheme}
        onOpenExplorer={() => openApp('explorer')}
        onOpenSettings={() => openApp('settings')}
      />

      <Dock
        onStartClick={() => toggleStartMenu()}
        onQuickSettingsClick={() => toggleQuickSettings()}
        onAeroPeekHover={setAeroPeek}
        onAeroPeekClick={() => windows.forEach((w) => minimizeWindow(w.id))}
        onDockItemClick={(appId) => {
          const wins = windows.filter((w) => w.appId === appId);
          if (wins.length === 0) {
            openApp(appId);
            return;
          }
          const target = wins[wins.length - 1];
          const top = windows[windows.length - 1];
          if (!target.minimized && top?.id === target.id) {
            minimizeWindow(target.id);
          } else {
            minimizeWindow(target.id);
            focusWindow(target.id);
          }
        }}
        runningApps={windows.map((w) => w.appId)}
        pinnedApps={[
          'explorer',
          'sysmon',
          'media',
          'terminal',
          'notepad',
          'calculator',
          'paint',
          'viewer',
          'settings',
        ]}
      />

      <SnapLayoutsPopover
        ref={snapPopoverRef}
        targetWinId={snapTargetWinId}
        onApplyLayout={applySnapLayout}
        onClose={() => setSnapTargetWinId(null)}
      />

      <DockHoverPreview ref={dockPreviewRef} />
      <SelectionMarquee ref={marqueeRef} />
      <SnapPreviewOverlay ref={snapOverlayRef} />
    </>
  );
}
