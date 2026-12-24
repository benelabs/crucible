import { render, screen, fireEvent, waitFor, within } from '@testing-library/react';
import { describe, it, expect, vi, beforeEach, afterEach, type Mock } from 'vitest';
import App from './App';

describe('App Component', () => {
  const originalFetch = global.fetch;
  // App now always mounts a NetworkStatusBanner that health-checks the
  // backend on its own; route that call separately from the compile/analyze
  // mocks below instead of letting it consume a `mockResolvedValueOnce` meant
  // for one of those (fetch mocks are matched by call order, not URL).
  let mockApiResponse: any = null;
  let mockApiError: Error | null = null;

  beforeEach(() => {
    mockApiResponse = null;
    mockApiError = null;
    global.fetch = vi.fn((url: unknown) => {
      if (String(url).includes('/api/v1/health')) {
        return Promise.resolve({ ok: true, status: 200 } as any);
      }
      if (mockApiError) return Promise.reject(mockApiError);
      if (mockApiResponse) return Promise.resolve(mockApiResponse);
      return Promise.reject(new Error('no mock API response configured for this test'));
    }) as any;
  });

  afterEach(() => {
    global.fetch = originalFetch;
    vi.clearAllMocks();
  });
  it('renders correctly and defaults to tutorial tab', async () => {
    render(<App />);
    expect(screen.getByText('Crucible Developer Portal')).toBeInTheDocument();

    // Check that Tutorial is the active tab by default
    expect(screen.getByTestId('tab-tutorial')).toHaveClass('active');
    await waitFor(() => {
      expect(screen.getByTestId('onboarding-tutorial')).toBeInTheDocument();
    });
  });

  it('switches to Gas Estimator tab', async () => {
    render(<App />);
    const gasTabBtn = screen.getByTestId('tab-metrics');
    fireEvent.click(gasTabBtn);

    expect(gasTabBtn).toHaveClass('active');
    // Gas estimator component is lazy-loaded
    await waitFor(() => {
      expect(screen.getByText('Gas Cost Estimator')).toBeInTheDocument();
    }, { timeout: 5000 });
  });

  it('switches to MultiChain Dashboard tab', async () => {
    render(<App />);
    const multiChainBtn = screen.getByTestId('tab-multichain');
    fireEvent.click(multiChainBtn);

    expect(multiChainBtn).toHaveClass('active');
    await waitFor(() => {
      expect(screen.getByText('Multi-Chain Support')).toBeInTheDocument();
    });
  });

  it('switches to ABI Explorer tab', async () => {
    render(<App />);
    const abiBtn = screen.getByTestId('tab-abi');
    fireEvent.click(abiBtn);

    expect(abiBtn).toHaveClass('active');
    await waitFor(() => {
      expect(screen.getByText('Contract ABI Explorer')).toBeInTheDocument();
    });
  });

  it('switches to Challenges tab', async () => {
    render(<App />);
    const challengesBtn = screen.getByTestId('tab-challenges');
    fireEvent.click(challengesBtn);

    expect(challengesBtn).toHaveClass('active');
    await waitFor(() => {
      expect(screen.getByTestId('challenge-engine')).toBeInTheDocument();
    });
  });

  it('switches to Compiler Service tab', () => {
    render(<App />);
    const compilerBtn = screen.getByTestId('tab-compiler');
    fireEvent.click(compilerBtn);
    
    expect(compilerBtn).toHaveClass('active');
    expect(screen.getByText('On-Demand compilation service')).toBeInTheDocument();
  });

  it('switches to Dependency Analyzer tab', () => {
    render(<App />);
    const depBtn = screen.getByTestId('tab-dependencies');
    fireEvent.click(depBtn);
    
    expect(depBtn).toHaveClass('active');
    expect(screen.getByText('Cargo Dependency Analyzer')).toBeInTheDocument();
  });

  it('handles compile success', async () => {
    (global.fetch as unknown as Mock).mockResolvedValueOnce({
      ok: true,
      status: 200,
      json: async () => ({ status: 'success', data: { status: 'success', wasmSizeBytes: 1024, compileTimeMs: 150, wasmHash: 'abc', logs: 'Compiled' } })
    (global.fetch as any).mockResolvedValueOnce({
      ok: true, status: 200, json: async () => ({ status: 'success', data: { status: 'success', wasmSizeBytes: 1024, compileTimeMs: 150, wasmHash: 'abc', logs: 'Compiled' } })
    });
    mockApiResponse = {
      json: async () => ({ status: 'success', data: { status: 'success', wasmSizeBytes: 1024, compileTimeMs: 150, wasmHash: 'abc', logs: 'Compiled' } })
    };

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-compiler'));
    
    const compileBtn = screen.getByTestId('compile-button');
    fireEvent.click(compileBtn);
    
    await waitFor(() => {
      expect(screen.getByText('Size: 1024 B')).toBeInTheDocument();
      expect(screen.getByText('Compiled')).toBeInTheDocument();
    });
  });

  it('handles compile error', async () => {
    (global.fetch as unknown as Mock).mockRejectedValueOnce(new Error('Network error'));
    mockApiError = new Error('Network error');

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-compiler'));
    
    const compileBtn = screen.getByTestId('compile-button');
    fireEvent.click(compileBtn);
    
    await waitFor(() => {
      expect(screen.getByText('Could not reach the service: Network error')).toBeInTheDocument();
    });
  });

  it('handles analysis success', async () => {
    (global.fetch as unknown as Mock).mockResolvedValueOnce({
      ok: true,
      status: 200,
      json: async () => ({ status: 'success', data: { cyclesDetected: false, vulnerabilityCount: 0, dependencies: [{ name: 'serde', version: '1.0', status: 'up-to-date' }] } })
    (global.fetch as any).mockResolvedValueOnce({
      ok: true, status: 200, json: async () => ({ status: 'success', data: { cyclesDetected: false, vulnerabilityCount: 0, dependencies: [{ name: 'serde', version: '1.0', status: 'up-to-date' }] } })
    });
    mockApiResponse = {
      json: async () => ({ status: 'success', data: { cyclesDetected: false, vulnerabilityCount: 0, dependencies: [{ name: 'serde', version: '1.0', status: 'up-to-date' }] } })
    };

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-dependencies'));
    
    const analyzeBtn = screen.getByTestId('analyze-button');
    fireEvent.click(analyzeBtn);
    
    await waitFor(() => {
      expect(screen.getByText('serde')).toBeInTheDocument();
      expect(screen.getByText('up-to-date')).toBeInTheDocument();
    });
  });

  it('handles analysis error', async () => {
    (global.fetch as unknown as Mock).mockRejectedValueOnce(new Error('Network error'));
    mockApiError = new Error('Network error');

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-dependencies'));
    
    const analyzeBtn = screen.getByTestId('analyze-button');
    fireEvent.click(analyzeBtn);
    
    await waitFor(() => {
      expect(screen.queryByText(/Load cargo descriptor file/)).not.toBeInTheDocument();
    });
  });

  it('shows a failure, not a clean scan, when the dependency analysis request rejects', async () => {
    (global.fetch as unknown as Mock).mockRejectedValueOnce(new Error('Network error'));

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-dependencies'));
    fireEvent.click(screen.getByTestId('analyze-button'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('Connection error: Network error');
    const result = screen.getByTestId('analyzer-result');
    expect(within(result).queryByText('Vulnerabilities:', { exact: false })).not.toBeInTheDocument();
    expect(within(result).queryByText('Cycles:', { exact: false })).not.toBeInTheDocument();
    expect(result).not.toHaveTextContent('None');
  });

  it('shows the HTTP status and server message when dependency analysis returns non-2xx', async () => {
    (global.fetch as unknown as Mock).mockResolvedValueOnce({
      ok: false,
      status: 503,
      json: async () => ({ status: 'error', error: 'Analyzer unavailable' }),
    });

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-dependencies'));
    fireEvent.click(screen.getByTestId('analyze-button'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('HTTP 503');
    expect(alert).toHaveTextContent('Analyzer unavailable');
    const result = screen.getByTestId('analyzer-result');
    expect(result).not.toHaveTextContent('Vulnerabilities:');
    expect(result).not.toHaveTextContent('Cycles:');
  });

  it('never reports zero vulnerabilities when the analysis response body is unreadable', async () => {
    (global.fetch as unknown as Mock).mockResolvedValueOnce({
      ok: false,
      status: 502,
      json: async () => { throw new SyntaxError('Unexpected token <'); },
    });

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-dependencies'));
    fireEvent.click(screen.getByTestId('analyze-button'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('HTTP 502');
    expect(screen.getByTestId('analyzer-result')).not.toHaveTextContent('Vulnerabilities:');
  });

  it('shows the HTTP status when the compile request returns non-2xx', async () => {
    (global.fetch as unknown as Mock).mockResolvedValueOnce({
      ok: false,
      status: 500,
      json: async () => ({ status: 'error', error: 'Compiler crashed' }),
    });

    render(<App />);
    fireEvent.click(screen.getByTestId('tab-compiler'));
    fireEvent.click(screen.getByTestId('compile-button'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('HTTP 500');
    expect(alert).toHaveTextContent('Compiler crashed');
    expect(screen.getByTestId('compiler-result')).not.toHaveTextContent('Status: success');
  });

  it('opens the Dependency Graph tab and renders the visualizer', () => {
  it('opens the Dependency Graph tab and renders the visualizer', async () => {
    render(<App />);
    const graphBtn = screen.getByTestId('tab-graph');
    fireEvent.click(graphBtn);
    expect(graphBtn).toHaveClass('active');
    expect(await screen.findByText('Contract Dependency Tree Visualizer')).toBeInTheDocument();
  });

  it('triggers compile via the Cmd/Ctrl+Enter shortcut', async () => {
    (global.fetch as unknown as Mock).mockResolvedValueOnce({
      ok: true,
      status: 200,
      json: async () => ({ status: 'success', data: { status: 'success', wasmSizeBytes: 10, compileTimeMs: 1, wasmHash: 'x', logs: 'ok' } }),
    (global.fetch as any).mockResolvedValueOnce({
      ok: true, status: 200, json: async () => ({ status: 'success', data: { status: 'success', wasmSizeBytes: 10, compileTimeMs: 1, wasmHash: 'x', logs: 'ok' } }),
    });
    mockApiResponse = {
      json: async () => ({ status: 'success', data: { status: 'success', wasmSizeBytes: 10, compileTimeMs: 1, wasmHash: 'x', logs: 'ok' } }),
    };
    render(<App />);
    fireEvent.click(screen.getByTestId('tab-compiler'));
    fireEvent.keyDown(document, { key: 'Enter', metaKey: true });
    await waitFor(() => {
      expect(screen.getByText('Size: 10 B')).toBeInTheDocument();
    });
  });

  it('saves a draft via the Cmd/Ctrl+S shortcut', () => {
    render(<App />);
    fireEvent.keyDown(document, { key: 's', metaKey: true });
    expect(localStorage.getItem('crucible:compile-draft')).not.toBeNull();
    expect(localStorage.getItem('crucible:draft-saved-at')).not.toBeNull();
  });

  it('opens the command palette via the Cmd/Ctrl+K shortcut', () => {
    render(<App />);
    expect(screen.queryByTestId('command-palette-modal')).not.toBeInTheDocument();
    fireEvent.keyDown(document, { key: 'k', metaKey: true });
    expect(screen.getByTestId('command-palette-modal')).toBeInTheDocument();
  });
});
