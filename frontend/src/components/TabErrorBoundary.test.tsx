import { render, screen } from '@testing-library/react';
import { describe, it, expect, vi, afterEach } from 'vitest';
import { TabErrorBoundary } from './TabErrorBoundary';
import { isChunkLoadError } from './lazyTab';

function Thrower({ error }: { error: Error }): never {
  throw error;
}

describe('isChunkLoadError', () => {
  it('recognises failed dynamic import messages from browsers', () => {
    expect(isChunkLoadError(new TypeError('Failed to fetch dynamically imported module: /js/x.js'))).toBe(true);
    expect(isChunkLoadError(new Error('Importing a module script failed.'))).toBe(true);
    expect(isChunkLoadError(new Error('Loading chunk 7 failed.'))).toBe(true);
  });

  it('ignores ordinary errors and non-errors', () => {
    expect(isChunkLoadError(new Error('boom'))).toBe(false);
    expect(isChunkLoadError('Failed to fetch dynamically imported module')).toBe(false);
  });
});

describe('TabErrorBoundary', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('renders children when nothing throws', () => {
    render(
      <TabErrorBoundary>
        <p>panel content</p>
      </TabErrorBoundary>,
    );
    expect(screen.getByText('panel content')).toBeInTheDocument();
  });

  it('offers a retry action for chunk-load failures', () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    render(
      <TabErrorBoundary>
        <Thrower error={new TypeError('Failed to fetch dynamically imported module: /js/x.js')} />
      </TabErrorBoundary>,
    );
    expect(screen.getByRole('alert')).toHaveTextContent('could not be downloaded');
    expect(screen.getByRole('button', { name: 'Retry' })).toBeInTheDocument();
  });

  it('shows the error message without retry for other failures', () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    render(
      <TabErrorBoundary>
        <Thrower error={new Error('render exploded')} />
      </TabErrorBoundary>,
    );
    expect(screen.getByRole('alert')).toHaveTextContent('render exploded');
    expect(screen.queryByRole('button', { name: 'Retry' })).not.toBeInTheDocument();
  });
});
