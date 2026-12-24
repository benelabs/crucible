import { act, renderHook, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useNetworkStatus } from './useNetworkStatus';

describe('useNetworkStatus', () => {
  const originalFetch = global.fetch;

  beforeEach(() => {
    global.fetch = vi.fn();
  });

  afterEach(() => {
    global.fetch = originalFetch;
    vi.clearAllMocks();
    vi.useRealTimers();
  });

  it('reports online after a successful health check', async () => {
    (global.fetch as any).mockResolvedValueOnce({ ok: true, status: 200 });

    const { result } = renderHook(() => useNetworkStatus());

    await waitFor(() => {
      expect(result.current.status).toBe('online');
    });
  });

  it('reports unreachable when the health check fails', async () => {
    (global.fetch as any).mockRejectedValueOnce(new Error('Network error'));

    const { result } = renderHook(() => useNetworkStatus());

    await waitFor(() => {
      expect(result.current.status).toBe('unreachable');
    });
  });

  it('reports unreachable when the health check returns a non-ok status', async () => {
    (global.fetch as any).mockResolvedValueOnce({ ok: false, status: 503 });

    const { result } = renderHook(() => useNetworkStatus());

    await waitFor(() => {
      expect(result.current.status).toBe('unreachable');
    });
  });

  it('retryNow re-checks immediately and can recover to online', async () => {
    (global.fetch as any)
      .mockRejectedValueOnce(new Error('Network error'))
      .mockResolvedValueOnce({ ok: true, status: 200 });

    const { result } = renderHook(() => useNetworkStatus());

    await waitFor(() => {
      expect(result.current.status).toBe('unreachable');
    });

    await act(async () => {
      result.current.retryNow();
    });

    await waitFor(() => {
      expect(result.current.status).toBe('online');
    });

    expect(global.fetch).toHaveBeenCalledTimes(2);
  });
});
