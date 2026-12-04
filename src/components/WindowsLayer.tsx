import React, { useRef, useEffect, useCallback, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { SVG_ICONS } from '../utils/icons';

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

interface WindowsLayerProps {
  windows: WindowState[];
  onFocus: (winId: string) => void;
  onMinimize: (winId: string) => void;
  onClose: (winId: string) => void;
  onDrag?: (e: React.MouseEvent, winId: string) => void;
}

export function WindowsLayer({ windows, onFocus, onMinimize, onClose }: WindowsLayerProps) {
  const [windowPositions, setWindowPositions] = useState<Map<string, { x: number; y: number }>>(new Map());
  const dragStateRef = useRef<{ winId: string; startX: number; startY: number; startWinX: number; startWinY: number; startW: number; startH: number; maximized: boolean } | null>(null);
  const resizeStateRef = useRef<{ winId: string; dir: string; startX: number; startY: number; startW: number; startH: number } | null>(null);
  const snapOverlayRef = useRef<HTMLDivElement | null>(null);

  // Initialize positions
  useEffect(() => {
    const newPositions = new Map<string, { x: number; y: number }>();
    windows.forEach(win => {
      newPositions.set(win.id, { x: win.x, y: win.y });
    });
    setWindowPositions(newPositions);
  }, [windows]);

  const handleTitlebarMouseDown = useCallback(
    (e: React.MouseEvent<HTMLDivElement>, win: WindowState) => {
      if (e.button !== 0) return;
      if (e.target instanceof HTMLButtonElement) return;

      onFocus(win.id);
    
    const startX = e.clientX;
    const startY = e.clientY;
    const maximized = win.maximized;
    
    dragStateRef.current = {
      winId: win.id,
      startX,
      startY,
      startWinX: win.x,
      startWinY: win.y,
      startW: win.w,
      startH: win.h,
      maximized,
    };

    // If maximized, restore first
    if (maximized && win.prevRect) {
      setWindowPositions(prev => {
        const next = new Map(prev);
        next.set(win.id, { x: win.prevRect!.x, y: win.prevRect!.y });
        return next;
      });
    }

    const handleMouseMove = (moveEvent: MouseEvent) => {
      if (!dragStateRef.current) return;
      const state = dragStateRef.current;
      
      const dx = moveEvent.clientX - state.startX;
      const dy = moveEvent.clientY - state.startY;
      
      const newX = Math.max(-state.startW + 80, Math.min(window.innerWidth - 80, state.startWinX + dx));
      const newY = Math.max(0, Math.min(window.innerHeight - 74 - 40, state.startWinY + dy));
      
      setWindowPositions(prev => {
        const next = new Map(prev);
        next.set(state.winId, { x: newX, y: newY });
        return next;
      });

      // Check for snap
      const snap = detectEdgeSnap(moveEvent.clientX, moveEvent.clientY);
      if (snapOverlayRef.current) {
        if (snap) {
          snapOverlayRef.current.style.display = 'block';
          snapOverlayRef.current.style.left = `${snap.rect.left}px`;
          snapOverlayRef.current.style.top = `${snap.rect.top}px`;
          snapOverlayRef.current.style.width = `${snap.rect.width}px`;
          snapOverlayRef.current.style.height = `${snap.rect.height}px`;
        } else {
          snapOverlayRef.current.style.display = 'none';
        }
      }
    };

    const handleMouseUp = (upEvent: MouseEvent) => {
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
      
      if (dragStateRef.current && snapOverlayRef.current) {
        const snap = detectEdgeSnap(upEvent.clientX, upEvent.clientY);
        snapOverlayRef.current.style.display = 'none';
        if (snap) {
          invoke('terminal_write', { sessionId: dragStateRef.current.winId, data: '' }).catch(() => {});
          // Apply snap layout via store
          window.dispatchEvent(new CustomEvent('apply-snap-layout', { detail: { winId: dragStateRef.current.winId, mode: snap.mode } }));
        }
      }
      
      dragStateRef.current = null;
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
  },
  [onFocus]);

  const handleResizeMouseDown = useCallback(
    (e: React.MouseEvent<HTMLDivElement>, win: WindowState, dir: string) => {
      e.stopPropagation();
      e.preventDefault();
      onFocus(win.id);
    
    resizeStateRef.current = {
      winId: win.id,
      dir,
      startX: e.clientX,
      startY: e.clientY,
      startW: win.w,
      startH: win.h,
    };

    const handleMouseMove = (moveEvent: MouseEvent) => {
      if (!resizeStateRef.current) return;
      const state = resizeStateRef.current;
      
      let newW = state.startW;
      let newH = state.startH;
      
      if (state.dir.includes('e')) {
        newW = Math.max(310, Math.min(window.innerWidth - win.x - 6, state.startW + (moveEvent.clientX - state.startX)));
      }
      if (state.dir.includes('s')) {
        newH = Math.max(220, Math.min(window.innerHeight - 74 - win.y - 6, state.startH + (moveEvent.clientY - state.startY)));
      }
      
      // Update window size via store
      window.dispatchEvent(new CustomEvent('resize-window', { detail: { winId: state.winId, w: newW, h: newH } }));
    };

    const handleMouseUp = () => {
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
      resizeStateRef.current = null;
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
  },
  [onFocus]);

  const detectEdgeSnap = (clientX: number, clientY: number) => {
    const b = { width: window.innerWidth, height: window.innerHeight - 74 };
    const edge = 18;
    const pad = 8;
    
    if (clientX <= edge && clientY <= edge * 1.4) {
      return { mode: 'tl', rect: { left: pad, top: pad, width: b.width / 2 - pad * 1.5, height: b.height / 2 - pad * 1.5 } };
    }
    if (clientX >= b.width - edge && clientY >= b.height - edge * 1.4) {
      return { mode: 'br', rect: { left: b.width / 2 + pad * 0.5, top: b.height / 2 + pad * 0.5, width: b.width / 2 - pad * 1.5, height: b.height / 2 - pad * 1.5 } };
    }
    if (clientX <= edge) {
      return { mode: 'left', rect: { left: pad, top: pad, width: b.width / 2 - pad * 1.5, height: b.height - pad * 2 } };
    }
    if (clientX >= b.width - edge) {
      return { mode: 'right', rect: { left: b.width / 2 + pad * 0.5, top: pad, width: b.width / 2 - pad * 1.5, height: b.height - pad * 2 } };
    }
    if (clientY <= edge) {
      return { mode: 'maximize', rect: { left: pad, top: pad, width: b.width - pad * 2, height: b.height - pad * 2 } };
    }
    return null;
  };

  // Snap overlay
  useEffect(() => {
    const overlay = document.getElementById('snap-preview-overlay');
    if (overlay) snapOverlayRef.current = overlay as HTMLDivElement;
  }, []);

  return (
    <div id="windows-layer">
      {windows
        .filter(w => !w.minimized)
        .sort((a, b) => a.z - b.z)
        .map(win => {
          const pos = windowPositions.get(win.id) || { x: win.x, y: win.y };
          const isActive = windows.length > 0 && windows[windows.length - 1].id === win.id;
          const IconComponent = SVG_ICONS[win.appId as keyof typeof SVG_ICONS] || SVG_ICONS.explorer;
          
          return (
            <div
              key={win.id}
              id={win.id}
              className={`mks-window ${isActive ? 'active' : ''}`}
              style={{
                left: `${pos.x}px`,
                top: `${pos.y}px`,
                width: `${win.w}px`,
                height: `${win.h}px`,
                zIndex: win.z,
                display: 'flex',
              }}
              onMouseDown={() => onFocus(win.id)}
              onTouchStart={() => onFocus(win.id)}
            >
              <div
                className="window-titlebar"
                onMouseDown={(e) => handleTitlebarMouseDown(e, win)}
                onDoubleClick={() => {
                  window.dispatchEvent(new CustomEvent('toggle-maximize', { detail: win.id }));
                }}
              >
                <div className="flex items-center gap-2 min-w-0">
                  <span className="w-5 h-5 shrink-0 flex items-center justify-center">
                    <div dangerouslySetInnerHTML={{ __html: IconComponent }} />
                  </span>
                  <span className="text-xs font-semibold truncate">{win.title}</span>
                </div>
                <div className="flex items-center gap-1" onMouseDown={e => e.stopPropagation()} onTouchStart={e => e.stopPropagation()}>
                  <button className="win-ctrl-btn" onClick={() => onMinimize(win.id)} title="Minimizar" aria-label="Minimizar">─</button>
                  <button 
                    className="win-ctrl-btn"
                    onMouseEnter={(e) => {
                      const popover = document.getElementById('snap-layouts-popover');
                      if (popover) {
                        const rect = e.currentTarget.getBoundingClientRect();
                        popover.style.top = `${Math.min(window.innerHeight - 175, rect.bottom + 6)}px`;
                        popover.style.left = `${Math.max(10, Math.min(window.innerWidth - 175, rect.right - 160))}px`;
                        popover.classList.add('open');
                        window.dispatchEvent(new CustomEvent('set-snap-target', { detail: win.id }));
                      }
                    }}
                    onMouseLeave={() => {
                      const popover = document.getElementById('snap-layouts-popover');
                      if (popover) {
                        setTimeout(() => popover.classList.remove('open'), 240);
                      }
                    }}
                    onClick={() => window.dispatchEvent(new CustomEvent('toggle-maximize', { detail: win.id }))}
                    title="Maximizar o Snap Layouts" 
                    aria-label="Maximizar"
                  >□</button>
                  <button className="win-ctrl-btn win-ctrl-close" onClick={() => onClose(win.id)} title="Cerrar" aria-label="Cerrar">✕</button>
                </div>
              </div>
              <div id={`${win.id}-body`} className="window-content">
                {/* App content will be rendered by the store */}
              </div>
              <div className="resize-handle resize-e" onMouseDown={(e) => handleResizeMouseDown(e, win, 'e')} />
              <div className="resize-handle resize-s" onMouseDown={(e) => handleResizeMouseDown(e, win, 's')} />
              <div className="resize-handle resize-se" onMouseDown={(e) => handleResizeMouseDown(e, win, 'se')} />
            </div>
          );
        })}
    </div>
  );
}

