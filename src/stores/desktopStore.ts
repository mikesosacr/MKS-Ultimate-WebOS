import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';

interface DesktopIcon {
  id: string;
  appId: string;
  label: string;
  x: number;
  y: number;
}

interface WindowState {
  id: string;
  appId: string;
  title: string;
  x: number;
  y: number;
  w: number;
  h: number;
  z: number;
  minimized: boolean;
  maximized: boolean;
  prevRect: { x: number; y: number; w: number; h: number } | null;
}

interface DesktopState {
  // Desktop icons
  desktopIcons: DesktopIcon[];
  selectedIcons: Set<string>;
  setSelectedIcons: (icons: Set<string>) => void;
  toggleIconSelection: (iconId: string, e: React.MouseEvent) => void;
  arrangeIcons: () => void;
  createDesktopNote: () => void;
  updateIconPosition: (iconId: string, x: number, y: number) => void;
  
  // Windows
  windows: WindowState[];
  zCounter: number;
  setZCounter: (z: number) => void;
  focusWindow: (winId: string) => void;
  minimizeWindow: (winId: string) => void;
  closeWindow: (winId: string) => void;
  openApp: (appId: string) => void;
  toggleMaximizeWindow: (winId: string) => void;
  updateWindowPosition: (winId: string, x: number, y: number) => void;
  updateWindowSize: (winId: string, w: number, h: number) => void;
  setWindowMinimized: (winId: string, minimized: boolean) => void;
  setWindowMaximized: (winId: string, maximized: boolean, prevRect?: { x: number; y: number; w: number; h: number }) => void;
  
  // Snap
  snapTargetWinId: string | null;
  setSnapTargetWinId: (id: string | null) => void;
  applySnapLayout: (mode: string) => void;
  
  // Aero Peek
  aeroPeekActive: boolean;
  setAeroPeekActive: (active: boolean) => void;
}

const initialIcons: DesktopIcon[] = [
  { id: 'ico-explorer', appId: 'explorer', label: 'Explorador', x: 18, y: 18 },
  { id: 'ico-sysmon', appId: 'sysmon', label: 'Monitor Sistema', x: 18, y: 118 },
  { id: 'ico-media', appId: 'media', label: 'Multimedia', x: 18, y: 218 },
  { id: 'ico-terminal', appId: 'terminal', label: 'Terminal MKS', x: 18, y: 318 },
  { id: 'ico-notepad', appId: 'notepad', label: 'Bloc de notas', x: 18, y: 418 },
  { id: 'ico-paint', appId: 'paint', label: 'Paint', x: 122, y: 18 },
  { id: 'ico-calc', appId: 'calculator', label: 'Calculadora', x: 122, y: 118 },
  { id: 'ico-viewer', appId: 'viewer', label: 'Visor Imágenes', x: 122, y: 218 },
  { id: 'ico-clock', appId: 'clock', label: 'Reloj / Calendario', x: 122, y: 318 },
  { id: 'ico-settings', appId: 'settings', label: 'Configuración', x: 122, y: 418 },
];

const defaultWindowSizes: Record<string, [number, number]> = {
  explorer: [760, 480],
  sysmon: [680, 470],
  media: [640, 450],
  terminal: [660, 410],
  notepad: [560, 410],
  calculator: [340, 450],
  paint: [740, 500],
  viewer: [640, 460],
  settings: [720, 480],
  clock: [620, 420],
};

const appMeta: Record<string, { name: string; desc: string }> = {
  explorer: { name: 'Explorador', desc: 'Archivos, unidades y PC real' },
  sysmon: { name: 'Monitor Sistema', desc: 'CPU, RAM, red, batería y FPS' },
  media: { name: 'Multimedia', desc: 'Web Audio API, espectro y local' },
  terminal: { name: 'Terminal MKS', desc: 'Consola interactiva de comandos' },
  notepad: { name: 'Bloc de notas', desc: 'Editor de texto .txt' },
  calculator: { name: 'Calculadora', desc: 'Cálculo científico y estándar' },
  paint: { name: 'Paint', desc: 'Lienzo vectorial/raster y PNG' },
  viewer: { name: 'Visor Imágenes', desc: 'Zoom, rotación y galería' },
  clock: { name: 'Reloj y Agenda', desc: 'Reloj analógico y calendario' },
  settings: { name: 'Configuración', desc: 'Temas, acentos, brillo y luz' },
};

