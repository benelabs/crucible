import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import App from './App';

describe('App dashboard tabs (ARIA tabs pattern)', () => {
  const originalFetch = global.fetch;

  beforeEach(() => {
    global.fetch = vi.fn();
  });

  afterEach(() => {
    global.fetch = originalFetch;
    vi.clearAllMocks();
  });

  it('exposes a tablist with accessible tab names', () => {
    render(<App />);
    expect(screen.getByRole('tablist', { name: 'Dashboard views' })).toBeInTheDocument();
    expect(screen.getAllByRole('tab')).toHaveLength(12);
    expect(screen.getByRole('tab', { name: 'Gas Estimator' })).toBeInTheDocument();
    expect(screen.getByRole('tab', { name: 'Admin' })).toBeInTheDocument();
  });

  it('marks only the active tab as selected with roving tabindex', () => {
    render(<App />);
    const tutorial = screen.getByRole('tab', { name: 'Tutorial' });
    const gas = screen.getByRole('tab', { name: 'Gas Estimator' });
    expect(tutorial).toHaveAttribute('aria-selected', 'true');
    expect(tutorial).toHaveAttribute('tabindex', '0');
    expect(gas).toHaveAttribute('aria-selected', 'false');
    expect(gas).toHaveAttribute('tabindex', '-1');
  });

  it('links each tab to the single labelled tabpanel', () => {
    render(<App />);
    const panel = screen.getByRole('tabpanel');
    const tutorial = screen.getByRole('tab', { name: 'Tutorial' });
    expect(tutorial).toHaveAttribute('aria-controls', panel.id);
    expect(panel).toHaveAttribute('aria-labelledby', tutorial.id);
  });

  it('moves selection and focus with ArrowRight and wraps from the last tab', () => {
    render(<App />);
    const tablist = screen.getByRole('tablist');
    fireEvent.keyDown(tablist, { key: 'ArrowRight' });
    const events = screen.getByRole('tab', { name: 'Event Listener' });
    expect(events).toHaveAttribute('aria-selected', 'true');
    expect(events).toHaveFocus();

    fireEvent.keyDown(tablist, { key: 'End' });
    const admin = screen.getByRole('tab', { name: 'Admin' });
    expect(admin).toHaveFocus();
    expect(admin).toHaveAttribute('aria-selected', 'true');

    fireEvent.keyDown(tablist, { key: 'ArrowRight' });
    expect(screen.getByRole('tab', { name: 'Tutorial' })).toHaveFocus();
  });

  it('moves with ArrowLeft, wrapping to the last tab, and Home returns to the first', () => {
    render(<App />);
    const tablist = screen.getByRole('tablist');
    fireEvent.keyDown(tablist, { key: 'ArrowLeft' });
    expect(screen.getByRole('tab', { name: 'Admin' })).toHaveFocus();
    fireEvent.keyDown(tablist, { key: 'Home' });
    expect(screen.getByRole('tab', { name: 'Tutorial' })).toHaveFocus();
  });

  it('mounts the selected panel and unmounts the previous one', async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByTestId('onboarding-tutorial')).toBeInTheDocument();
    });
    fireEvent.click(screen.getByRole('tab', { name: 'Gas Estimator' }));
    expect(screen.queryByTestId('onboarding-tutorial')).not.toBeInTheDocument();
    expect(screen.getByRole('tabpanel')).toHaveAttribute('aria-labelledby', 'tab-metrics');
  });
});
