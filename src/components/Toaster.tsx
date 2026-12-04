import React, { useState, useEffect, useCallback } from 'react';

interface Toast {
  id: string;
  message: string;
  type: 'info' | 'warn' | 'error' | 'success';
  duration?: number;
}

export function Toaster() {
  const [toasts, setToasts] = useState<Toast[]>([]);

  useEffect(() => {
    const handleShowToast = (e: CustomEvent) => {
      const { message, type = 'info', duration = 3400 } = e.detail;
      const id = Math.random().toString(36).substr(2, 9);
      setToasts(prev => [...prev, { id, message, type, duration }]);
    };

    window.addEventListener('show-toast', handleShowToast as EventListener);
    return () => window.removeEventListener('show-toast', handleShowToast as EventListener);
  }, []);

  const removeToast = useCallback((id: string) => {
    setToasts(prev => prev.filter(t => t.id !== id));
  }, []);

  useEffect(() => {
    toasts.forEach(toast => {
      if (toast.duration) {
        setTimeout(() => removeToast(toast.id), toast.duration);
      }
    });
  }, [toasts, removeToast]);

  const getDotColor = (type: Toast['type']) => {
    switch (type) {
      case 'warn': return '#f59e0b';
      case 'error': return '#ef4444';
      case 'success': return '#22c55e';
      default: return 'var(--accent)';
    }
  };

  return (
    <div id="toast-container" style={{ position: 'fixed', top: '16px', right: '16px', zIndex: 110, display: 'flex', flexDirection: 'column', gap: '8px', pointerEvents: 'none' }}>
      {toasts.map(toast => (
        <div
          key={toast.id}
          className="mks-toast"
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: '10px',
            maxWidth: '340px',
            padding: '12px 16px',
            borderRadius: '14px',
            background: 'var(--glass-bg)',
            backdropFilter: 'blur(22px)',
            border: '1px solid var(--glass-border)',
            boxShadow: '0 14px 34px rgba(0, 0, 0, 0.35)',
            fontSize: '12.5px',
            color: 'var(--text-main)',
            pointerEvents: 'auto',
            animation: 'slideUp 0.2s ease-out',
          }}
        >
          <span 
            className="w-2.5 h-2.5 rounded-full shrink-0"
            style={{ background: getDotColor(toast.type) }}
          />
          <span className="leading-snug">{toast.message}</span>
        </div>
      ))}
    </div>
  );
}