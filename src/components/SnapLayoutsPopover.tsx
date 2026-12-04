import React, { useRef, useEffect } from 'react';

interface SnapLayoutsPopoverProps {
  ref: React.MutableRefObject<HTMLDivElement | null>;
  targetWinId: string | null;
  onApplyLayout: (mode: string) => void;
  onClose: () => void;
}

export function SnapLayoutsPopover({ ref, targetWinId, onApplyLayout, onClose }: SnapLayoutsPopoverProps) {
  const popoverRef = useRef<HTMLDivElement | null>(null);
  const closeTimerRef = useRef<NodeJS.Timeout | null>(null);

  useEffect(() => {
    const popover = document.getElementById('snap-layouts-popover');
    if (popover) popoverRef.current = popover as HTMLDivElement;

    if (targetWinId) {
      // Position is set by the maximize button mouseEnter handler
      popoverRef.current?.classList.add('open');
    } else {
      popoverRef.current?.classList.remove('open');
    }
  }, [targetWinId]);

  const handleOptionClick = (mode: string) => {
    onApplyLayout(mode);
    onClose();
  };

  const handleMouseEnter = () => {
    if (closeTimerRef.current) {
      clearTimeout(closeTimerRef.current);
      closeTimerRef.current = null;
    }
  };

  const handleMouseLeave = () => {
    closeTimerRef.current = setTimeout(() => {
      onClose();
    }, 240);
  };

  return (
    <div
      ref={(el) => { ref.current = el; popoverRef.current = el; }}
      id="snap-layouts-popover"
      className="snap-layouts-popover"
      role="menu"
      aria-label="Diseños de ajuste de ventana"
      onMouseEnter={handleMouseEnter}
      onMouseLeave={handleMouseLeave}
    >
      <div
        className="snap-option"
        onClick={() => handleOptionClick('left')}
        title="Mitad izquierda"
      >
        <span className="hi"></span><span></span>
      </div>
      <div
        className="snap-option"
        onClick={() => handleOptionClick('right')}
        title="Mitad derecha"
      >
        <span></span><span className="hi"></span>
      </div>
      <div
        className="snap-option"
        style={{ gridTemplateColumns: '1fr 1fr', gridTemplateRows: '1fr 1fr' }}
        onClick={() => handleOptionClick('tl')}
        title="Cuadrante superior izquierdo"
      >
        <span className="hi"></span><span></span><span></span><span></span>
      </div>
      <div
        className="snap-option"
        style={{ gridTemplateColumns: '1fr 1fr', gridTemplateRows: '1fr 1fr' }}
        onClick={() => handleOptionClick('br')}
        title="Cuadrante inferior derecho"
      >
        <span></span><span></span><span></span><span className="hi"></span>
      </div>
      <div
        className="snap-option"
        style={{ gridTemplateColumns: '1fr 2fr' }}
        onClick={() => handleOptionClick('wide-right')}
        title="Panel lateral + principal"
      >
        <span></span><span className="hi"></span>
      </div>
      <div
        className="snap-option"
        style={{ gridTemplateColumns: '1fr' }}
        onClick={() => handleOptionClick('maximize')}
        title="Maximizar"
      >
        <span className="hi"></span>
      </div>
    </div>
  );
}

