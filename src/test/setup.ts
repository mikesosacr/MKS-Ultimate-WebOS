import '@testing-library/jest-dom';
import { afterEach, beforeEach, vi } from 'vitest';
import { cleanup } from '@testing-library/react';

// ─────────────────────────────────────────────────────────────────────────────
// Polyfill de localStorage
//
// Node >= 22 define un `localStorage` global experimental que lanza cuando no
// se pasa `--localstorage-file`. Ese global pisa al de jsdom y rompe el
// middleware `persist` de Zustand. Lo reemplazamos por una implementación
// en memoria antes de que cualquier módulo la capture.
// ─────────────────────────────────────────────────────────────────────────────
function createMemoryStorage(): Storage {
  let store = new Map<string, string>();

  return {
    get length() {
      return store.size;
    },
    clear() {
      store.clear();
    },
    getItem(key: string) {
      return store.has(key) ? store.get(key)! : null;
    },
    key(index: number) {
      return Array.from(store.keys())[index] ?? null;
    },
    removeItem(key: string) {
      store.delete(key);
    },
    setItem(key: string, value: string) {
      store.set(key, String(value));
    },
  };
}

const memoryStorage = createMemoryStorage();

for (const target of [globalThis, window]) {
  try {
    Object.defineProperty(target, 'localStorage', {
      value: memoryStorage,
      configurable: true,
      writable: true,
    });
  } catch {
    // Si no se puede redefinir (propiedad no configurable), se ignora.
  }
}

// El global `sessionStorage` suffers el mismo problema en Node >= 22.
try {
  Object.defineProperty(globalThis, 'sessionStorage', {
    value: createMemoryStorage(),
    configurable: true,
    writable: true,
  });
} catch {
  // ignore
}

beforeEach(() => {
  memoryStorage.clear();
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

// Mock del API de Tauri (no disponible en el navegador de test)
const mockInvoke = vi.fn(async (cmd: string) => {
  switch (cmd) {
    case 'terminal_get_default_shell':
      return '/bin/bash';
    case 'fs_get_drives':
      return ['C:/', 'D:/'];
    case 'config_get':
      return {
        theme: 'dark',
        accent: {
          id: 'zorin-blue',
          name: 'Azul Zorin',
          hex: '#0078d4',
          glow: 'rgba(56, 189, 248, 0.55)',
        },
        nightLight: { enabled: false, schedule: 'sunset', temperature: 3500, intensity: 0.5 },
        brightness: 100,
      };
    case 'get_system_info':
      return {
        cpu: { global_usage: 12.5, per_core: [10, 15], core_count: 2, frequency_mhz: 3600 },
        memory: { total: 16000000000, used: 8000000000, free: 8000000000, usage_percent: 50 },
        disks: [],
        networks: [],
        components: [],
        processes: [],
        uptime: 3600,
        load_average: { one: 0.5, five: 0.4, fifteen: 0.3 },
        timestamp: new Date().toISOString(),
      };
    case 'scan_system_tools':
      return {
        tools: [],
        categories: {},
        summary: {
          total_tools: 0,
          installed: 0,
          available_in_path: 0,
          by_category: {},
          missing_recommended: [],
        },
        scanned_at: new Date().toISOString(),
        scan_duration_ms: 10,
      };
    case 'ssh_list_hosts':
      return [];
    case 'browser_get_history':
      return [];
    case 'browser_get_bookmarks':
      return [];
    default:
      return null;
  }
});

vi.mock('@tauri-apps/api/core', () => ({
  invoke: mockInvoke,
  convertFileSrc: (path: string) => `asset://${path}`,
  Channel: class Channel<T> {
    private listeners: Array<(msg: T) => void> = [];
    onmessage(cb: (msg: T) => void) {
      this.listeners.push(cb);
    }
    emit(msg: T) {
      this.listeners.forEach((l) => l(msg));
    }
  },
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async () => () => {}),
  emit: vi.fn(async () => {}),
  once: vi.fn(async () => () => {}),
  TauriEvent: {},
}));

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: vi.fn(() => ({
    minimize: vi.fn(),
    maximize: vi.fn(),
    unmaximize: vi.fn(),
    close: vi.fn(),
    show: vi.fn(),
    hide: vi.fn(),
    setFocus: vi.fn(),
    setTitle: vi.fn(),
    setSize: vi.fn(),
    setPosition: vi.fn(),
    center: vi.fn(),
    isMaximized: vi.fn(async () => false),
    isFullscreen: vi.fn(async () => false),
    setFullscreen: vi.fn(),
    startDragging: vi.fn(),
  })),
  WebviewWindow: class WebviewWindow {
    static getByLabel = vi.fn();
    static getAll = vi.fn(async () => []);
  },
}));

vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: vi.fn(() => ({
    minimize: vi.fn(),
    maximize: vi.fn(),
    close: vi.fn(),
    show: vi.fn(),
    hide: vi.fn(),
    setFocus: vi.fn(),
    setTitle: vi.fn(),
    isMaximized: vi.fn(async () => false),
    isFullscreen: vi.fn(async () => false),
    setFullscreen: vi.fn(),
  })),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(async () => null),
  save: vi.fn(async () => null),
  message: vi.fn(async () => undefined),
  ask: vi.fn(async () => false),
  confirm: vi.fn(async () => false),
}));

vi.mock('@tauri-apps/plugin-fs', () => ({
  readDir: vi.fn(async () => []),
  readFile: vi.fn(async () => new Uint8Array()),
  writeFile: vi.fn(async () => undefined),
  createDir: vi.fn(async () => undefined),
  remove: vi.fn(async () => undefined),
  copyFile: vi.fn(async () => undefined),
  renameFile: vi.fn(async () => undefined),
  exists: vi.fn(async () => true),
  stat: vi.fn(async () => ({})),
  watch: vi.fn(async () => () => {}),
  BaseDirectory: {},
}));

vi.mock('@tauri-apps/plugin-store', () => ({
  store: vi.fn(async () => ({
    get: vi.fn(),
    set: vi.fn(),
    save: vi.fn(),
    delete: vi.fn(),
  })),
  getStore: vi.fn(async () => ({})),
}));

// jsdom no implementa estas APIs
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: vi.fn().mockImplementation((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: vi.fn(),
    removeListener: vi.fn(),
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
    dispatchEvent: vi.fn(),
  })),
});

Object.defineProperty(window, 'ResizeObserver', {
  writable: true,
  value: class ResizeObserver {
    observe = vi.fn();
    unobserve = vi.fn();
    disconnect = vi.fn();
  },
});

Object.defineProperty(window, 'scrollTo', {
  writable: true,
  value: vi.fn(),
});

if (!globalThis.URL.createObjectURL) {
  globalThis.URL.createObjectURL = vi.fn(() => 'blob:mock');
  globalThis.URL.revokeObjectURL = vi.fn();
}
