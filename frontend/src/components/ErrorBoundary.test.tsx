import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import ErrorBoundary from './ErrorBoundary';

function BrokenPanel() {
  throw new Error('simulated invocation failure');
}

describe('ErrorBoundary', () => {
  it('contains a contract invocation failure and offers recovery', () => {
    render(
      <ErrorBoundary name="ABI explorer">
        <BrokenPanel />
      </ErrorBoundary>,
    );

    expect(screen.getByRole('alert')).toHaveTextContent('ABI explorer unavailable');
    expect(screen.getByRole('button', { name: /retry panel/i })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /retry panel/i }));
    expect(screen.getByRole('alert')).toBeInTheDocument();
  });
});
