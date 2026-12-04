import { describe, it, expect, vi, beforeEach } from 'vitest';
import { renderHook, waitFor, act } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import { useSystemStats, useProcessList, useTerminal, useToolScanner, useFileSystem } from './useTauri';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  convertFileSrc: (p: string) => p,
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async () => () => {}),
  emit: vi.fn(async () => {}),
  once: vi.fn(async () => () => {}),
}));

const mockInvoke = invoke as unknown as ReturnType<typeof vi.fn>;

describe('useTauri hooks', () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  describe('useSystemStats', () => {
    it('carga las estadísticas del sistema', async () => {
      const stats = {
        cpu: { global_usage: 42, per_core: [40, 44], core_count: 2 },
        memory: { total: 100, used: 50, free: 50, usage_percent: 50 },
      };
      mockInvoke.mockResolvedValue(stats);

      const { result } = renderHook(() => useSystemStats(100000));

      await waitFor(() => expect(result.current.loading).toBe(false));
      expect(result.current.stats).toEqual(stats);
      expect(mockInvoke).toHaveBeenCalledWith('get_system_info');
    });
  });

  describe('useProcessList', () => {
    it('carga la lista de procesos', async () => {
      const processes = [{ pid: 1, name: 'init', cpu_usage: 0.1, memory: 1024 }];
      mockInvoke.mockResolvedValue(processes);

      const { result } = renderHook(() => useProcessList(100000));

      await waitFor(() => expect(result.current.loading).toBe(false));
      expect(result.current.processes).toHaveLength(1);
      expect(result.current.processes[0].name).toBe('init');
    });

    it('mata un proceso y refresca la lista', async () => {
      mockInvoke.mockResolvedValue([]);
      const { result } = renderHook(() => useProcessList(100000));
      await waitFor(() => expect(result.current.loading).toBe(false));

      mockInvoke.mockResolvedValue(true);
      let killed = false;
      await act(async () => {
        killed = await result.current.killProcess(1234);
      });

      expect(killed).toBe(true);
      expect(mockInvoke).toHaveBeenCalledWith('kill_process', { pid: 1234 });
    });
  });

  describe('useTerminal', () => {
    it('crea una sesión de terminal', async () => {
      mockInvoke.mockResolvedValue('session-abc');
      const { result } = renderHook(() => useTerminal());

      let sessionId: string | null = null;
      await act(async () => {
        sessionId = await result.current.createSession({ shell: '/bin/bash', cols: 120, rows: 30 });
      });

      expect(sessionId).toBe('session-abc');
      expect(mockInvoke).toHaveBeenCalledWith('terminal_create', {
        shell: '/bin/bash',
        cols: 120,
        rows: 30,
      });
    });

    it('escribe datos en la sesión', async () => {
      mockInvoke.mockResolvedValue(undefined);
      const { result } = renderHook(() => useTerminal());

      await act(async () => {
        await result.current.write('s1', 'ls -la\n');
      });

      expect(mockInvoke).toHaveBeenCalledWith('terminal_write', { sessionId: 's1', data: 'ls -la\n' });
    });

    it('redimensiona la sesión', async () => {
      mockInvoke.mockResolvedValue(undefined);
      const { result } = renderHook(() => useTerminal());

      await act(async () => {
        await result.current.resize('s1', 100, 40);
      });

      expect(mockInvoke).toHaveBeenCalledWith('terminal_resize', { sessionId: 's1', cols: 100, rows: 40 });
    });

    it('cierra la sesión y la elimina de la lista', async () => {
      mockInvoke.mockResolvedValue(undefined);
      const { result } = renderHook(() => useTerminal());

      await act(async () => {
        await result.current.close('s1');
      });

      expect(mockInvoke).toHaveBeenCalledWith('terminal_close', { sessionId: 's1' });
      expect(result.current.sessions).toHaveLength(0);
    });

    it('obtiene el shell por defecto', async () => {
      mockInvoke.mockResolvedValue('/bin/zsh');
      const { result } = renderHook(() => useTerminal());

      let shell: string | null = null;
      await act(async () => {
        shell = await result.current.getDefaultShell();
      });

      expect(shell).toBe('/bin/zsh');
    });
  });

  describe('useToolScanner', () => {
    it('escanea el sistema', async () => {
      const scanResult = {
        tools: [{ name: 'git', is_installed: true }],
        categories: {},
        summary: { total_tools: 1, installed: 1, available_in_path: 1, by_category: {}, missing_recommended: [] },
        scanned_at: new Date().toISOString(),
        scan_duration_ms: 5,
      };
      mockInvoke.mockResolvedValue(scanResult);

      const { result } = renderHook(() => useToolScanner());

      let returned: any = null;
      await act(async () => {
        returned = await result.current.scan(false);
      });

      expect(returned).toEqual(scanResult);
      expect(mockInvoke).toHaveBeenCalledWith('scan_system_tools', { deep: false });
      expect(result.current.scanResult?.summary.total_tools).toBe(1);
    });

    it('marca el estado de scanning durante la ejecución', async () => {
      let resolveFn: (v: any) => void = () => {};
      mockInvoke.mockImplementation(() => new Promise((r) => (resolveFn = r)));

      const { result } = renderHook(() => useToolScanner());

      act(() => {
        result.current.scan(true);
      });
      await waitFor(() => expect(result.current.scanning).toBe(true));

      await act(async () => {
        resolveFn({ tools: [], categories: {}, summary: {}, scanned_at: '', scan_duration_ms: 0 });
      });
      await waitFor(() => expect(result.current.scanning).toBe(false));
    });
  });

  describe('useFileSystem', () => {
    it('lee un directorio', async () => {
      const entries = [{ name: 'file.txt', path: 'C:/file.txt', is_dir: false, size: 10 }];
      mockInvoke.mockResolvedValue(entries);

      const { result } = renderHook(() => useFileSystem());

      let returned: any = null;
      await act(async () => {
        returned = await result.current.readDir('C:/');
      });

      expect(returned).toHaveLength(1);
      expect(result.current.currentPath).toBe('C:/');
      expect(result.current.error).toBeNull();
    });

    it('captura el error cuando la ruta no existe', async () => {
      mockInvoke.mockRejectedValue(new Error('Path does not exist'));

      const { result } = renderHook(() => useFileSystem());

      await act(async () => {
        await result.current.readDir('/no/existe');
      });

      expect(result.current.error).toContain('Path does not exist');
      expect(result.current.entries).toHaveLength(0);
    });

    it('lista las unidades del sistema', async () => {
      mockInvoke.mockResolvedValue(['C:/', 'D:/']);
      const { result } = renderHook(() => useFileSystem());

      let drives: string[] = [];
      await act(async () => {
        drives = await result.current.getDrives();
      });

      expect(drives).toEqual(['C:/', 'D:/']);
    });

    it('escribe un archivo', async () => {
      mockInvoke.mockResolvedValue(undefined);
      const { result } = renderHook(() => useFileSystem());

      let ok = false;
      await act(async () => {
        ok = await result.current.writeFile('C:/test.txt', new Uint8Array([104, 105]));
      });

      expect(ok).toBe(true);
      expect(mockInvoke).toHaveBeenCalledWith('fs_write_file', {
        path: 'C:/test.txt',
        data: new Uint8Array([104, 105]),
      });
    });
  });
});

