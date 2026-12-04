import { create } from 'zustand';
import { persist } from 'zustand/middleware';

interface AccentColor {
  id: string;
  name: string;
  hex: string;
  glow: string;
}

interface NightLightConfig {
  enabled: boolean;
  schedule: 'off' | 'sunset' | 'custom';
  temperature: number;
  intensity: number;
}

interface ConfigState {
  // Theme
  theme: 'light' | 'dark' | 'system';
  setTheme: (theme: 'light' | 'dark' | 'system') => void;
  
  // Accent
  accent: AccentColor;
  setAccent: (accent: AccentColor) => void;
  
  // Night Light
  nightLight: NightLightConfig;
  setNightLight: (enabled: boolean) => void;
  setNightLightConfig: (config: Partial<NightLightConfig>) => void;
  
  // Brightness
  brightness: number;
  setBrightness: (brightness: number) => void;
  
  // Animations
  animationsEnabled: boolean;
  setAnimationsEnabled: (enabled: boolean) => void;
  
  // Transparency
  transparencyEnabled: boolean;
  setTransparencyEnabled: (enabled: boolean) => void;
  
  // Blur
  blurEnabled: boolean;
  setBlurEnabled: (enabled: boolean) => void;
  
  // Corner radius
  cornerRadius: number;
  setCornerRadius: (radius: number) => void;
  
  // Dock
  dockPosition: 'bottom' | 'top' | 'left' | 'right';
  setDockPosition: (position: 'bottom' | 'top' | 'left' | 'right') => void;
  dockSize: number;
  setDockSize: (size: number) => void;
  dockAutohide: boolean;
  setDockAutohide: (autohide: boolean) => void;
  dockMagnification: boolean;
  setDockMagnification: (enabled: boolean) => void;
  dockMagnificationSize: number;
  setDockMagnificationSize: (size: number) => void;
  
  // Window management
  snapEnabled: boolean;
  setSnapEnabled: (enabled: boolean) => void;
  snapLayoutsEnabled: boolean;
  setSnapLayoutsEnabled: (enabled: boolean) => void;
  autoMaximize: boolean;
  setAutoMaximize: (enabled: boolean) => void;
  
  // Terminal
  terminal: {
    defaultShell: string;
    fontFamily: string;
    fontSize: number;
    fontLigatures: boolean;
    cursorStyle: 'block' | 'underline' | 'bar';
    cursorBlink: boolean;
    scrollbackLines: number;
    bellStyle: 'none' | 'visual' | 'audio' | 'both';
    theme: 'dark' | 'light' | 'solarized-dark' | 'solarized-light' | 'dracula' | 'nord' | 'custom';
    workingDirectory: string;
    envVars: Record<string, string>;
  };
  setTerminalConfig: (config: Partial<ConfigState['terminal']>) => void;
  
  // SSH
  sshHosts: Array<{
    id: string;
    name: string;
    host: string;
    port: number;
    username: string;
    authType: 'password' | 'key';
    password?: string;
    keyPath?: string;
    keyPassphrase?: string;
    keepaliveInterval?: number;
    timeout?: number;
    compression?: boolean;
    forwardAgent: boolean;
    forwardX11: boolean;
    jumpHost?: string;
    localForwards: Array<{ localPort: number; remoteHost: string; remotePort: number }>;
    remoteForwards: Array<{ localPort: number; remoteHost: string; remotePort: number }>;
    createdAt: string;
    lastConnected?: string;
  }>;
  addSshHost: (host: ConfigState['sshHosts'][0]) => void;
  removeSshHost: (id: string) => void;
  updateSshHost: (id: string, updates: Partial<ConfigState['sshHosts'][0]>) => void;
  
  // Browser
  browser: {
    homepage: string;
    searchEngine: string;
    defaultDownloadDir: string;
    blockPopups: boolean;
    blockThirdPartyCookies: boolean;
    enableJavaScript: boolean;
    enableWebGL: boolean;
    hardwareAcceleration: boolean;
    userAgent?: string;
    customHeaders: Record<string, string>;
    privacyMode: boolean;
    clearOnExit: {
      history: boolean;
      cookies: boolean;
      cache: boolean;
      downloads: boolean;
      formData: boolean;
      passwords: boolean;
      siteData: boolean;
    };
  };
  setBrowserConfig: (config: Partial<ConfigState['browser']>) => void;
  
