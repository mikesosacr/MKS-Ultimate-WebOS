import React, { useRef, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { SVG_ICONS } from '../utils/icons';

interface StartMenuProps {
  ref: React.RefObject<HTMLAsideElement>;
  isOpen: boolean;
  onClose: (force?: boolean) => void;
  onAppClick: (appId: string) => void;
}

export function StartMenu({ ref, isOpen, onClose, onAppClick }: StartMenuProps) {
  const [searchQuery, setSearchQuery] = useState('');
  const searchInputRef = useRef<HTMLInputElement>(null);

  const apps = [
    { id: 'explorer', name: 'Explorador', desc: 'Archivos, unidades y PC real', icon: SVG_ICONS.explorer, pinned: true },
    { id: 'sysmon', name: 'Monitor Sistema', desc: 'CPU, RAM, red, batería y FPS', icon: SVG_ICONS.sysmon, pinned: true },
    { id: 'media', name: 'Multimedia', desc: 'Web Audio API, espectro y local', icon: SVG_ICONS.media, pinned: true },
    { id: 'terminal', name: 'Terminal MKS', desc: 'Consola interactiva de comandos', icon: SVG_ICONS.terminal, pinned: true },
    { id: 'notepad', name: 'Bloc de notas', desc: 'Editor de texto .txt', icon: SVG_ICONS.notepad, pinned: true },
    { id: 'calculator', name: 'Calculadora', desc: 'Cálculo científico y estándar', icon: SVG_ICONS.calculator, pinned: true },
    { id: 'paint', name: 'Paint', desc: 'Lienzo vectorial/raster y PNG', icon: SVG_ICONS.paint, pinned: true },
    { id: 'viewer', name: 'Visor Imágenes', desc: 'Zoom, rotación y galería', icon: SVG_ICONS.viewer, pinned: true },
    { id: 'clock', name: 'Reloj y Agenda', desc: 'Reloj analógico y calendario', icon: SVG_ICONS.clock, pinned: false },
    { id: 'settings', name: 'Configuración', desc: 'Temas, acentos, brillo y luz', icon: SVG_ICONS.settings, pinned: true },
  ];

  const filteredApps = apps.filter(app => 
    !searchQuery || 
    app.name.toLowerCase().includes(searchQuery.toLowerCase()) || 
    app.desc.toLowerCase().includes(searchQuery.toLowerCase())
  );

  useEffect(() => {
    if (isOpen) {
      setTimeout(() => searchInputRef.current?.focus(), 40);
    }
  }, [isOpen]);

  const handleAppClick = (appId: string) => {
    onAppClick(appId);
    onClose(false);
  };

  const handleSearchChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setSearchQuery(e.target.value);
  };

  if (!isOpen) return null;

  return (
    <aside 
      ref={ref}
      id="start-menu"
      className="open"
      aria-label="Menú de Inicio"
      onClick={(e) => e.stopPropagation()}
    >
      <div className="p-3.5 border-b flex items-center gap-3" style={{ borderColor: 'var(--border-subtle)' }}>
        <div className="w-9 h-9 rounded-xl flex items-center justify-center text-white font-bold shadow" style={{ background: 'var(--accent)' }}>MKS</div>
        <div className="relative flex-1">
          <input
            ref={searchInputRef}
            id="start-search-input"
            type="text"
            placeholder="Buscar aplicaciones o archivos en MKS..."
            value={searchQuery}
            onChange={handleSearchChange}
            className="w-full px-3.5 py-2 rounded-xl text-xs outline-none border"
            style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)', color: 'var(--text-main)' }}
            autoFocus
          />
        </div>
      </div>
      <div className="p-4 overflow-y-auto flex-1">
        <div className="flex items-center justify-between mb-2.5">
          <span className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-muted)' }}>Aplicaciones ancladas</span>
          <span className="text-[11px]" style={{ color: 'var(--text-muted)' }}>Zorin 18.1 + Aero</span>
        </div>
        <div id="start-menu-grid" className="grid grid-cols-2 sm:grid-cols-3 gap-2">
          {filteredApps.map(app => (
            <button
              key={app.id}
              onClick={() => handleAppClick(app.id)}
              className="p-2.5 rounded-xl flex items-center gap-2.5 text-left border transition hover:scale-[1.01]"
              style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)' }}
            >
              <div className="w-9 h-9 rounded-xl flex items-center justify-center shrink-0" style={{ background: 'var(--surface-hover)' }}>
                <div dangerouslySetInnerHTML={{ __html: app.icon }} />
              </div>
              <div className="min-w-0">
                <div className="text-xs font-semibold truncate">{app.name}</div>
                <div className="text-[10.5px] truncate" style={{ color: 'var(--text-muted)' }}>{app.desc}</div>
              </div>
            </button>
          ))}
        </div>
      </div>
      <div className="px-4 py-2.5 border-t flex items-center justify-between text-xs" style={{ borderColor: 'var(--border-subtle)', background: 'var(--surface-subtle)' }}>
        <div className="flex items-center gap-2.5">
          <span className="w-7 h-7 rounded-full flex items-center justify-center font-semibold text-white" style={{ background: 'var(--accent)' }}>U</span>
          <div>
            <div className="font-medium leading-tight">Usuario MKS</div>
            <div className="text-[10px]" style={{ color: 'var(--text-muted)' }}>Sesión local activa</div>
          </div>
        </div>
        <div className="flex items-center gap-1.5">
          <button 
            onClick={() => { onAppClick('settings'); onClose(false); }}
            className="px-2.5 py-1.5 rounded-lg text-xs font-medium hover:opacity-85"
            style={{ background: 'var(--surface-hover)' }}
          >
            Ajustes
          </button>
          <button 
            onClick={() => { 
              window.dispatchEvent(new CustomEvent('show-toast', { detail: { message: 'Sesión bloqueada en modo demostración local.', type: 'info' } }));
              onClose(false); 
            }}
            className="px-2.5 py-1.5 rounded-lg text-xs font-medium text-white bg-red-600/90 hover:bg-red-600"
          >
            Salir
          </button>
        </div>
      </div>
    </aside>
  );
}