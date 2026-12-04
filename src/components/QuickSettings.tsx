import React, { useRef, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface QuickSettingsProps {
  ref: React.RefObject<HTMLAsideElement>;
  isOpen: boolean;
  onClose: (force?: boolean) => void;
  onThemeToggle: () => void;
  onNightLightToggle: () => void;
  onBrightnessChange: (value: number) => void;
  onAeroPeekToggle: (active: boolean) => void;
  onAccentChange: (accent: any) => void;
  theme: string;
  accent: any;
  nightLight: boolean;
  brightness: number;
}

export function QuickSettings({
  ref,
  isOpen,
  onClose,
  onThemeToggle,
  onNightLightToggle,
  onBrightnessChange,
  onAeroPeekToggle,
  onAccentChange,
  theme,
  accent,
  nightLight,
  brightness,
}: QuickSettingsProps) {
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

  const handleBrightnessInput = (e: React.ChangeEvent<HTMLInputElement>) => {
    const value = parseInt(e.target.value, 10);
    onBrightnessChange(value);
  };

  const handleAccentClick = (a: typeof accents[0]) => {
    onAccentChange(a);
  };

  if (!isOpen) return null;

  return (
    <aside 
      ref={ref}
      id="quick-settings-panel"
      className="open"
      aria-label="Centro de Ajustes Rápidos"
      onClick={(e) => e.stopPropagation()}
    >
      <div className="flex items-center justify-between">
        <span className="text-sm font-semibold">Ajustes Rápidos</span>
        <span id="qs-network-badge" className="text-[11px] px-2 py-0.5 rounded-full font-medium" style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}>
          En línea
        </span>
      </div>

      <div className="grid grid-cols-2 gap-2">
        <button 
          onClick={onThemeToggle}
          className="p-3 rounded-xl text-left border transition flex flex-col gap-1"
          style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)' }}
        >
          <span className="text-xs font-semibold">Tema Visual</span>
          <span id="qs-theme-label" className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
            {theme === 'dark' ? 'Modo Oscuro activo' : 'Modo Claro activo'}
          </span>
        </button>
        <button 
          onClick={onNightLightToggle}
          className="p-3 rounded-xl text-left border transition flex flex-col gap-1"
          style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)' }}
        >
          <span className="text-xs font-semibold">Luz Nocturna</span>
          <span id="qs-night-label" className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
            {nightLight ? 'Activada (cálida)' : 'Desactivada'}
          </span>
        </button>
        <button 
          onClick={() => onAeroPeekToggle(!nightLight)} // Using nightLight as proxy for peek state
          className="p-3 rounded-xl text-left border transition flex flex-col gap-1"
          style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)' }}
        >
          <span className="text-xs font-semibold">Aero Peek</span>
          <span id="qs-peek-label" className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
            Vista previa de escritorio
          </span>
        </button>
        <button 
          onClick={() => { 
            window.dispatchEvent(new CustomEvent('open-app', { detail: 'sysmon' }));
            onClose(false);
          }}
          className="p-3 rounded-xl text-left border transition flex flex-col gap-1"
          style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)' }}
        >
          <span className="text-xs font-semibold">Monitor CPU/RAM</span>
          <span className="text-[11px]" style={{ color: 'var(--text-muted)' }}>Ver telemetría</span>
        </button>
      </div>

      <div className="p-3 rounded-xl border" style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)' }}>
        <div className="flex justify-between text-xs mb-1.5">
          <span className="font-medium">Brillo del escritorio</span>
          <span id="qs-brightness-val" className="font-mono">{brightness}%</span>
        </div>
        <input 
          id="qs-brightness-slider"
          type="range"
          min="45"
          max="120"
          value={brightness}
          onChange={handleBrightnessInput}
          className="mks-slider"
        />
      </div>

      <div className="p-3 rounded-xl border" style={{ background: 'var(--surface-subtle)', borderColor: 'var(--border-subtle)' }}>
        <div className="text-xs font-medium mb-2">Color de acento</div>
        <div className="grid grid-cols-4 gap-2" id="qs-accent-swatches">
          {accents.map(a => (
            <button
              key={a.id}
              onClick={() => handleAccentClick(a)}
              className={`h-8 rounded-lg flex items-center justify-center text-[11px] font-semibold text-white border transition ${accent.id === a.id ? 'scale-105 ring-2 ring-white' : 'opacity-85 hover:opacity-100'}`}
              style={{ background: a.hex, borderColor: 'rgba(255,255,255,0.45)' }}
              title={a.name}
            >
              {accent.id === a.id ? '✓' : ''}
            </button>
          ))}
        </div>
      </div>
    </aside>
  );
}