  // File Manager
  fileManager: {
    defaultView: 'icons' | 'list' | 'details' | 'tiles' | 'compact';
    showHiddenFiles: boolean;
    showFileExtensions: boolean;
    singleClick: boolean;
    previewPane: boolean;
    detailsPane: boolean;
    sortBy: 'name' | 'size' | 'type' | 'modified' | 'created' | 'accessed';
    sortOrder: 'ascending' | 'descending';
    columnWidths: Record<string, number>;
    quickAccess: string[];
    excludedPatterns: string[];
  };
  setFileManagerConfig: (config: Partial<ConfigState['fileManager']>) => void;
  
  // System Monitor
  sysmon: {
    refreshIntervalMs: number;
    showInTray: boolean;
    trayShowCpu: boolean;
    trayShowMemory: boolean;
    trayShowNetwork: boolean;
    trayShowDisk: boolean;
    alertCpuThreshold: number;
    alertMemoryThreshold: number;
    alertDiskThreshold: number;
    alertTemperatureThreshold: number;
    historyDurationHours: number;
  };
  setSysMonConfig: (config: Partial<ConfigState['sysmon']>) => void;
  
  // Privacy
  telemetryEnabled: boolean;
  setTelemetryEnabled: (enabled: boolean) => void;
  crashReporting: boolean;
  setCrashReporting: (enabled: boolean) => void;
  
  // Advanced
  customCss?: string;
  setCustomCss: (css: string) => void;
  developerMode: boolean;
  setDeveloperMode: (enabled: boolean) => void;
  experimentalFeatures: boolean;
  setExperimentalFeatures: (enabled: boolean) => void;
  
  // Actions
  resetToDefaults: () => void;
  exportConfig: () => string;
  importConfig: (json: string) => void;
}

const defaultAccent: AccentColor = {
  id: 'zorin-blue',
  name: 'Azul Zorin',
  hex: '#0078d4',
  glow: 'rgba(56, 189, 248, 0.55)',
};

const defaultNightLight: NightLightConfig = {
  enabled: false,
  schedule: 'sunset',
  temperature: 3500,
  intensity: 0.5,
};

const defaultTerminal = {
  defaultShell: '',
  fontFamily: 'JetBrains Mono',
  fontSize: 13,
  fontLigatures: true,
  cursorStyle: 'block' as const,
  cursorBlink: true,
  scrollbackLines: 10000,
  bellStyle: 'visual' as const,
  theme: 'dark' as const,
  workingDirectory: '',
  envVars: {},
};

const defaultBrowser = {
  homepage: 'https://www.google.com',
  searchEngine: 'https://www.google.com/search?q={query}',
  defaultDownloadDir: '',
  blockPopups: true,
  blockThirdPartyCookies: true,
  enableJavaScript: true,
  enableWebGL: true,
  hardwareAcceleration: true,
  userAgent: undefined,
  customHeaders: {},
  privacyMode: false,
  clearOnExit: {
    history: false,
    cookies: false,
    cache: true,
    downloads: false,
    formData: false,
    passwords: false,
    siteData: false,
  },
};

const defaultFileManager = {
  defaultView: 'icons' as const,
  showHiddenFiles: false,
  showFileExtensions: true,
  singleClick: false,
  previewPane: false,
  detailsPane: false,
  sortBy: 'name' as const,
  sortOrder: 'ascending' as const,
  columnWidths: {},
  quickAccess: [],
  excludedPatterns: [
    '*.tmp', '*.log', '.git', 'node_modules', '__pycache__', 
    'target', '.DS_Store', 'Thumbs.db'
  ],
};

const defaultSysMon = {
  refreshIntervalMs: 1000,
  showInTray: true,
  trayShowCpu: true,
  trayShowMemory: true,
  trayShowNetwork: false,
  trayShowDisk: false,
  alertCpuThreshold: 90,
  alertMemoryThreshold: 90,
  alertDiskThreshold: 90,
  alertTemperatureThreshold: 85,
  historyDurationHours: 24,
};

