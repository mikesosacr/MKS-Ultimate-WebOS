import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { Toaster } from './Toaster';
import { Dock } from './Dock';
import { SVG_ICONS } from '../utils/icons';

describe('Toaster', () => {
  it('renderiza el contenedor de toasts', () => {
    render(<Toaster />);
    expect(document.getElementById('toast-container')).toBeInTheDocument();
  });

  it('muestra un toast al despachar el evento show-toast', async () => {
    render(<Toaster />);

    window.dispatchEvent(
      new CustomEvent('show-toast', {
        detail: { message: 'Hola desde MKS', type: 'success', duration: 5000 },
      }),
    );

    expect(await screen.findByText('Hola desde MKS')).toBeInTheDocument();
  });

  it('remueve el toast después del timeout', async () => {
    render(<Toaster />);

    window.dispatchEvent(
      new CustomEvent('show-toast', {
        detail: { message: 'Temporal', type: 'info', duration: 800 },
      }),
    );

    expect(await screen.findByText('Temporal')).toBeInTheDocument();

    // Espera real (no fake timers) para que el setTimeout del store dispare.
    await waitFor(
      () => {
        expect(screen.queryByText('Temporal')).not.toBeInTheDocument();
      },
      { timeout: 4000 },
    );
  });
});

describe('Dock', () => {
  const defaultProps = {
    onStartClick: vi.fn(),
    onQuickSettingsClick: vi.fn(),
    onAeroPeekHover: vi.fn(),
    onAeroPeekClick: vi.fn(),
    onDockItemClick: vi.fn(),
    runningApps: [] as string[],
    pinnedApps: ['explorer', 'terminal', 'settings'],
  };

  it('renderiza el botón orbital de inicio', () => {
    render(<Dock {...defaultProps} />);
    const orb = screen.getByTitle(/Inicio/);
    expect(orb).toBeInTheDocument();
  });

  it('llama onStartClick al pulsar el orbe', () => {
    const onStartClick = vi.fn();
    render(<Dock {...defaultProps} onStartClick={onStartClick} />);

    fireEvent.click(screen.getByTitle(/Inicio/));
    expect(onStartClick).toHaveBeenCalledTimes(1);
  });

  it('renderiza las apps ancladas', () => {
    render(<Dock {...defaultProps} />);

    expect(screen.getByLabelText('Explorador')).toBeInTheDocument();
    expect(screen.getByLabelText('Terminal MKS')).toBeInTheDocument();
    expect(screen.getByLabelText('Configuración')).toBeInTheDocument();
  });

  it('marca visualmente las apps en ejecución', () => {
    render(<Dock {...defaultProps} runningApps={['terminal']} />);

    const terminalBtn = screen.getByLabelText('Terminal MKS');
    expect(terminalBtn.className).toContain('running');
  });

  it('llama onDockItemClick al pulsar un icono', () => {
    const onDockItemClick = vi.fn();
    render(<Dock {...defaultProps} onDockItemClick={onDockItemClick} />);

    fireEvent.click(screen.getByLabelText('Explorador'));
    expect(onDockItemClick).toHaveBeenCalledWith('explorer');
  });

  it('muestra el preview al pasar el cursor', () => {
    render(<Dock {...defaultProps} />);

    fireEvent.mouseEnter(screen.getByLabelText('Explorador'));
    const preview = document.getElementById('dock-hover-preview');
    expect(preview?.style.display).toBe('block');
  });

  it('oculta el preview al salir el cursor', () => {
    render(<Dock {...defaultProps} />);

    fireEvent.mouseEnter(screen.getByLabelText('Explorador'));
    fireEvent.mouseLeave(screen.getByLabelText('Explorador'));
    const preview = document.getElementById('dock-hover-preview');
    expect(preview?.style.display).toBe('none');
  });

  it('activa Aero Peek con hover y minimiza con click', () => {
    const onAeroPeekHover = vi.fn();
    const onAeroPeekClick = vi.fn();
    render(
      <Dock
        {...defaultProps}
        onAeroPeekHover={onAeroPeekHover}
        onAeroPeekClick={onAeroPeekClick}
      />,
    );

    const peekBtn = document.getElementById('aero-peek-btn')!;
    fireEvent.mouseEnter(peekBtn);
    expect(onAeroPeekHover).toHaveBeenCalledWith(true);

    fireEvent.mouseLeave(peekBtn);
    expect(onAeroPeekHover).toHaveBeenCalledWith(false);

    fireEvent.click(peekBtn);
    expect(onAeroPeekClick).toHaveBeenCalled();
  });
});

describe('SVG_ICONS usado por el Dock', () => {
  it('tiene icono para todas las apps del dock por defecto', () => {
    for (const id of ['explorer', 'terminal', 'settings', 'sysmon', 'media', 'notepad', 'calculator', 'paint', 'viewer', 'clock']) {
      expect(SVG_ICONS[id]).toBeDefined();
    }
  });
});
