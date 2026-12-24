import React from 'react';
import { render, screen, fireEvent, act } from '@testing-library/react';
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { BlockExplorer3D } from './BlockExplorer3D';

const CANVAS_METHODS = [
  'clearRect', 'beginPath', 'moveTo', 'lineTo', 'stroke', 'arc', 'fill', 'fillText',
] as const;

function fakeContext() {
  const ctx: Record<string, unknown> = {
    createRadialGradient: vi.fn(() => ({ addColorStop: vi.fn() })),
  };
  for (const name of CANVAS_METHODS) ctx[name] = vi.fn();
  return ctx;
}

/** Make the canvas report WebGL as available (or not) and hand out a fake 2D context. */
function stubCanvas({ webgl }: { webgl: boolean }) {
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(function (
    this: HTMLCanvasElement,
    kind: string,
  ) {
    if (kind === 'webgl' || kind === 'webgl2') return webgl ? ({} as RenderingContext) : null;
    if (kind === '2d') return fakeContext() as unknown as CanvasRenderingContext2D;
    return null;
  });
}

function stubMatchMedia(reduced: boolean) {
  const listeners = new Set<(e: MediaQueryListEvent) => void>();
  const mql = {
    matches: reduced,
    media: '(prefers-reduced-motion: reduce)',
    addEventListener: (_: string, cb: (e: MediaQueryListEvent) => void) => listeners.add(cb),
    removeEventListener: (_: string, cb: (e: MediaQueryListEvent) => void) => listeners.delete(cb),
  };
  window.matchMedia = vi.fn(() => mql as unknown as MediaQueryList);
  return {
    change(next: boolean) {
      mql.matches = next;
      listeners.forEach((cb) => cb({ matches: next } as MediaQueryListEvent));
    },
  };
}

