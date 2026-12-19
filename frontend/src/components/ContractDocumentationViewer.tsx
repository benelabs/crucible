import { useEffect, useState } from 'react';

export interface ContractDocumentation {
  title?: string;
  format?: 'markdown' | 'openapi' | string;
  content?: string;
  document?: string | Record<string, unknown>;
}

export interface ContractDocumentationViewerProps {
  endpoint?: string;
  contractId?: string;
}

const DEFAULT_ENDPOINT = 'http://localhost:3000/api/v1/contracts/documentation';

function documentText(payload: ContractDocumentation | string): string {
  if (typeof payload === 'string') return payload;
  const value = payload.content ?? payload.document ?? '';
  return typeof value === 'string' ? value : JSON.stringify(value, null, 2);
}

export function ContractDocumentationViewer({
  endpoint = import.meta.env.VITE_CONTRACT_DOCS_ENDPOINT ?? DEFAULT_ENDPOINT,
  contractId,
}: ContractDocumentationViewerProps) {
  const [documentation, setDocumentation] = useState<ContractDocumentation | string | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    const url = new URL(endpoint, window.location.origin);
    if (contractId) url.searchParams.set('contractId', contractId);

    setLoading(true);
    setError(null);
    fetch(url.toString(), { signal: controller.signal })
      .then(async (response) => {
        if (!response.ok) throw new Error(`Documentation request failed (${response.status})`);
        const contentType = response.headers.get('content-type') ?? '';
        return contentType.includes('json') ? response.json() : response.text();
      })
      .then((payload: ContractDocumentation | string) => setDocumentation(payload))
      .catch((reason: unknown) => {
        if (!controller.signal.aborted) {
          setError(reason instanceof Error ? reason.message : 'Unable to load contract documentation');
        }
      })
      .finally(() => {
        if (!controller.signal.aborted) setLoading(false);
      });

    return () => controller.abort();
  }, [contractId, endpoint]);

  return (
    <section className="container-panel contract-docs" aria-labelledby="contract-docs-title">
      <div className="panel-info-header">
        <div>
          <h2 id="contract-docs-title">Contract documentation</h2>
          <p>Generated OpenAPI and Markdown documentation for the selected contract.</p>
        </div>
      </div>
      {loading && <p role="status">Loading documentation…</p>}
      {error && <p role="alert" data-testid="contract-docs-error">{error}</p>}
      {!loading && !error && documentation && (
        <pre className="contract-docs-content" data-testid="contract-docs-content">
          {documentText(documentation)}
        </pre>
      )}
      {!loading && !error && !documentation && <p>No documentation was returned.</p>}
    </section>
  );
}

