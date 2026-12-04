// Tauri API hooks for React components

import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { LogicalPosition, LogicalSize } from '@tauri-apps/api/dpi';

// ─────────────────────────────────────────────────────────────────────────────
// GENERIC INVOKE HOOK
// ─────────────────────────────────────────────────────────────────────────────

export function useTauriCommand<TArgs extends Record<string, any>, TResult>(
  command: string
) {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [data, setData] = useState<TResult | null>(null);

  const execute = useCallback(async (args: TArgs): Promise<TResult | null> => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<TResult>(command, args);
      setData(result);
      return result;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Unknown error';
      setError(message);
      return null;
    } finally {
      setLoading(false);
    }
  }, [command]);
  const reset = useCallback(() => {
    setData(null);
    setError(null);
    setLoading(false);
  }, []);

  return { execute, loading, error, data, reset };
}

// ─────────────────────────────────────────────────────────────────────────────
// SYSTEM INFO HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export function useSystemStats(intervalMs = 1000) {
  const [stats, setStats] = useState<any>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let mounted = true;
    
    const fetchStats = async () => {
      try {
        const result = await invoke<any>('get_system_info');
        if (mounted) setStats(result);
      } catch (e) {
        console.error('Failed to get system stats:', e);
      } finally {
        if (mounted) setLoading(false);
      }
    };

    fetchStats();
    const interval = setInterval(fetchStats, intervalMs);
    
    return () => {
      mounted = false;
      clearInterval(interval);
    };
  }, [intervalMs]);

  return { stats, loading };
}

export function useProcessList(intervalMs = 2000) {
  const [processes, setProcesses] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  const fetchProcesses = useCallback(async () => {
    try {
      const result = await invoke<any[]>('get_process_list');
      setProcesses(result);
    } catch (e) {
      console.error('Failed to get processes:', e);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    let mounted = true;

    const initialFetch = async () => {
      try {
        const result = await invoke<any[]>('get_process_list');
        if (mounted) setProcesses(result);
      } catch (e) {
        console.error('Failed to get processes:', e);
      } finally {
        if (mounted) setLoading(false);
      }
    };
    initialFetch();
    const interval = setInterval(() => {
      if (mounted) void fetchProcesses();
    }, intervalMs);

    return () => {
      mounted = false;
      clearInterval(interval);
    };
  }, [intervalMs, fetchProcesses]);

  const killProcess = useCallback(
    async (pid: number) => {
      try {
        await invoke('kill_process', { pid });
        await fetchProcesses();
        return true;
      } catch (e) {
        console.error('Failed to kill process:', e);
        return false;
      }
    },
    [fetchProcesses],
  );

  return { processes, loading, killProcess };
}

// ─────────────────────────────────────────────────────────────────────────────
// TERMINAL HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export interface TerminalSession {
  id: string;
  shell: string;
  cwd: string;
  cols: number;
  rows: number;
  pid?: number;
  createdAt: string;
}

