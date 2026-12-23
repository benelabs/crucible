import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { MultiChainDashboard } from './MultiChainDashboard';
import { describe, it, expect, vi } from 'vitest';
import { DEFAULT_NETWORKS } from './multiChainNetworks';

function createRpcFetch() {
  return vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const request = JSON.parse(String(init?.body)) as { method: string };
    const network = DEFAULT_NETWORKS.find(({ rpcUrl }) => rpcUrl === String(input));
    const result = request.method === 'getNetwork'
      ? { passphrase: network?.passphrase }
      : { sequence: 123_456 };
    return new Response(JSON.stringify({ result }), { status: 200 });
  }) as typeof fetch;
}

describe('MultiChainDashboard', () => {
  it('renders configured networks list', () => {
    render(<MultiChainDashboard fetchImpl={createRpcFetch()} />);
    expect(screen.getAllByText('Soroban Mainnet')[0]).toBeInTheDocument();
    expect(screen.getAllByText('Soroban Testnet')[0]).toBeInTheDocument();
    expect(screen.getAllByText('Soroban Futurenet')[0]).toBeInTheDocument();
  });

  it('allows network selection and displays corresponding details', () => {
    render(<MultiChainDashboard fetchImpl={createRpcFetch()} />);
    
    const mainnetCard = screen.getByTestId('network-card-mainnet');
    fireEvent.click(mainnetCard);

    expect(mainnetCard).toHaveClass('active');
    expect(screen.getByTestId('details-rpc-url')).toHaveTextContent('https://soroban-mainnet.stellar.org:443');
    expect(screen.getByTestId('details-passphrase')).toHaveTextContent('Public Global Stellar Network ; October 2015');
  });

  it('shows and hides custom network form', () => {
    render(<MultiChainDashboard fetchImpl={createRpcFetch()} />);
    
    const addToggleBtn = screen.getByTestId('add-network-toggle');
    fireEvent.click(addToggleBtn);

    expect(screen.getByTestId('add-network-form')).toBeInTheDocument();

    const cancelBtn = screen.getByText('Cancel');
    fireEvent.click(cancelBtn);

    expect(screen.queryByTestId('add-network-form')).not.toBeInTheDocument();
  });

  it('allows adding and deleting custom networks', () => {
    render(<MultiChainDashboard fetchImpl={createRpcFetch()} />);
    
    // Open Form
    fireEvent.click(screen.getByTestId('add-network-toggle'));

    // Input fields
    const nameInput = screen.getByLabelText('Network Name');
    const rpcInput = screen.getByLabelText('RPC Node URL');
    const passInput = screen.getByLabelText('Network Passphrase');

    fireEvent.change(nameInput, { target: { value: 'Private Devnet' } });
    fireEvent.change(rpcInput, { target: { value: 'http://127.0.0.1:9000' } });
    fireEvent.change(passInput, { target: { value: 'My Passphrase' } });

    // Submit
    fireEvent.submit(screen.getByTestId('add-network-form'));

    // Check custom badge / details
    expect(screen.getAllByText('Private Devnet')[0]).toBeInTheDocument();
    expect(screen.getAllByText('Custom')[0]).toBeInTheDocument();

    // Delete custom network
    const deleteBtn = screen.getByTestId(/delete-network-custom-/);
    fireEvent.click(deleteBtn);

    expect(screen.queryByText('Private Devnet')).not.toBeInTheDocument();
  });

  it('reports network metrics as unknown instead of fabricated when demo mode is off', () => {
    vi.stubEnv('VITE_DEMO_MODE', 'false');
    render(<MultiChainDashboard />);

    fireEvent.click(screen.getByTestId('network-card-mainnet'));

    expect(screen.getByTestId('network-metrics-note')).toBeInTheDocument();
    expect(screen.getAllByText('Unknown').length).toBeGreaterThan(0);

    vi.unstubAllEnvs();
  });

  it('handles invalid JSON in localStorage gracefully', () => {
    localStorage.setItem('crucible_custom_networks', '{ invalid_json ');
    
    // Spy on console.error to avoid noisy test output
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    
    render(<MultiChainDashboard fetchImpl={createRpcFetch()} />);
    
    // Should still render default networks and surface the invalid saved data.
    expect(screen.getAllByText('Soroban Mainnet')[0]).toBeInTheDocument();
    expect(screen.getByRole('alert')).toHaveTextContent('invalid');
    expect(consoleSpy).not.toHaveBeenCalled();

    consoleSpy.mockRestore();
    localStorage.removeItem('crucible_custom_networks');
  });

  it('reports live RPC ledger and online status from successful responses', async () => {
    const fetchImpl = createRpcFetch();
    render(<MultiChainDashboard fetchImpl={fetchImpl} />);

    await waitFor(() => {
      expect(screen.getByTestId('network-status-testnet')).toHaveTextContent('online');
    });

    expect(screen.getByText('#123,456')).toBeInTheDocument();
    expect(fetchImpl).toHaveBeenCalledWith(
      'https://soroban-testnet.stellar.org',
      expect.objectContaining({
        method: 'POST',
        body: JSON.stringify({ jsonrpc: '2.0', id: 'getLatestLedger', method: 'getLatestLedger' }),
      }),
    );
  });

  it('marks a network offline when the RPC endpoint is unreachable', async () => {
    const fetchImpl = vi.fn(async () => new Response('', { status: 503 })) as typeof fetch;
    render(<MultiChainDashboard fetchImpl={fetchImpl} />);

    await waitFor(() => {
      expect(screen.getByTestId('network-status-testnet')).toHaveTextContent('offline');
    });
  });

  it('rejects custom RPC URLs containing credentials without persisting them', () => {
    render(<MultiChainDashboard fetchImpl={createRpcFetch()} />);
    fireEvent.click(screen.getByTestId('add-network-toggle'));
    fireEvent.change(screen.getByLabelText('Network Name'), { target: { value: 'Private Devnet' } });
    fireEvent.change(screen.getByLabelText('RPC Node URL'), { target: { value: 'https://user:pass@example.com/rpc' } });
    fireEvent.change(screen.getByLabelText('Network Passphrase'), { target: { value: 'My Passphrase' } });
    fireEvent.submit(screen.getByTestId('add-network-form'));

    expect(screen.getByRole('alert')).toHaveTextContent('must not contain credentials');
    expect(screen.queryByText('Private Devnet')).not.toBeInTheDocument();
    expect(localStorage.getItem('crucible_custom_networks')).toBeNull();
  });
});
