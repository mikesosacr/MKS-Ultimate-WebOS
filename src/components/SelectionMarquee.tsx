import React, { useRef, useEffect } from 'react';

interface SelectionMarqueeProps {
  ref: React.MutableRefObject<HTMLDivElement | null>;
}

export function SelectionMarquee({ ref }: SelectionMarqueeProps) {
  const marqueeRef = useRef<HTMLDivElement | null>(null);
  const dragStateRef = useRef<{ startX: number; startY: number; active: boolean } | null>(null);

  useEffect(() => {
    const area = document.getElementById('desktop-area');
    const marquee = document.getElementById('selection-marquee');
    if (!area || !marquee) return;

    const handleMouseDown = (e: MouseEvent) => {
      if (e.button !== 0) return;
      if (e.target instanceof Element && (e.target.closest('.mks-window') || e.target.closest('.desktop-icon'))) return;

      // Close menus
      document.getElementById('start-menu')?.classList.remove('open');
      document.getElementById('quick-settings-panel')?.classList.remove('open');
      document.getElementById('context-menu')?.classList.remove('open');
      document.getElementById('snap-layouts-popover')?.classList.remove('open');

      // Clear selection
      window.dispatchEvent(new CustomEvent('clear-selection'));

      const startX = e.clientX;
      const startY = e.clientY;
      
      marquee.style.display = 'block';
      marquee.style.left = `${startX}px`;
      marquee.style.top = `${startY}px`;
      marquee.style.width = '0px';
      marquee.style.height = '0px';

      dragStateRef.current = { startX, startY, active: true };

      const handleMouseMove = (moveEvent: MouseEvent) => {
        if (!dragStateRef.current?.active) return;
        
        const curX = moveEvent.clientX;
        const curY = moveEvent.clientY;
        const left = Math.min(startX, curX);
        const top = Math.min(startY, curY);
        const width = Math.abs(curX - startX);
        const height = Math.abs(curY - startY);
        
        marquee.style.left = `${left}px`;
        marquee.style.top = `${top}px`;
        marquee.style.width = `${width}px`;
        marquee.style.height = `${height}px`;

        // Check which icons are inside the marquee
        const nextSel = new Set<string>();
        document.querySelectorAll('.desktop-icon').forEach(el => {
          const r = el.getBoundingClientRect();
          const hit = !(r.right < left || r.left > left + width || r.bottom < top || r.top > top + height);
          if (hit) nextSel.add(el.id);
        });
        
        window.dispatchEvent(new CustomEvent('update-selection', { detail: nextSel }));
      };

      const handleMouseUp = () => {
        marquee.style.display = 'none';
        dragStateRef.current = null;
        window.removeEventListener('mousemove', handleMouseMove);
        window.removeEventListener('mouseup', handleMouseUp);
      };

      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('mouseup', handleMouseUp);
    };

    area.addEventListener('mousedown', handleMouseDown);
    return () => area.removeEventListener('mousedown', handleMouseDown);
  }, []);

  return (
    <div 
      ref={(el) => { ref.current = el; marqueeRef.current = el; }}
      id="selection-marquee"
    ></div>
  );
}

