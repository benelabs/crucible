import { render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { NetworkStatusBanner } from './NetworkStatusBanner';

describe('NetworkStatusBanner', () => {
  const originalFetch = global.fetch;

  beforeEach(() => {
    global.fetch = vi.fn();
  });

  afterEach(() => {
    global.fetch = originalFetch;
    vi.clearAllMocks();
  });

  it('renders nothing while the backend is reachable', async () => {
    (global.fetch as any).mockResolvedValue({ ok: true, status: 200 });
    render(<NetworkStatusBanner />);

    await waitFor(() => {
      expect(global.fetch).toHaveBeenCalled();
    });
    expect(screen.queryByTestId('network-status-banner')).not.toBeInTheDocument();
  });

  it('shows a banner with a retry button when the backend is unreachable', async () => {
    (global.fetch as any).mockRejectedValue(new Error('Network error'));
    render(<NetworkStatusBanner />);

    await waitFor(() => {
      expect(screen.getByTestId('network-status-banner')).toBeInTheDocument();
    });
    expect(screen.getByTestId('network-status-retry')).toBeInTheDocument();
  });
});