export function useTerminal() {
  const [sessions, setSessions] = useState<TerminalSession[]>([]);
  const [output, setOutput] = useState<Map<string, string>>(new Map());

  const createSession = useCallback(async (options?: {
    shell?: string;
    cwd?: string;
    cols?: number;
    rows?: number;
  }): Promise<string | null> => {
    try {
      const sessionId = await invoke<string>('terminal_create', options);
      // Las sesiones las gestiona el backend; escuchamos sus eventos.
      return sessionId;
    } catch (e) {
      console.error('Failed to create terminal:', e);
      return null;
    }
  }, []);

  const write = useCallback(async (sessionId: string, data: string) => {
    try {
      await invoke('terminal_write', { sessionId, data });
    } catch (e) {
      console.error('Failed to write to terminal:', e);
    }
  }, []);

  const resize = useCallback(async (sessionId: string, cols: number, rows: number) => {
    try {
      await invoke('terminal_resize', { sessionId, cols, rows });
    } catch (e) {
      console.error('Failed to resize terminal:', e);
    }
  }, []);

  const close = useCallback(async (sessionId: string) => {
    try {
      await invoke('terminal_close', { sessionId });
      setSessions(prev => prev.filter(s => s.id !== sessionId));
      setOutput(prev => {
        const next = new Map(prev);
        next.delete(sessionId);
        return next;
      });
    } catch (e) {
      console.error('Failed to close terminal:', e);
    }
  }, []);

  const listSessions = useCallback(async () => {
    try {
      const result = await invoke<TerminalSession[]>('terminal_list_sessions');
      setSessions(result);
      return result;
    } catch (e) {
      console.error('Failed to list sessions:', e);
      return [];
    }
  }, []);
  const getDefaultShell = useCallback(async () => {
    try {
      return await invoke<string>('terminal_get_default_shell');
    } catch (e) {
      console.error('Failed to get default shell:', e);
      return 'bash';
    }
  }, []);

  // Listen for terminal output events
  useEffect(() => {
    const unlisten = listen('terminal-output', (event) => {
      const { sessionId, messageType, data } = event.payload as any;
      if (messageType === 'Output') {
        setOutput(prev => {
          const next = new Map(prev);
          next.set(sessionId, (next.get(sessionId) || '') + data);
          return next;
        });
      }
    });

    const unlistenClosed = listen('terminal-closed', (event) => {
      const sessionId = event.payload as string;
      setSessions(prev => prev.filter(s => s.id !== sessionId));
      setOutput(prev => {
        const next = new Map(prev);
        next.delete(sessionId);
        return next;
      });
    });

    return () => {
      unlisten.then(fn => fn());
      unlistenClosed.then(fn => fn());
    };
  }, []);

  return {
    sessions,
    output,
    createSession,
    write,
    resize,
    close,
    listSessions,
    getDefaultShell,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// SSH HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export interface SshHost {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  authType: 'password' | 'key';
  password?: string;
  keyPath?: string;
  keyPassphrase?: string;
  status: 'disconnected' | 'connecting' | 'connected' | 'error';
  lastConnected?: string;
  fingerprint?: string;
}

export interface SshSession {
  id: string;
  hostId: string;
  status: 'active' | 'idle' | 'closed' | 'error';
  createdAt: string;
  lastActivity: string;
}

export function useSsh() {
  const [hosts, setHosts] = useState<SshHost[]>([]);
  const [sessions] = useState<SshSession[]>([]);

  const listHosts = useCallback(async () => {
    try {
      const result = await invoke<SshHost[]>('ssh_list_hosts');
      setHosts(result);
      return result;
    } catch (e) {
      console.error('Failed to list SSH hosts:', e);
      return [];
    }
  }, []);

  const addHost = useCallback(async (config: Omit<SshHost, 'id' | 'status' | 'lastConnected' | 'fingerprint'>) => {
    try {
      const id = await invoke<string>('ssh_add_host', config);
      await listHosts();
      return id;
    } catch (e) {
      console.error('Failed to add SSH host:', e);
      return null;
    }
  }, [listHosts]);

  const removeHost = useCallback(async (hostId: string) => {
    try {
      await invoke('ssh_remove_host', { hostId });
      await listHosts();
    } catch (e) {
      console.error('Failed to remove SSH host:', e);
    }
  }, [listHosts]);

  const connect = useCallback(async (hostId: string) => {
    try {
      const sessionId = await invoke<string>('ssh_connect', { hostId });
      await listHosts(); // Refresh status
      return sessionId;
    } catch (e) {
      console.error('Failed to connect SSH:', e);
      return null;
    }
  }, [listHosts]);

  const disconnect = useCallback(async (sessionId: string) => {
    try {
      await invoke('ssh_disconnect', { sessionId });
      await listHosts();
    } catch (e) {
      console.error('Failed to disconnect SSH:', e);
    }
  }, [listHosts]);

  const execCommand = useCallback(async (sessionId: string, command: string) => {
    try {
      return await invoke<[string, string, number]>('ssh_exec_command', { sessionId, command });
    } catch (e) {
      console.error('Failed to exec SSH command:', e);
      return null;
    }
  }, []);

  const sftpList = useCallback(async (sessionId: string, path: string) => {
    try {
      return await invoke<any[]>('ssh_sftp_list', { sessionId, path });
    } catch (e) {
      console.error('Failed to list SFTP:', e);
      return [];
    }
  }, []);

  const sftpRead = useCallback(async (sessionId: string, path: string) => {
    try {
      return await invoke<Uint8Array>('ssh_sftp_read', { sessionId, path });
    } catch (e) {
      console.error('Failed to read SFTP file:', e);
      return null;
    }
  }, []);

  const sftpWrite = useCallback(async (sessionId: string, path: string, data: Uint8Array) => {
    try {
      await invoke('ssh_sftp_write', { sessionId, path, data });
      return true;
    } catch (e) {
      console.error('Failed to write SFTP file:', e);
      return false;
    }
  }, []);

  const sftpDownload = useCallback(async (sessionId: string, remotePath: string, localPath: string) => {
    try {
      await invoke('ssh_sftp_download', { sessionId, remotePath, localPath });
      return true;
    } catch (e) {
      console.error('Failed to download SFTP file:', e);
      return false;
    }
  }, []);

  const sftpUpload = useCallback(async (sessionId: string, localPath: string, remotePath: string) => {
    try {
      await invoke('ssh_sftp_upload', { sessionId, localPath, remotePath });
      return true;
    } catch (e) {
      console.error('Failed to upload SFTP file:', e);
      return false;
    }
  }, []);

  const testConnection = useCallback(async (config: Omit<SshHost, 'id' | 'status' | 'lastConnected' | 'fingerprint'>) => {
    try {
      return await invoke<boolean>('ssh_test_connection', config);
    } catch (e) {
      console.error('Failed to test SSH connection:', e);
      return false;
    }
  }, []);

  return {
    hosts,
    sessions,
    listHosts,
    addHost,
    removeHost,
    connect,
    disconnect,
    execCommand,
    sftpList,
    sftpRead,
    sftpWrite,
    sftpDownload,
    sftpUpload,
    testConnection,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// TOOL SCANNER HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export interface ToolInfo {
  name: string;
  displayName: string;
  category: string;
  version?: string;
  path?: string;
  description: string;
  homepage?: string;
  installCommand?: string;
  detectedAt: string;
  isInstalled: boolean;
  isAvailable: boolean;
  capabilities: string[];
}

export function useToolScanner() {
  const [scanResult, setScanResult] = useState<{
    tools: ToolInfo[];
    categories: Record<string, ToolInfo[]>;
    summary: any;
    scannedAt: string;
    scanDurationMs: number;
  } | null>(null);
  const [scanning, setScanning] = useState(false);

  const scan = useCallback(async (deep = false) => {
    setScanning(true);
    try {
      const result = await invoke<any>('scan_system_tools', { deep });
      setScanResult(result);
      return result;
    } catch (e) {
      console.error('Failed to scan tools:', e);
      return null;
    } finally {
      setScanning(false);
    }
  }, []);

  const getTool = useCallback(async (toolName: string) => {
    try {
      return await invoke<any>('get_tool_info', { toolName });
    } catch (e) {
      console.error('Failed to get tool info:', e);
      return null;
    }
  }, []);

  const launchTool = useCallback(async (toolName: string, args: string[]) => {
    try {
      return await invoke<number>('launch_tool', { toolName, args });
    } catch (e) {
      console.error('Failed to launch tool:', e);
      return null;
    }
  }, []);

  const installTool = useCallback(async (toolName: string) => {
    try {
      return await invoke<any>('install_tool', { toolName });
    } catch (e) {
      console.error('Failed to install tool:', e);
      return null;
    }
  }, []);

  return {
    scanResult,
    scanning,
    scan,
    getTool,
    launchTool,
    installTool,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// FILE SYSTEM HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export interface FileEntry {
  name: string;
  path: string;
  isDir: boolean;
  isSymlink: boolean;
  size: number;
  mimeType?: string;
  modified: string;
  accessed: string;
  created: string;
  permissions?: string;
  owner?: string;
}

export function useFileSystem() {
  const [currentPath, setCurrentPath] = useState<string>('');
  const [entries, setEntries] = useState<FileEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const readDir = useCallback(async (path: string) => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<FileEntry[]>('fs_read_dir', { path });
      setEntries(result);
      setCurrentPath(path);
      return result;
    } catch (e) {
      const message = e instanceof Error ? e.message : 'Failed to read directory';
      setError(message);
      return [];
    } finally {
      setLoading(false);
    }
  }, []);

  const readFile = useCallback(async (path: string) => {
    try {
      return await invoke<Uint8Array>('fs_read_file', { path });
    } catch (e) {
      console.error('Failed to read file:', e);
      return null;
    }
  }, []);

  const writeFile = useCallback(async (path: string, data: Uint8Array) => {
    try {
      await invoke('fs_write_file', { path, data });
      return true;
    } catch (e) {
      console.error('Failed to write file:', e);
      return false;
    }
  }, []);

  const createDir = useCallback(async (path: string) => {
    try {
      await invoke('fs_create_dir', { path });
      return true;
    } catch (e) {
      console.error('Failed to create directory:', e);
      return false;
    }
  }, []);

  const remove = useCallback(async (path: string, recursive = false) => {
    try {
      await invoke('fs_remove', { path, recursive });
      return true;
    } catch (e) {
      console.error('Failed to remove:', e);
      return false;
    }
  }, []);

  const copy = useCallback(async (from: string, to: string) => {
    try {
      await invoke('fs_copy', { from, to });
      return true;
    } catch (e) {
      console.error('Failed to copy:', e);
      return false;
    }
  }, []);

  const move = useCallback(async (from: string, to: string) => {
    try {
      await invoke('fs_move', { from, to });
      return true;
    } catch (e) {
      console.error('Failed to move:', e);
      return false;
    }
  }, []);

  const metadata = useCallback(async (path: string) => {
    try {
      return await invoke<any>('fs_metadata', { path });
    } catch (e) {
      console.error('Failed to get metadata:', e);
      return null;
    }
  }, []);

  const search = useCallback(async (root: string, pattern: string) => {
    try {
      return await invoke<FileEntry[]>('fs_search', { root, pattern });
    } catch (e) {
      console.error('Failed to search:', e);
      return [];
    }
  }, []);

  const getDrives = useCallback(async () => {
    try {
      return await invoke<string[]>('fs_get_drives');
    } catch (e) {
      console.error('Failed to get drives:', e);
      return [];
    }
  }, []);

  const mountNetwork = useCallback(async (
    server: string,
    share: string,
    mountPoint: string,
    username?: string,
    password?: string
  ) => {
    try {
      await invoke('fs_mount_network', { server, share, mountPoint, username, password });
      return true;
    } catch (e) {
      console.error('Failed to mount network:', e);
      return false;
    }
  }, []);

  return {
    currentPath,
    entries,
    loading,
    error,
    readDir,
    readFile,
    writeFile,
    createDir,
    remove,
    copy,
    move,
    metadata,
    search,
    getDrives,
    mountNetwork,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// BROWSER HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export interface BrowserTab {
  id: string;
  title: string;
  url: string;
  favicon?: string;
  isActive: boolean;
  isLoading: boolean;
  canGoBack: boolean;
  canGoForward: boolean;
  createdAt: string;
  lastAccessed: string;
}

export function useBrowser() {
  const [tabs, setTabs] = useState<BrowserTab[]>([]);
  const [history, setHistory] = useState<any[]>([]);
  const [bookmarks, setBookmarks] = useState<any[]>([]);

  const createTab = useCallback(async (url?: string) => {
    try {
      const tabId = await invoke<string>('browser_create_tab', { url });
      return tabId;
    } catch (e) {
      console.error('Failed to create browser tab:', e);
      return null;
    }
  }, []);

  const closeTab = useCallback(async (tabId: string) => {
    try {
      await invoke('browser_close_tab', { tabId });
      setTabs(prev => prev.filter(t => t.id !== tabId));
    } catch (e) {
      console.error('Failed to close browser tab:', e);
    }
  }, []);

  const navigate = useCallback(async (tabId: string, url: string) => {
    try {
      await invoke('browser_navigate', { tabId, url });
    } catch (e) {
      console.error('Failed to navigate:', e);
    }
  }, []);

  const getHistory = useCallback(async (limit = 100) => {
    try {
      const result = await invoke<any[]>('browser_get_history', { limit });
      setHistory(result);
      return result;
    } catch (e) {
      console.error('Failed to get history:', e);
      return [];
    }
  }, []);

  const clearHistory = useCallback(async () => {
    try {
      await invoke('browser_clear_history');
      setHistory([]);
    } catch (e) {
      console.error('Failed to clear history:', e);
    }
  }, []);

  const getBookmarks = useCallback(async () => {
    try {
      const result = await invoke<any[]>('browser_get_bookmarks');
      setBookmarks(result);
      return result;
    } catch (e) {
      console.error('Failed to get bookmarks:', e);
      return [];
    }
  }, []);

  const addBookmark = useCallback(async (title: string, url: string) => {
    try {
      await invoke('browser_add_bookmark', { title, url });
      await getBookmarks();
    } catch (e) {
      console.error('Failed to add bookmark:', e);
    }
  }, [getBookmarks]);

  return {
    tabs,
    history,
    bookmarks,
    createTab,
    closeTab,
    navigate,
    getHistory,
    clearHistory,
    getBookmarks,
    addBookmark,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// INSTALLER HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export interface InstallTarget {
  name: string;
  version: string;
  description: string;
  author: string;
  license: string;
  homepage: string;
  executable: string;
  icon?: string;
  resources: string[];
  dependencies: string[];
  postInstallScript?: string;
  uninstallScript?: string;
  createDesktopShortcut: boolean;
  createStartMenuShortcut: boolean;
  registerProtocols: string[];
  fileAssociations: any[];
}

export function useInstaller() {
  const [progress] = useState<{
    stage: string;
    progress: number;
    message: string;
  } | null>(null);

  const createWindowsInstaller = useCallback(async (target: InstallTarget, outputDir: string) => {
    try {
      const result = await invoke<string>('installer_create_windows', { target, outputDir });
      return result;
    } catch (e) {
      console.error('Failed to create Windows installer:', e);
      return null;
    }
  }, []);

  const createLinuxInstaller = useCallback(async (target: InstallTarget, format: string, outputDir: string) => {
    try {
      const result = await invoke<string>('installer_create_linux', { target, format, outputDir });
      return result;
    } catch (e) {
      console.error('Failed to create Linux installer:', e);
      return null;
    }
  }, []);

  const createMacosInstaller = useCallback(async (target: InstallTarget, outputDir: string) => {
    try {
      const result = await invoke<string>('installer_create_macos', { target, outputDir });
      return result;
    } catch (e) {
      console.error('Failed to create macOS installer:', e);
      return null;
    }
  }, []);

  const deployToVps = useCallback(async (sshSessionId: string, remotePath: string, installScript: string) => {
    try {
      await invoke('installer_deploy_to_vps', { sshSessionId, remotePath, installScript });
      return true;
    } catch (e) {
      console.error('Failed to deploy to VPS:', e);
      return false;
    }
  }, []);

  return {
    progress,
    createWindowsInstaller,
    createLinuxInstaller,
    createMacosInstaller,
    deployToVps,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// CONFIG HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export interface AppConfig {
  theme: 'light' | 'dark' | 'system';
  accent: { id: string; name: string; hex: string; glow: string };
  nightLight: { enabled: boolean; schedule: string; temperature: number; intensity: number };
  brightness: number;
  // ... other config fields
}

export function useConfig() {
  const [config, setConfigState] = useState<AppConfig | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const loadConfig = async () => {
      try {
        const result = await invoke<AppConfig>('config_get');
        setConfigState(result);
      } catch (e) {
        console.error('Failed to load config:', e);
      } finally {
        setLoading(false);
      }
    };
    loadConfig();
  }, []);

  const updateConfig = useCallback(async (updates: Partial<AppConfig>) => {
    try {
      const result = await invoke<AppConfig>('config_update', { updates });
      setConfigState(result);
      return result;
    } catch (e) {
      console.error('Failed to update config:', e);
      return null;
    }
  }, []);

  return { config, loading, updateConfig };
}

// ─────────────────────────────────────────────────────────────────────────────
// UTILITY HOOKS
// ─────────────────────────────────────────────────────────────────────────────

export function useToast() {
  const showToast = useCallback((message: string, type: 'info' | 'warn' | 'error' | 'success' = 'info', duration = 3400) => {
    window.dispatchEvent(new CustomEvent('show-toast', { detail: { message, type, duration } }));
  }, []);

  return { showToast };
}

export function useWindow() {
  const window = getCurrentWindow();
  
  const minimize = useCallback(() => window.minimize(), [window]);
  const maximize = useCallback(() => window.maximize(), [window]);
  const close = useCallback(() => window.close(), [window]);
  const setFullscreen = useCallback((fullscreen: boolean) => window.setFullscreen(fullscreen), [window]);
  const setTitle = useCallback((title: string) => window.setTitle(title), [window]);
  const setSize = useCallback(
    (width: number, height: number) => window.setSize(new LogicalSize(width, height)),
    [window],
  );
  const setPosition = useCallback(
    (x: number, y: number) => window.setPosition(new LogicalPosition(x, y)),
    [window],
  );
  const center = useCallback(() => window.center(), [window]);
  const focus = useCallback(() => window.setFocus(), [window]);
  const show = useCallback(() => window.show(), [window]);
  const hide = useCallback(() => window.hide(), [window]);

  return { window, minimize, maximize, close, setFullscreen, setTitle, setSize, setPosition, center, focus, show, hide };
}

export function useClipboard() {
  const writeText = useCallback(async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch (e) {
      console.error('Failed to write clipboard:', e);
      return false;
    }
  }, []);

  const readText = useCallback(async () => {
    try {
      return await navigator.clipboard.readText();
    } catch (e) {
      console.error('Failed to read clipboard:', e);
      return '';
    }
  }, []);

  return { writeText, readText };
}

export function useNotifications() {
  const requestPermission = useCallback(async () => {
    if ('Notification' in window) {
      return await Notification.requestPermission();
    }
    return 'denied';
  }, []);

  const show = useCallback(async (title: string, options?: NotificationOptions) => {
    if ('Notification' in window && Notification.permission === 'granted') {
      return new Notification(title, options);
    }
    return null;
  }, []);

  return { requestPermission, show };
}


