import React, { useRef, useState } from 'react';
import { SVG_ICONS } from '../utils/icons';

interface DockProps {
  onStartClick: () => void;
  onQuickSettingsClick: () => void;
  onAeroPeekHover: (active: boolean) => void;
  onAeroPeekClick: () => void;
  onDockItemClick: (appId: string) => void;
  runningApps: string[];
  pinnedApps: string[];
}

export function Dock({ 
  onStartClick, 
  onQuickSettingsClick, 
  onAeroPeekHover, 
  onAeroPeekClick, 
  onDockItemClick,
  runningApps,
  pinnedApps,
}: DockProps) {
  const [hoveredApp, setHoveredApp] = useState<string | null>(null);
  const previewRef = useRef<HTMLDivElement | null>(null);

  const allApps = Array.from(new Set([...pinnedApps, ...runningApps]));

  const isRunning = (appId: string) => runningApps.includes(appId);
  const isActive = (_appId: string) => false;

  const handleDockItemClick = (appId: string) => {
    onDockItemClick(appId);
  };

  const showPreview = (e: React.MouseEvent<HTMLButtonElement>, appId: string) => {
    setHoveredApp(appId);
    const preview = document.getElementById('dock-hover-preview');
    if (preview) {
      const rect = e.currentTarget.getBoundingClientRect();
      preview.style.display = 'block';
      const left = Math.max(10, Math.min(window.innerWidth - 270, rect.left + rect.width / 2 - 110));
      preview.style.left = `${left}px`;
    }
  };
  const hidePreview = () => {
    setHoveredApp(null);
    const preview = document.getElementById('dock-hover-preview');
    if (preview) preview.style.display = 'none';
  };

  // Descripción corta por app para el preview al pasar el cursor.
  const appDescriptions: Record<string, string> = {
    explorer: 'Archivos, unidades y PC real',
    sysmon: 'CPU, RAM, red y procesos',
    media: 'Web Audio API y archivos locales',
    terminal: 'Consola interactiva de comandos',
    notepad: 'Editor de texto .txt',
    calculator: 'Cálculo estándar',
    paint: 'Lienzo y exportación PNG',
    viewer: 'Imágenes con zoom y rotación',
    settings: 'Temas, acentos y brillo',
    clock: 'Reloj analógico y calendario',
  };

  return (
    <>
      <div id="mks-dock-wrapper">
        <nav id="mks-dock" aria-label="Dock de aplicaciones" onClick={(e) => e.stopPropagation()}>
          <button 
            id="start-orb-btn"
            onClick={onStartClick}
            title="Inicio — MKS Desktop Ultimate"
            aria-label="Abrir Menú de Inicio"
          >
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none">
              <rect x="3" y="4" width="8" height="7" rx="1.5" fill="#ffffff" />
              <rect x="13" y="3" width="8" height="8" rx="1.5" fill="#e0f2fe" />
              <rect x="3" y="13" width="8" height="8" rx="1.5" fill="#bae6fd" />
              <rect x="13" y="13" width="8" height="7" rx="1.5" fill="#ffffff" />
            </svg>
          </button>

          <div id="dock-apps-container" className="flex items-center gap-1">
            {allApps.map(appId => {
              const IconComponent = SVG_ICONS[appId as keyof typeof SVG_ICONS] || SVG_ICONS.explorer;
              const running = isRunning(appId);
              const active = isActive(appId);
              const meta = [
                { id: 'explorer', name: 'Explorador' },
                { id: 'sysmon', name: 'Monitor Sistema' },
                { id: 'media', name: 'Multimedia' },
                { id: 'terminal', name: 'Terminal MKS' },
                { id: 'notepad', name: 'Bloc de notas' },
                { id: 'calculator', name: 'Calculadora' },
                { id: 'paint', name: 'Paint' },
                { id: 'viewer', name: 'Visor Imágenes' },
                { id: 'clock', name: 'Reloj y Agenda' },
                { id: 'settings', name: 'Configuración' },
              ].find(m => m.id === appId) || { id: appId, name: appId };

              return (
                <button
                  key={appId}
                  className={`dock-item ${running ? 'running' : ''} ${active ? 'active-win' : ''}`}
                  onClick={() => handleDockItemClick(appId)}
                  onMouseEnter={(e) => showPreview(e, appId)}
                  onMouseLeave={hidePreview}
                  aria-label={meta.name}
                >
                  <div dangerouslySetInnerHTML={{ __html: IconComponent }} />
                </button>
              );
            })}
          </div>

          <div className="h-7 w-px mx-1" style={{ background: 'var(--border-subtle)' }}></div>

          <button 
            onClick={onQuickSettingsClick}
            className="px-2.5 py-1.5 rounded-xl text-right hover:opacity-90 transition"
            style={{ background: 'var(--surface-subtle)' }}
            title="Ajustes Rápidos"
          >
            <div id="tray-clock-time" className="text-[11px] font-semibold font-mono leading-tight"></div>
            <div id="tray-clock-date" className="text-[10px] leading-tight" style={{ color: 'var(--text-muted)' }}></div>
          </button>

          <button 
            id="aero-peek-btn"
            onMouseEnter={() => onAeroPeekHover(true)}
            onMouseLeave={() => onAeroPeekHover(false)}
            onClick={onAeroPeekClick}
            className="w-3.5 h-10 rounded-lg border transition"
            style={{ background: 'rgba(255, 255, 255, 0.25)', borderColor: 'rgba(255, 255, 255, 0.55)' }}
            title="Aero Peek (pasar cursor) / Minimizar todo (clic)"
          ></button>
        </nav>
      </div>

      <div 
        id="dock-hover-preview"
        ref={previewRef}
      >
        <div id="dock-preview-title" className="text-xs font-semibold truncate">{hoveredApp}</div>
        <div id="dock-preview-sub" className="text-[11px] mt-0.5" style={{ color: 'var(--text-muted)' }}>
          {hoveredApp
            ? `${
                runningApps.filter((w) => w === hoveredApp).length
              } ventana${
                runningApps.filter((w) => w === hoveredApp).length > 1 ? 's' : ''
              } abierta${
                runningApps.filter((w) => w === hoveredApp).length > 1 ? 's' : ''
              } · ${appDescriptions[hoveredApp] ?? 'Clic para abrir'}`
            : ''}
        </div>
      </div>
    </>
  );
}
