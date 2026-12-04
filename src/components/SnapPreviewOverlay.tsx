import React, { useRef } from 'react';

interface SnapPreviewOverlayProps {
  ref: React.MutableRefObject<HTMLDivElement | null>;
}

export function SnapPreviewOverlay({ ref }: SnapPreviewOverlayProps) {
  const overlayRef = useRef<HTMLDivElement | null>(null);

  return (
    <div 
      ref={(el) => { ref.current = el; overlayRef.current = el; }}
      id="snap-preview-overlay"
    ></div>
  );
}