export const useDesktopStore = create<DesktopState>()(
  subscribeWithSelector((set, get) => ({
    // Desktop icons
    desktopIcons: initialIcons,
    selectedIcons: new Set<string>(),
    
    setSelectedIcons: (icons) => set({ selectedIcons: icons }),
    
    toggleIconSelection: (iconId, e) => {
      const { selectedIcons } = get();
      const newSelected = new Set(selectedIcons);
      if (e.ctrlKey || e.metaKey) {
        if (newSelected.has(iconId)) {
          newSelected.delete(iconId);
        } else {
          newSelected.add(iconId);
        }
      } else if (e.shiftKey) {
        // Range selection would need anchor icon
        newSelected.clear();
        newSelected.add(iconId);
      } else {
        newSelected.clear();
        newSelected.add(iconId);
      }
      set({ selectedIcons: newSelected });
    },
    
    arrangeIcons: () => {
      const { desktopIcons } = get();
      const area = document.getElementById('desktop-area');
      const maxH = Math.max(220, (area?.clientHeight || window.innerHeight - 74) - 20);
      const stepY = 100;
      const stepX = 104;
      let col = 0;
      let row = 0;
      
      const newIcons = desktopIcons.map(ic => {
        const y = 18 + row * stepY;
        if (y + 88 > maxH) {
          col += 1;
          row = 0;
        }
        const newIcon = { ...ic, x: 18 + col * stepX, y: 18 + row * stepY };
        row += 1;
        return newIcon;
      });
      
      set({ desktopIcons: newIcons });
      window.dispatchEvent(new CustomEvent('show-toast', { detail: { message: 'Iconos del escritorio organizados.', type: 'info' } }));
    },
    
    createDesktopNote: () => {
      const name = `Nota_${new Date().toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit', second: '2-digit' }).replace(/:/g, '-')}.txt`;
      window.dispatchEvent(new CustomEvent('open-app', { detail: 'notepad' }));
      window.dispatchEvent(new CustomEvent('show-toast', { detail: { message: `Creado ${name} en Escritorio.`, type: 'info' } }));
    },
    
    updateIconPosition: (iconId, x, y) => {
      const { desktopIcons } = get();
      const area = document.getElementById('desktop-area');
      const maxX = Math.max(20, (area?.clientWidth || window.innerWidth) - 102);
      const maxY = Math.max(20, (area?.clientHeight || window.innerHeight - 74) - 96);
      
      const newIcons = desktopIcons.map(ic => 
        ic.id === iconId 
          ? { ...ic, x: Math.max(8, Math.min(maxX, x)), y: Math.max(8, Math.min(maxY, y)) }
          : ic
      );
      set({ desktopIcons: newIcons });
    },
    
    // Windows
    windows: [],
    zCounter: 30,
    
    setZCounter: (z) => set({ zCounter: z }),
    
    focusWindow: (winId) => {
      const { windows, zCounter } = get();
      const win = windows.find(w => w.id === winId);
      if (!win) return;
      
      const newZ = zCounter + 1;
      const newWindows = windows.map(w => ({
        ...w,
        z: w.id === winId ? newZ : w.z,
      }));
      
      set({ windows: newWindows, zCounter: newZ });
    },
    
    minimizeWindow: (winId) => {
      const { windows } = get();
      const newWindows = windows.map(w => 
        w.id === winId ? { ...w, minimized: true } : w
      );
      set({ windows: newWindows });
    },
    
    closeWindow: (winId) => {
      const { windows } = get();
      const newWindows = windows.filter(w => w.id !== winId);
      set({ windows: newWindows });
    },
    
    openApp: async (appId) => {
      const { windows, zCounter } = get();
      const meta = appMeta[appId];
      if (!meta) return;
      
      // Check for singleton apps
      const singletonApps = ['sysmon', 'settings', 'clock'];
      if (singletonApps.includes(appId)) {
        const existing = windows.find(w => w.appId === appId);
        if (existing) {
          const newWindows = windows.map(w => 
            w.id === existing.id ? { ...w, minimized: false } : w
          );
          set({ windows: newWindows });
          get().focusWindow(existing.id);
          return;
        }
      }
      
      const bounds = { width: window.innerWidth, height: window.innerHeight - 74 };
      const offset = (windows.length % 7) * 24;
      const [dw, dh] = defaultWindowSizes[appId] || [620, 440];
      const w = Math.min(dw, bounds.width - 20);
      const h = Math.min(dh, bounds.height - 20);
      const x = Math.max(10, Math.min(bounds.width - w - 10, 70 + offset));
      const y = Math.max(10, Math.min(bounds.height - h - 10, 34 + offset));
      
      const winId = `win-${appId}-${Date.now()}-${Math.floor(Math.random() * 999)}`;
      const newZ = zCounter + 1;
      
      const newWin: WindowState = {
        id: winId,
        appId,
        title: meta.name,
        x, y, w, h,
        z: newZ,
        minimized: false,
        maximized: false,
        prevRect: null,
      };
      
      set({ 
        windows: [...windows, newWin], 
        zCounter: newZ 
      });
      
      // Emit event for app content mounting
      window.dispatchEvent(new CustomEvent('mount-app-content', { detail: { winId, appId } }));
    },
    
    toggleMaximizeWindow: (winId) => {
      const { windows } = get();
      const win = windows.find(w => w.id === winId);
      if (!win) return;
      
      const bounds = { width: window.innerWidth, height: window.innerHeight - 74 };
      
      const newWindows = windows.map(w => {
        if (w.id !== winId) return w;
        
        if (!w.maximized) {
          return {
            ...w,
            prevRect: { x: w.x, y: w.y, w: w.w, h: w.h },
            x: 6,
            y: 6,
            w: Math.max(300, bounds.width - 12),
            h: Math.max(220, bounds.height - 12),
            maximized: true,
          };
        } else if (w.prevRect) {
          return {
            ...w,
            x: w.prevRect.x,
            y: w.prevRect.y,
            w: w.prevRect.w,
            h: w.prevRect.h,
            maximized: false,
            prevRect: null,
          };
        }
        return w;
      });
      
      set({ windows: newWindows });
    },
    
    updateWindowPosition: (winId, x, y) => {
      const { windows } = get();
      const newWindows = windows.map(w => 
        w.id === winId ? { ...w, x, y } : w
      );
      set({ windows: newWindows });
    },
    
    updateWindowSize: (winId, w, h) => {
      const { windows } = get();
      const newWindows = windows.map(win => 
        win.id === winId ? { ...win, w, h, maximized: false } : win
      );
      set({ windows: newWindows });
    },
    
    setWindowMinimized: (winId, minimized) => {
      const { windows } = get();
      const newWindows = windows.map(w => 
        w.id === winId ? { ...w, minimized } : w
      );
      set({ windows: newWindows });
    },
    
    setWindowMaximized: (winId, maximized, prevRect) => {
      const { windows } = get();
      const newWindows = windows.map((w) => {
        if (w.id !== winId) return w;
        if (maximized && !w.maximized) {
          return {
            ...w,
            prevRect: prevRect ?? { x: w.x, y: w.y, w: w.w, h: w.h },
            maximized: true,
          };
        }
        if (!maximized && w.prevRect) {
          return {
            ...w,
            x: w.prevRect.x,
            y: w.prevRect.y,
            w: w.prevRect.w,
            h: w.prevRect.h,
            maximized: false,
            prevRect: null,
          };
        }
        return w;
      });
      set({ windows: newWindows });
    },
    
    // Snap
    snapTargetWinId: null,
    setSnapTargetWinId: (id) => set({ snapTargetWinId: id }),
    
    applySnapLayout: (mode) => {
      const { snapTargetWinId, windows } = get();
      if (!snapTargetWinId) return;
      
      const win = windows.find(w => w.id === snapTargetWinId);
      if (!win) return;
      
      const b = { width: window.innerWidth, height: window.innerHeight - 74 };
      const pad = 8;
      const usableW = b.width - pad * 2;
      const usableH = b.height - pad * 2;
      
      if (!win.prevRect) {
        set({ 
          windows: windows.map(w => 
            w.id === snapTargetWinId ? { ...w, prevRect: { x: w.x, y: w.y, w: w.w, h: w.h } } : w
          )
        });
      }
      
      const layouts: Record<string, { x: number; y: number; w: number; h: number }> = {
        left: { x: pad, y: pad, w: Math.floor(usableW / 2) - 4, h: usableH },
        right: { x: pad + Math.floor(usableW / 2) + 4, y: pad, w: Math.floor(usableW / 2) - 4, h: usableH },
        tl: { x: pad, y: pad, w: Math.floor(usableW / 2) - 4, h: Math.floor(usableH / 2) - 4 },
        br: { x: pad + Math.floor(usableW / 2) + 4, y: pad + Math.floor(usableH / 2) + 4, w: Math.floor(usableW / 2) - 4, h: Math.floor(usableH / 2) - 4 },
        'wide-right': { x: pad + Math.floor(usableW * 0.32) + 4, y: pad, w: Math.floor(usableW * 0.68) - 4, h: usableH },
        maximize: { x: pad, y: pad, w: usableW, h: usableH },
      };
      
      const target = layouts[mode] || layouts.maximize;
      
      const newWindows = windows.map(w => {
        if (w.id !== snapTargetWinId) return w;
        return {
          ...w,
          x: target.x,
          y: target.y,
          w: Math.max(300, target.w),
          h: Math.max(220, target.h),
          maximized: mode === 'maximize',
        };
      });
      
      set({ windows: newWindows, snapTargetWinId: null });
      get().focusWindow(snapTargetWinId);
    },
    
    // Aero Peek
    aeroPeekActive: false,
    setAeroPeekActive: (active) => set({ aeroPeekActive: active }),
  }))
);