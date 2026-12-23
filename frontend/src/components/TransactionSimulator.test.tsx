import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { vi, beforeEach, afterEach } from 'vitest';
import { TransactionSimulator } from './TransactionSimulator';

describe('TransactionSimulator', () => {
  it('renders correctly with default Token transfer settings', () => {
    render(<TransactionSimulator />);

    expect(screen.getByText('Transaction Simulator')).toBeInTheDocument();
    expect(screen.getByText('Dry-run smart contract calls with low-level execution insights')).toBeInTheDocument();
    expect(screen.getByTestId('contract-select-token')).toHaveClass('active');
    expect(screen.getByTestId('function-select-transfer')).toHaveClass('active');
    
    // Arguments for Token::transfer
    expect(screen.getByTestId('arg-field-from')).toBeInTheDocument();
    expect(screen.getByTestId('arg-field-to')).toBeInTheDocument();
    expect(screen.getByTestId('arg-field-amount')).toBeInTheDocument();
    
    // Check default status is Awaiting Simulation
    expect(screen.getByTestId('empty-results')).toBeInTheDocument();
    expect(screen.getByText('Awaiting Simulation')).toBeInTheDocument();
  });

  it('switches contract template and updates dynamic input fields', () => {
    render(<TransactionSimulator />);

    // Select NFT
    const nftBtn = screen.getByTestId('contract-select-nft');
    fireEvent.click(nftBtn);
    expect(nftBtn).toHaveClass('active');

    // Functions list should update
    const mintNftBtn = screen.getByTestId('function-select-mint_nft');
    const transferNftBtn = screen.getByTestId('function-select-transfer_nft');
    expect(mintNftBtn).toBeInTheDocument();
    expect(transferNftBtn).toBeInTheDocument();

    // Inputs should update to NFT arguments
    expect(screen.queryByTestId('arg-field-from')).toBeNull(); // mint_nft doesn't have from
    expect(screen.getByTestId('arg-field-to')).toBeInTheDocument();
    expect(screen.getByTestId('arg-field-tokenId')).toBeInTheDocument();
  });

  it('switches functions within the same contract', () => {
    render(<TransactionSimulator />);

    // Initially at Token::transfer. Switch to Token::mint
    const mintBtn = screen.getByTestId('function-select-mint');
    fireEvent.click(mintBtn);
    expect(mintBtn).toHaveClass('active');

    // Inputs should update (no 'from' or 'to' select; only 'to' and 'amount')
    expect(screen.queryByTestId('arg-field-from')).toBeNull();
    expect(screen.getByTestId('arg-field-to')).toBeInTheDocument();
    expect(screen.getByTestId('arg-field-amount')).toBeInTheDocument();
  });

  it('toggles the advanced configuration accordion and updates range sliders', () => {
    render(<TransactionSimulator />);

    // Accordion should be closed initially
    expect(screen.queryByTestId('env-seq-slider')).toBeNull();

    // Click header to open
    const header = screen.getByTestId('env-accordion-header');
    fireEvent.click(header);
    expect(screen.getByTestId('env-accordion')).toHaveClass('open');

    // Verify slider is rendered
    const slider = screen.getByTestId('env-seq-slider');
    expect(slider).toBeInTheDocument();

    // Change sequence number via range slider
    fireEvent.change(slider, { target: { value: '15000000' } });
    expect(screen.getByText('15,000,000')).toBeInTheDocument();
  });

  it('resets inputs back to defaults when clicking Reset Settings', () => {
    render(<TransactionSimulator />);

    // Select NFT
    fireEvent.click(screen.getByTestId('contract-select-nft'));
    expect(screen.getByTestId('contract-select-nft')).toHaveClass('active');

    // Click Reset
    const resetBtn = screen.getByTestId('reset-btn');
    fireEvent.click(resetBtn);

    // Should return to Token transfer
    expect(screen.getByTestId('contract-select-token')).toHaveClass('active');
    expect(screen.getByTestId('function-select-transfer')).toHaveClass('active');
  });

  it('simulates a successful transaction and displays detailed metrics', async () => {
    render(<TransactionSimulator />);

    const runBtn = screen.getByTestId('run-sim-btn');
    expect(runBtn).toHaveTextContent('Simulate Transaction');

    // Click to simulate
    fireEvent.click(runBtn);

    // Verify simulating states
    expect(runBtn).toHaveTextContent('Simulating Invocation...');
    expect(runBtn).toBeDisabled();
    expect(screen.getByTestId('simulating-results')).toBeInTheDocument();
    expect(screen.getByTestId('optimistic-update')).toHaveTextContent('Optimistic update applied');

    // Wait for mock VM execution (approx 900ms)
    await waitFor(() => {
      expect(runBtn).not.toBeDisabled();
      expect(screen.getByTestId('simulation-content')).toBeInTheDocument();
    }, { timeout: 1500 });

    // Verify success result elements are rendered
    const badge = screen.getByTestId('sim-status-badge');
    expect(badge).toHaveTextContent('Success');
    expect(badge).toHaveClass('success');
    expect(screen.getByTestId('optimistic-update')).toHaveTextContent('Optimistic update committed');

    // Verify numerical metrics
    expect(screen.getByTestId('metric-ram')).toHaveTextContent(/KB/);
    expect(screen.getByTestId('metric-fee')).toHaveTextContent(/Stroops/);

    // Verify CPU gauge
    const cpuGauge = screen.getByTestId('cpu-gauge');
    expect(cpuGauge).toBeInTheDocument();

    // Verify return value
    expect(screen.getByTestId('return-val')).toHaveTextContent('Result: true');

    // Verify console logs
    const consoleBox = screen.getByTestId('vm-console');
    expect(consoleBox).toBeInTheDocument();
    expect(consoleBox.textContent).toContain('Initializing Soroban Host VM Environment');
    expect(consoleBox.textContent).toContain('Execution completed successfully.');
  });

  it('simulates a reverted transaction when required signature is unchecked', async () => {
    render(<TransactionSimulator />);

    // Uncheck Alice's signature card (required for Token::transfer from Alice)
    const aliceAuthBtn = screen.getByTestId('auth-card-alice');
    expect(aliceAuthBtn).toHaveClass('checked');
    fireEvent.click(aliceAuthBtn);
    expect(aliceAuthBtn).not.toHaveClass('checked');

    // Click run simulation
    fireEvent.click(screen.getByTestId('run-sim-btn'));

    // Wait for simulation completion
    await waitFor(() => {
      expect(screen.getByTestId('simulation-content')).toBeInTheDocument();
    }, { timeout: 1500 });

    // Status badge must be Reverted
    const badge = screen.getByTestId('sim-status-badge');
    expect(badge).toHaveTextContent('Reverted');
    expect(badge).toHaveClass('reverted');

    // Error banner should be present with details
    const errorBanner = screen.getByTestId('error-banner');
    expect(errorBanner).toBeInTheDocument();
    expect(errorBanner).toHaveTextContent('ContractError::Unauthorized');
    expect(errorBanner).toHaveTextContent('Invocation lacks required signature auth for: [alice]');

    // Console logs must document failure
    const consoleBox = screen.getByTestId('vm-console');
    expect(consoleBox.textContent).toContain('Auth verification failed! Missing valid signature for account: [alice]');
    expect(screen.getByTestId('optimistic-update')).toHaveTextContent('Optimistic update rolled back');
  });

  it('triggers specific business logic errors such as self-transfer', async () => {
    render(<TransactionSimulator />);

    // Select Token transfer, but set 'to' to also be 'alice' to trigger self transfer
    const toField = screen.getByTestId('arg-field-to');
    fireEvent.change(toField, { target: { value: 'alice' } });

    // Click run
    fireEvent.click(screen.getByTestId('run-sim-btn'));

    // Wait for completion
    await waitFor(() => {
      expect(screen.getByTestId('simulation-content')).toBeInTheDocument();
    }, { timeout: 1500 });

    // Should fail with self-transfer error
    expect(screen.getByTestId('sim-status-badge')).toHaveTextContent('Reverted');
    expect(screen.getByTestId('error-banner')).toHaveTextContent('ContractError::SelfTransfer');
  });

  describe('real sandbox execution', () => {
    beforeEach(() => {
      vi.stubGlobal('fetch', vi.fn());
    });

    afterEach(() => {
      vi.unstubAllGlobals();
    });

    it('shows a mock-mode badge on the preset template panel', () => {
      render(<TransactionSimulator />);
      expect(screen.getByTestId('mock-mode-badge')).toHaveTextContent('MOCK MODE');
    });

    it('calls the real sandbox endpoint and renders the real response shape', async () => {
      const mockResponse = {
        status: 'success',
        data: {
          execution_id: 'exec-123',
          status: 'succeeded',
          contract_id: 'C123',
          function: 'increment',
          wasm_sha256: 'deadbeef',
          result_xdr_base64: 'AAAAAw==',
          diagnostics: ['[info] loaded module'],
          cpu_instructions: 123456,
          memory_bytes: 2048,
          elapsed_ms: 7,
        },
      };
      (global.fetch as ReturnType<typeof vi.fn>).mockResolvedValueOnce({
        ok: true,
        status: 200,
        json: async () => mockResponse,
      });

      render(<TransactionSimulator />);

      fireEvent.change(screen.getByTestId('real-wasm-input'), { target: { value: 'AGFzbQ==' } });
      fireEvent.change(screen.getByTestId('real-function-input'), { target: { value: 'increment' } });

      fireEvent.click(screen.getByTestId('run-real-sim-btn'));

      await waitFor(() => {
        expect(screen.getByTestId('real-sim-result')).toBeInTheDocument();
      });

      expect(global.fetch).toHaveBeenCalledWith(
        'http://localhost:3000/api/v1/sandbox/execute',
        expect.objectContaining({
          method: 'POST',
          body: JSON.stringify({
            wasm_base64: 'AGFzbQ==',
            function: 'increment',
            args_xdr_base64: [],
          }),
        }),
      );

      expect(screen.getByTestId('real-sim-result')).toHaveTextContent('succeeded');
      expect(screen.getByTestId('real-sim-result')).toHaveTextContent('exec-123');
      expect(screen.getByTestId('real-sim-diagnostics')).toHaveTextContent('[info] loaded module');
    });

    it('renders the real backend error shape when execution is rejected', async () => {
      (global.fetch as ReturnType<typeof vi.fn>).mockResolvedValueOnce({
        ok: false,
        status: 400,
        json: async () => ({
          code: 'validation_error',
          message: 'function name cannot be empty',
          timestamp: '2026-01-01T00:00:00Z',
        }),
      });

      render(<TransactionSimulator />);

      fireEvent.change(screen.getByTestId('real-wasm-input'), { target: { value: 'AGFzbQ==' } });
      fireEvent.change(screen.getByTestId('real-function-input'), { target: { value: 'x' } });
      fireEvent.click(screen.getByTestId('run-real-sim-btn'));

      await waitFor(() => {
        expect(screen.getByTestId('real-sim-error')).toBeInTheDocument();
      });

      expect(screen.getByTestId('real-sim-error')).toHaveTextContent('function name cannot be empty');
    });

    it('aborts the in-flight request when Cancel is clicked and never applies its result', async () => {
      let rejectFetch: (reason: unknown) => void = () => {};
      (global.fetch as ReturnType<typeof vi.fn>).mockImplementationOnce(
        () =>
          new Promise((_resolve, reject) => {
            rejectFetch = reject;
          }),
      );

      render(<TransactionSimulator />);

      fireEvent.change(screen.getByTestId('real-wasm-input'), { target: { value: 'AGFzbQ==' } });
      fireEvent.change(screen.getByTestId('real-function-input'), { target: { value: 'increment' } });
      fireEvent.click(screen.getByTestId('run-real-sim-btn'));

      const cancelBtn = await screen.findByTestId('cancel-real-sim-btn');
      fireEvent.click(cancelBtn);

      // Simulate the aborted fetch rejecting, as a real AbortController-driven fetch would.
      const abortError = new DOMException('The operation was aborted.', 'AbortError');
      rejectFetch(abortError);

      await waitFor(() => {
        expect(screen.queryByTestId('cancel-real-sim-btn')).not.toBeInTheDocument();
      });

      expect(screen.queryByTestId('real-sim-result')).not.toBeInTheDocument();
      expect(screen.queryByTestId('real-sim-error')).not.toBeInTheDocument();
    });
  });
});
