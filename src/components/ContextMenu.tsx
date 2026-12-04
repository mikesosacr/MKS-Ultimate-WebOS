import React, { useRef, useEffect } from 'react';

interface ContextMenuProps {
  ref: React.MutableRefObject<HTMLDivElement | null>;
  onCreateNote: () => void;
  onArrangeIcons: () => void;
  onToggleTheme: () => void;
  onOpenExplorer: () => void;
  onOpenSettings: () => void;
}

export function ContextMenu({ 
  ref, 
  onCreateNote, 
  onArrangeIcons, 
  onToggleTheme, 
  onOpenExplorer, 
  onOpenSettings 
}: ContextMenuProps) {
  const menuRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const handleClickOutside = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        menuRef.current.classList.remove('open');
      }
    };
    
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  const handleItemClick = (action: () => void) => {
    action();
    if (menuRef.current) menuRef.current.classList.remove('open');
  };

  return (
    <div 
      ref={(el) => { ref.current = el; menuRef.current = el; }}
      id="context-menu"
      role="menu"
      onClick={(e) => e.stopPropagation()}
    >
      <button 
        className="ctx-item"
        onClick={() => handleItemClick(onCreateNote)}
      >
        <span>Nueva nota en escritorio</span>
        <span className="text-[10px] opacity-70">.txt</span>
      </button>
      <button 
        className="ctx-item"
        onClick={() => handleItemClick(onArrangeIcons)}
      >
        <span>Organizar iconos</span>
      </button>
      <button 
        className="ctx-item"
        onClick={() => handleItemClick(onToggleTheme)}
      >
        <span>Cambiar tema Claro / Oscuro</span>
      </button>
      <div className="my-1 border-t" style={{ borderColor: 'var(--border-subtle)' }}></div>
      <button 
        className="ctx-item"
        onClick={() => handleItemClick(onOpenExplorer)}
      >
        <span>Abrir Explorador de Archivos</span>
      </button>
      <button 
        className="ctx-item"
        onClick={() => handleItemClick(onOpenSettings)}
      >
        <span>Personalización y Ajustes</span>
      </button>
    </div>
  );
}

