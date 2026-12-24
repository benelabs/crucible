import React from 'react';
import { render, screen, waitFor } from '@testing-library/react';
import { GasCostEstimator } from '../GasCostEstimator';

describe('GasCostEstimator (#1403)', () => {
  it('matches the API estimate and stays stable across re-renders and isSimulating toggles', async () => {
    const fetcher = jest.fn().mockResolvedValue({
      estimatedCost: 142_500,
      source: 'api' as const,
      history: [{ label: 'T-1', cost: 141_000 }],
    });

    const { rerender } = render(
      <GasCostEstimator
        contractType="vault"
        complexity="medium"
        isSimulating={false}
        fetcher={fetcher}
      />,
    );

    await waitFor(() => {
      expect(screen.getByTestId('estimated-gas-cost')).toHaveTextContent('142,500 stroops');
    });
    expect(screen.getByTestId('gas-data-source-badge')).toHaveTextContent('Measured (API)');
    expect(fetcher).toHaveBeenCalledTimes(1);

    // Toggle simulation flag and re-render with identical inputs.
    rerender(
      <GasCostEstimator
        contractType="vault"
        complexity="medium"
        isSimulating={true}
        fetcher={fetcher}
      />,
    );

    expect(screen.getByTestId('estimated-gas-cost')).toHaveTextContent('142,500 stroops');
    expect(screen.getByTestId('simulation-status')).toHaveTextContent('Simulation active');
    expect(fetcher).toHaveBeenCalledTimes(1);
  });

  it('clearly labels sample data in demoMode and does not claim live measurements', () => {
    render(
      <GasCostEstimator
        contractType="vault"
        complexity="low"
        demoMode={true}
      />,
    );

    expect(screen.getByTestId('gas-data-source-badge')).toHaveTextContent(
      'Sample data (demo mode)',
    );
    expect(screen.getByTestId('estimated-gas-cost')).toHaveTextContent('41,800 stroops');
  });

  it('surfaces errors without falling back to unverified random numbers', async () => {
    const fetcher = jest.fn().mockRejectedValue(new Error('RPC timeout'));

    render(
      <GasCostEstimator
        contractType="vault"
        complexity="high"
        fetcher={fetcher}
      />,
    );

    await waitFor(() => {
      expect(screen.getByRole('alert')).toHaveTextContent('RPC timeout');
    });
    expect(screen.queryByTestId('estimated-gas-cost')).not.toBeInTheDocument();
  });
});