export const useConfigStore = create<ConfigState>()(
  persist(
    (set, get) => ({
      // Theme
      theme: 'system',
      setTheme: (theme) => set({ theme }),
      
      // Accent
      accent: defaultAccent,
      setAccent: (accent) => {
        set({ accent });
        // Apply to CSS variables
        document.documentElement.style.setProperty('--accent', accent.hex);
        document.documentElement.style.setProperty('--accent-soft', accent.hex + '36');
        document.documentElement.style.setProperty('--accent-glow', accent.glow);
      },
      
      // Night Light
      nightLight: defaultNightLight,
      setNightLight: (enabled) => {
        const newConfig = { ...get().nightLight, enabled };
        set({ nightLight: newConfig });
        document.documentElement.style.setProperty('--night-light', enabled ? '1' : '0');
      },
      setNightLightConfig: (config) => {
        const newConfig = { ...get().nightLight, ...config };
        set({ nightLight: newConfig });
        if (config.enabled !== undefined) {
          document.documentElement.style.setProperty('--night-light', config.enabled ? '1' : '0');
        }
      },
      
      // Brightness
      brightness: 100,
      setBrightness: (brightness) => {
        const num = Math.max(45, Math.min(120, brightness));
        set({ brightness: num });
        document.documentElement.style.setProperty('--desktop-brightness', (num / 100).toFixed(2));
      },
      
      // Animations
      animationsEnabled: true,
      setAnimationsEnabled: (enabled) => set({ animationsEnabled: enabled }),
      
      // Transparency
      transparencyEnabled: true,
      setTransparencyEnabled: (enabled) => set({ transparencyEnabled: enabled }),
      
      // Blur
      blurEnabled: true,
      setBlurEnabled: (enabled) => set({ blurEnabled: enabled }),
      
      // Corner radius
      cornerRadius: 14,
      setCornerRadius: (radius) => {
        const num = Math.max(0, Math.min(32, radius));
        set({ cornerRadius: num });
        document.documentElement.style.setProperty('--radius-win', `${num}px`);
      },
      
      // Dock
      dockPosition: 'bottom',
      setDockPosition: (position) => set({ dockPosition: position }),
      dockSize: 48,
      setDockSize: (size) => set({ dockSize: Math.max(32, Math.min(80, size)) }),
      dockAutohide: false,
      setDockAutohide: (autohide) => set({ dockAutohide: autohide }),
      dockMagnification: true,
      setDockMagnification: (enabled) => set({ dockMagnification: enabled }),
      dockMagnificationSize: 64,
      setDockMagnificationSize: (size) => set({ dockMagnificationSize: Math.max(48, Math.min(96, size)) }),
      
      // Window management
      snapEnabled: true,
      setSnapEnabled: (enabled) => set({ snapEnabled: enabled }),
      snapLayoutsEnabled: true,
      setSnapLayoutsEnabled: (enabled) => set({ snapLayoutsEnabled: enabled }),
      autoMaximize: false,
      setAutoMaximize: (enabled) => set({ autoMaximize: enabled }),
      
      // Terminal
      terminal: defaultTerminal,
      setTerminalConfig: (config) => set({ terminal: { ...get().terminal, ...config } }),
      
      // SSH
      sshHosts: [],
      addSshHost: (host) => set({ sshHosts: [...get().sshHosts, host] }),
      removeSshHost: (id) => set({ sshHosts: get().sshHosts.filter(h => h.id !== id) }),
      updateSshHost: (id, updates) => set({ 
        sshHosts: get().sshHosts.map(h => h.id === id ? { ...h, ...updates } : h) 
      }),
      
      // Browser
      browser: defaultBrowser,
      setBrowserConfig: (config) => set({ browser: { ...get().browser, ...config } }),
      
      // File Manager
      fileManager: defaultFileManager,
      setFileManagerConfig: (config) => set({ fileManager: { ...get().fileManager, ...config } }),
      
      // System Monitor
      sysmon: defaultSysMon,
      setSysMonConfig: (config) => set({ sysmon: { ...get().sysmon, ...config } }),
      
      // Privacy
      telemetryEnabled: false,
      setTelemetryEnabled: (enabled) => set({ telemetryEnabled: enabled }),
      crashReporting: false,
      setCrashReporting: (enabled) => set({ crashReporting: enabled }),
      
      // Advanced
      customCss: undefined,
      setCustomCss: (css) => {
        set({ customCss: css });
        if (css) {
          let styleEl = document.getElementById('mks-custom-css');
          if (!styleEl) {
            styleEl = document.createElement('style');
            styleEl.id = 'mks-custom-css';
            document.head.appendChild(styleEl);
          }
          styleEl.textContent = css;
        } else {
          const styleEl = document.getElementById('mks-custom-css');
          if (styleEl) styleEl.remove();
        }
      },
      developerMode: false,
      setDeveloperMode: (enabled) => set({ developerMode: enabled }),
      experimentalFeatures: false,
      setExperimentalFeatures: (enabled) => set({ experimentalFeatures: enabled }),
      
      // Actions
      resetToDefaults: () => {
        set({
          theme: 'system',
          accent: defaultAccent,
          nightLight: defaultNightLight,
          brightness: 100,
          animationsEnabled: true,
          transparencyEnabled: true,
          blurEnabled: true,
          cornerRadius: 14,
          dockPosition: 'bottom',
          dockSize: 48,
          dockAutohide: false,
          dockMagnification: true,
          dockMagnificationSize: 64,
          snapEnabled: true,
          snapLayoutsEnabled: true,
          autoMaximize: false,
          terminal: defaultTerminal,
          sshHosts: [],
          browser: defaultBrowser,
          fileManager: defaultFileManager,
          sysmon: defaultSysMon,
          telemetryEnabled: false,
          crashReporting: false,
          customCss: undefined,
          developerMode: false,
          experimentalFeatures: false,
        });
        
        // Reset CSS variables
        document.documentElement.style.setProperty('--accent', defaultAccent.hex);
        document.documentElement.style.setProperty('--accent-soft', defaultAccent.hex + '36');
        document.documentElement.style.setProperty('--accent-glow', defaultAccent.glow);
        document.documentElement.style.setProperty('--night-light', '0');
        document.documentElement.style.setProperty('--desktop-brightness', '1');
        document.documentElement.style.setProperty('--radius-win', '14px');
      },
      
      exportConfig: () => {
        const state = get();
        const { 
          // Exclude functions
          setTheme, setAccent, setNightLight, setNightLightConfig, setBrightness,
          setAnimationsEnabled, setTransparencyEnabled, setBlurEnabled, setCornerRadius,
          setDockPosition, setDockSize, setDockAutohide, setDockMagnification, setDockMagnificationSize,
          setSnapEnabled, setSnapLayoutsEnabled, setAutoMaximize,
          setTerminalConfig, addSshHost, removeSshHost, updateSshHost,
          setBrowserConfig, setFileManagerConfig, setSysMonConfig,
          setTelemetryEnabled, setCrashReporting, setCustomCss, setDeveloperMode, setExperimentalFeatures,
          resetToDefaults, exportConfig, importConfig,
          ...config 
        } = state;
        return JSON.stringify(config, null, 2);
      },
      
      importConfig: (json) => {
        try {
          const config = JSON.parse(json);
          set(config);
          
          // Apply CSS variables
          if (config.accent) {
            document.documentElement.style.setProperty('--accent', config.accent.hex);
            document.documentElement.style.setProperty('--accent-soft', config.accent.hex + '36');
            document.documentElement.style.setProperty('--accent-glow', config.accent.glow);
          }
          if (config.nightLight) {
            document.documentElement.style.setProperty('--night-light', config.nightLight.enabled ? '1' : '0');
          }
          if (config.brightness) {
            document.documentElement.style.setProperty('--desktop-brightness', (config.brightness / 100).toFixed(2));
          }
          if (config.cornerRadius) {
            document.documentElement.style.setProperty('--radius-win', `${config.cornerRadius}px`);
          }
        } catch (e) {
          console.error('Failed to import config:', e);
        }
      },
    }),
    {
      name: 'mks-config',
      partialize: (state) => {
        const { 
          // Exclude functions
          setTheme, setAccent, setNightLight, setNightLightConfig, setBrightness,
          setAnimationsEnabled, setTransparencyEnabled, setBlurEnabled, setCornerRadius,
          setDockPosition, setDockSize, setDockAutohide, setDockMagnification, setDockMagnificationSize,
          setSnapEnabled, setSnapLayoutsEnabled, setAutoMaximize,
          setTerminalConfig, addSshHost, removeSshHost, updateSshHost,
          setBrowserConfig, setFileManagerConfig, setSysMonConfig,
          setTelemetryEnabled, setCrashReporting, setCustomCss, setDeveloperMode, setExperimentalFeatures,
          resetToDefaults, exportConfig, importConfig,
          ...config 
        } = state;
        return config;
      },
    }
  )
);