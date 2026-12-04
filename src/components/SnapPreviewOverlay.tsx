import React, { useRef } from 'react';

interface SnapPreviewOverlayProps {
  ref: React.RefObject<HTMLDivElement>;
}

export function SnapPreviewOverlay({ ref }: SnapPreviewOverlayProps) {
  const overlayRef = useRef<HTMLDivElement>(null);

  return (
    <div 
      ref={(el) => { ref.current = el; overlayRef.current = el; }}
      id="snap-preview-overlay"
    ></div>
  );
}