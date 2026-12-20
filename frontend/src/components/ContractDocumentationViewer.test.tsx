import { render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ContractDocumentationViewer } from './ContractDocumentationViewer';

afterEach(() => vi.restoreAllMocks());

describe('ContractDocumentationViewer', () => {
  it('renders markdown returned by the documentation endpoint', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({
      ok: true,
      headers: { get: () => 'application/json' },
      json: async () => ({ format: 'markdown', content: '# Escrow API' }),
    }));

    render(<ContractDocumentationViewer endpoint="/docs" contractId="escrow" />);

    await waitFor(() => expect(screen.getByTestId('contract-docs-content')).toHaveTextContent('# Escrow API'));
    expect(fetch).toHaveBeenCalledWith(expect.stringContaining('contractId=escrow'), expect.anything());
  });

  it('shows a useful error when the backend rejects the request', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: false, status: 503 }));
    render(<ContractDocumentationViewer endpoint="/docs" />);

    await waitFor(() => expect(screen.getByTestId('contract-docs-error')).toHaveTextContent('503'));
  });
});

