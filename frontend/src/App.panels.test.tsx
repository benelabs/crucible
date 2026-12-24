import { render, screen, fireEvent, waitFor, act } from '@testing-library/react';
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import App from './App';

function jsonResponse(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  });
}

/** A fetch whose promise is resolved by the test. */
function deferredFetch() {
  let resolve: (r: Response) => void = () => {};
  const fetchMock = vi.fn((_url: string, init?: RequestInit) => {
    return new Promise<Response>((res) => {
      resolve = res;
      init?.signal?.addEventListener('abort', () => res(new Response(null, { status: 499 })));
    });
  });
  return { fetchMock, resolve: (r: Response) => resolve(r) };
}

const COMPILE_URL = 'http://localhost:3000/api/v1/contracts/compile';
const ANALYZE_URL = 'http://localhost:3000/api/v1/contracts/analyze-dependencies';

describe('App panels: loading, empty, error and success states', () => {
  beforeEach(() => {
    vi.stubGlobal('fetch', vi.fn());
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  describe('Compiler Service', () => {
    it('shows the empty prompt before any compile', () => {
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-compiler'));

      expect(screen.getByTestId('compiler-empty')).toBeInTheDocument();
      expect(screen.queryByTestId('compiler-error')).not.toBeInTheDocument();
    });

    it('shows a loading state and disables submit while the request is in flight', async () => {
      const { fetchMock, resolve } = deferredFetch();
      vi.stubGlobal('fetch', fetchMock);
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-compiler'));

      fireEvent.click(screen.getByTestId('compile-button'));

      expect(screen.getByTestId('compiler-loading')).toBeInTheDocument();
      expect(screen.getByTestId('compile-button')).toBeDisabled();

      await act(async () => {
        resolve(jsonResponse(200, { status: 'success', data: { status: 'success', logs: 'built', wasmSizeBytes: 2048, compileTimeMs: 90, wasmHash: 'abc123' } }));
      });

      await waitFor(() => expect(screen.getByTestId('compiler-result')).toHaveTextContent('Size: 2048 B'));
      expect(screen.getByTestId('compile-button')).not.toBeDisabled();
    });

    it('shows the backend error message and HTTP status, not a fake build log', async () => {
      vi.mocked(fetch).mockResolvedValueOnce(jsonResponse(422, { status: 'error', error: 'syntax error at line 3' }));
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-compiler'));

      fireEvent.click(screen.getByTestId('compile-button'));

      const error = await screen.findByTestId('compiler-error');
      expect(error).toHaveTextContent('syntax error at line 3');
      expect(error).toHaveTextContent('HTTP 422');
      expect(screen.queryByText('WASM SHA256:')).not.toBeInTheDocument();
    });

    it('reports an unreachable service as an error without an HTTP code', async () => {
      vi.mocked(fetch).mockRejectedValueOnce(new TypeError('Failed to fetch'));
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-compiler'));

      fireEvent.click(screen.getByTestId('compile-button'));

      const error = await screen.findByTestId('compiler-error');
      expect(error).toHaveTextContent('Could not reach the service: Failed to fetch');
      expect(error).not.toHaveTextContent('HTTP');
    });

    it('retries the compile request from the error view', async () => {
      vi.mocked(fetch)
        .mockResolvedValueOnce(jsonResponse(503, { status: 'error', error: 'compiler busy' }))
        .mockResolvedValueOnce(jsonResponse(200, { status: 'success', data: { status: 'success', logs: 'ok', wasmSizeBytes: 7, compileTimeMs: 1, wasmHash: 'h' } }));
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-compiler'));
      fireEvent.click(screen.getByTestId('compile-button'));

      fireEvent.click(await screen.findByTestId('compiler-error-retry'));

      await waitFor(() => expect(screen.getByTestId('compiler-result')).toHaveTextContent('Size: 7 B'));
      expect(fetch).toHaveBeenCalledTimes(2);
      expect(vi.mocked(fetch).mock.calls[1][0]).toBe(COMPILE_URL);
    });
  });

  describe('Dependency Analyzer', () => {
    it('never renders a failed analysis as a clean result', async () => {
      vi.mocked(fetch).mockResolvedValueOnce(jsonResponse(500, { status: 'error', error: 'advisory database unavailable' }));
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-dependencies'));

      fireEvent.click(screen.getByTestId('analyze-button'));

      const error = await screen.findByTestId('analyzer-error');
      expect(error).toHaveTextContent('advisory database unavailable');
      expect(error).toHaveTextContent('HTTP 500');
      expect(screen.queryByText('Vulnerabilities:')).not.toBeInTheDocument();
    });

    it('shows loading while the audit runs', async () => {
      const { fetchMock, resolve } = deferredFetch();
      vi.stubGlobal('fetch', fetchMock);
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-dependencies'));

      fireEvent.click(screen.getByTestId('analyze-button'));
      expect(screen.getByTestId('analyzer-loading')).toBeInTheDocument();
      expect(screen.getByTestId('analyze-button')).toBeDisabled();

      await act(async () => {
        resolve(jsonResponse(200, { status: 'success', data: { dependencies: [], cyclesDetected: false, vulnerabilityCount: 0 } }));
      });
      await screen.findByTestId('analyzer-empty');
    });

    it('shows an empty state when the manifest has no dependencies', async () => {
      vi.mocked(fetch).mockResolvedValueOnce(jsonResponse(200, { status: 'success', data: { dependencies: [], cyclesDetected: false, vulnerabilityCount: 0 } }));
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-dependencies'));

      fireEvent.click(screen.getByTestId('analyze-button'));

      expect(await screen.findByTestId('analyzer-empty')).toHaveTextContent('No dependencies were found');
      expect(screen.queryByTestId('analyzer-error')).not.toBeInTheDocument();
    });

    it('renders the dependency table on success', async () => {
      vi.mocked(fetch).mockResolvedValueOnce(jsonResponse(200, {
        status: 'success',
        data: {
          dependencies: [{ name: 'soroban-sdk', version: '25.0.0', status: 'ok' }],
          cyclesDetected: false,
          vulnerabilityCount: 0,
        },
      }));
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-dependencies'));

      fireEvent.click(screen.getByTestId('analyze-button'));

      expect(await screen.findByText('soroban-sdk')).toBeInTheDocument();
      expect(screen.getByText('25.0.0')).toBeInTheDocument();
    });

    it('retries the audit from the error view', async () => {
      vi.mocked(fetch)
        .mockRejectedValueOnce(new TypeError('Failed to fetch'))
        .mockResolvedValueOnce(jsonResponse(200, { status: 'success', data: { dependencies: [], cyclesDetected: false, vulnerabilityCount: 0 } }));
      render(<App />);
      fireEvent.click(screen.getByTestId('tab-dependencies'));
      fireEvent.click(screen.getByTestId('analyze-button'));

      fireEvent.click(await screen.findByTestId('analyzer-error-retry'));

      expect(await screen.findByTestId('analyzer-empty')).toBeInTheDocument();
      expect(vi.mocked(fetch).mock.calls[1][0]).toBe(ANALYZE_URL);
    });
  });

  it('aborts an in-flight request on unmount', () => {
    const { fetchMock } = deferredFetch();
    vi.stubGlobal('fetch', fetchMock);
    const { unmount } = render(<App />);
    fireEvent.click(screen.getByTestId('tab-compiler'));
    fireEvent.click(screen.getByTestId('compile-button'));

    const signal = (fetchMock.mock.calls[0][1] as RequestInit).signal as AbortSignal;
    expect(signal.aborted).toBe(false);

    unmount();

    expect(signal.aborted).toBe(true);
  });
});