describe('BlockExplorer3D', () => {
  let rafCallbacks: Map<number, FrameRequestCallback>;
  let nextFrameId: number;

  beforeEach(() => {
    rafCallbacks = new Map();
    nextFrameId = 1;
    vi.spyOn(window, 'requestAnimationFrame').mockImplementation((cb) => {
      const id = nextFrameId++;
      rafCallbacks.set(id, cb);
      return id;
    });
    vi.spyOn(window, 'cancelAnimationFrame').mockImplementation((id) => {
      rafCallbacks.delete(id);
    });
    stubCanvas({ webgl: true });
    stubMatchMedia(false);
  });

  afterEach(() => {
    vi.restoreAllMocks();
    Object.defineProperty(document, 'hidden', { configurable: true, value: false });
    delete (window as Partial<Window>).matchMedia;
  });

  /** Run every queued animation frame once. */
  function runFrames() {
    const pending = [...rafCallbacks.entries()];
    rafCallbacks.clear();
    act(() => {
      pending.forEach(([, cb]) => cb(0));
    });
  }

  it('renders the 3D WebGL explorer header and controls', () => {
    render(<BlockExplorer3D />);

    expect(screen.getByText('3D WebGL Ledger Explorer')).toBeInTheDocument();
    expect(screen.getByTestId('toggle-rotation-btn')).toBeInTheDocument();
    expect(screen.getByTestId('zoom-in-btn')).toBeInTheDocument();
    expect(screen.getByTestId('zoom-out-btn')).toBeInTheDocument();
    expect(screen.getByTestId('reset-camera-btn')).toBeInTheDocument();
  });

  it('renders canvas element and node inspector when WebGL is available', () => {
    render(<BlockExplorer3D />);

    expect(screen.getByTestId('webgl-canvas')).toBeInTheDocument();
    expect(screen.queryByTestId('block-explorer-fallback')).not.toBeInTheDocument();
    expect(screen.getByTestId('node-inspector')).toBeInTheDocument();
    expect(screen.getByText('Ledger Block #1045232')).toBeInTheDocument();
    expect(screen.getByText('swap_tokens()')).toBeInTheDocument();
  });

  it('handles rotation toggle and zoom buttons click without crashing', () => {
    render(<BlockExplorer3D />);

    fireEvent.click(screen.getByTestId('toggle-rotation-btn'));
    fireEvent.click(screen.getByTestId('zoom-in-btn'));
    fireEvent.click(screen.getByTestId('zoom-out-btn'));
    fireEvent.click(screen.getByTestId('reset-camera-btn'));

    expect(screen.getByTestId('block-explorer-3d')).toBeInTheDocument();
  });

  describe('no WebGL fallback', () => {
    beforeEach(() => {
      stubCanvas({ webgl: false });
    });

    it('shows a list of blocks instead of the canvas', () => {
      render(<BlockExplorer3D />);

      expect(screen.getByTestId('block-explorer-fallback')).toBeInTheDocument();
      expect(screen.queryByTestId('webgl-canvas')).not.toBeInTheDocument();
      expect(screen.queryByTestId('toggle-rotation-btn')).not.toBeInTheDocument();
      expect(screen.getByTestId('fallback-block-1045231')).toBeInTheDocument();
    });

    it('selects a block from the list and shows its details', () => {
      render(<BlockExplorer3D />);

      fireEvent.click(screen.getByTestId('fallback-block-1045233'));

      expect(screen.getByText('Ledger Block #1045233')).toBeInTheDocument();
      expect(screen.getByTestId('fallback-block-1045233')).toHaveAttribute('aria-pressed', 'true');
    });

    it('never starts a render loop without WebGL', () => {
      render(<BlockExplorer3D />);
      runFrames();

      expect(window.requestAnimationFrame).not.toHaveBeenCalled();
    });
  });

  describe('reduced motion', () => {
    it('does not animate when prefers-reduced-motion is set', () => {
      stubMatchMedia(true);
      render(<BlockExplorer3D />);

      expect(screen.getByTestId('reduced-motion-note')).toBeInTheDocument();
      expect(screen.getByTestId('toggle-rotation-btn')).toBeDisabled();
      expect(window.requestAnimationFrame).not.toHaveBeenCalled();
    });

    it('stops animating when the setting changes to reduced at runtime', () => {
      const media = stubMatchMedia(false);
      render(<BlockExplorer3D />);
      expect(window.requestAnimationFrame).toHaveBeenCalled();

      act(() => media.change(true));

      expect(screen.getByTestId('toggle-rotation-btn')).toBeDisabled();
      expect(window.cancelAnimationFrame).toHaveBeenCalled();
      expect(rafCallbacks.size).toBe(0);
    });
  });

  describe('render loop lifecycle', () => {
    it('keeps a single frame queued while animating', () => {
      render(<BlockExplorer3D />);
      runFrames();
      runFrames();

      expect(rafCallbacks.size).toBe(1);
    });

    it('cancels the pending frame on unmount', () => {
      const { unmount } = render(<BlockExplorer3D />);
      expect(rafCallbacks.size).toBe(1);

      unmount();

      expect(window.cancelAnimationFrame).toHaveBeenCalled();
      expect(rafCallbacks.size).toBe(0);
    });

    it('pauses while the tab is hidden and resumes when visible', () => {
      render(<BlockExplorer3D />);
      expect(rafCallbacks.size).toBe(1);

      Object.defineProperty(document, 'hidden', { configurable: true, value: true });
      act(() => {
        document.dispatchEvent(new Event('visibilitychange'));
      });
      expect(rafCallbacks.size).toBe(0);

      Object.defineProperty(document, 'hidden', { configurable: true, value: false });
      act(() => {
        document.dispatchEvent(new Event('visibilitychange'));
      });
      expect(rafCallbacks.size).toBe(1);
    });

    it('stops when the user pauses rotation', () => {
      render(<BlockExplorer3D />);
      fireEvent.click(screen.getByTestId('toggle-rotation-btn'));

      expect(rafCallbacks.size).toBe(0);
    });
  });
});
