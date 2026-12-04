import React, { useRef } from 'react';

interface DockHoverPreviewProps {
  ref: React.MutableRefObject<HTMLDivElement | null>;
}

export function DockHoverPreview({ ref }: DockHoverPreviewProps) {
  const previewRef = useRef<HTMLDivElement | null>(null);

  return (
    <div 
      ref={(el) => { ref.current = el; previewRef.current = el; }}
      id="dock-hover-preview"
    >
      <div id="dock-preview-title" className="text-xs font-semibold truncate"></div>
      <div id="dock-preview-sub" className="text-[11px] mt-0.5" style={{ color: 'var(--text-muted)' }}></div>
    </div>
  );
}

