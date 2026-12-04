import React, { useRef, useCallback } from 'react';
import { SVG_ICONS } from '../utils/icons';

interface DesktopIcon {
  id: string;
  appId: string;
  label: string;
  x: number;
  y: number;
}

interface DesktopIconsProps {
  icons: DesktopIcon[];
  selectedIcons: Set<string>;
  onIconClick: (iconId: string, e: React.MouseEvent) => void;
  onIconDoubleClick: (appId: string) => void;
  onIconDrag?: (iconId: string, dx: number, dy: number) => void;
}

export function DesktopIcons({ icons, selectedIcons, onIconClick, onIconDoubleClick, onIconDrag }: DesktopIconsProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const dragStateRef = useRef<{ iconIds: string[]; startPositions: Map<string, { x: number; y: number }>; clientX: number; clientY: number } | null>(null);

  const handleMouseDown = useCallback(
    (e: React.MouseEvent<HTMLDivElement>, icon: DesktopIcon) => {
      if (e.button !== 0) return;
      e.stopPropagation();
      e.preventDefault();

      // Selección del icono (soporta Ctrl/Shift para multi-selección).
      onIconClick(icon.id, e);

      const isSelected = selectedIcons.has(icon.id);
      const iconIds = isSelected ? Array.from(selectedIcons) : [icon.id];

      const startPositions = new Map<string, { x: number; y: number }>();
      iconIds.forEach((id) => {
        const ic = icons.find((i) => i.id === id);
        if (ic) startPositions.set(id, { x: ic.x, y: ic.y });
      });

      dragStateRef.current = {
        iconIds,
        startPositions,
        clientX: e.clientX,
        clientY: e.clientY,
      };

      const handleMouseMove = (moveEvent: MouseEvent) => {
        if (!dragStateRef.current) return;

        const dx = moveEvent.clientX - dragStateRef.current.clientX;
        const dy = moveEvent.clientY - dragStateRef.current.clientY;

        dragStateRef.current.iconIds.forEach((id) => {
          const startPos = dragStateRef.current!.startPositions.get(id);
          if (startPos && onIconDrag) {
            onIconDrag(id, dx, dy);
          }
        });
      };

      const handleMouseUp = () => {
        window.removeEventListener('mousemove', handleMouseMove);
        window.removeEventListener('mouseup', handleMouseUp);
        dragStateRef.current = null;
      };

      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('mouseup', handleMouseUp);
    },
    [icons, selectedIcons, onIconClick, onIconDrag],
  );

  const handleDoubleClick = useCallback((e: React.MouseEvent<HTMLDivElement>, appId: string) => {
    e.stopPropagation();
    onIconDoubleClick(appId);
  }, [onIconDoubleClick]);

  return (
    <div 
      ref={containerRef}
      id="desktop-icons-container"
      onContextMenu={(e) => e.preventDefault()}
    >
      {icons.map(icon => {
        const isSelected = selectedIcons.has(icon.id);
        const IconComponent = SVG_ICONS[icon.appId as keyof typeof SVG_ICONS] || SVG_ICONS.explorer;
        
        return (
          <div
            key={icon.id}
            id={icon.id}
            className={`desktop-icon ${isSelected ? 'selected' : ''}`}
            style={{ left: `${icon.x}px`, top: `${icon.y}px` }}
            onMouseDown={(e) => handleMouseDown(e, icon)}
            onDoubleClick={(e) => handleDoubleClick(e, icon.appId)}
            onTouchStart={(e) => {
              const touch = e.touches[0];
              const mouseEvent = new MouseEvent('mousedown', {
                clientX: touch.clientX,
                clientY: touch.clientY,
                button: 0,
              });
              handleMouseDown(mouseEvent as unknown as React.MouseEvent<HTMLDivElement>, icon);
            }}
          >
            <div className="w-11 h-11 rounded-2xl flex items-center justify-center shadow" 
                 style={{ background: 'rgba(15, 23, 42, 0.36)', backdropFilter: 'blur(8px)', border: '1px solid rgba(255,255,255,0.28)' }}>
              <div dangerouslySetInnerHTML={{ __html: IconComponent }} />
            </div>
            <span className="desktop-icon-label">{icon.label}</span>
          </div>
        );
      })}
    </div>
  );
}
