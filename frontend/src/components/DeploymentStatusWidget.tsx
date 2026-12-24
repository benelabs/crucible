import { useCallback, useEffect, useState } from 'react';
import { RefreshCw } from 'lucide-react';
import { AsyncLoadingState } from './AsyncLoadingState';

type Deployment = { id: string; contract_id: string; status: string; error_message?: string | null; last_checked_at?: string };
export function DeploymentStatusWidget() {
  const [deployments, setDeployments] = useState<Deployment[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const refresh = useCallback(async () => { setLoading(true); setError(null); try { const response = await fetch('/api/v1/deployments'); if (!response.ok) throw new Error(`HTTP ${response.status}`); setDeployments(await response.json()); } catch (reason) { setError(reason instanceof Error ? reason.message : 'Unable to load deployment status'); } finally { setLoading(false); } }, []);
  useEffect(() => { void refresh(); const timer = setInterval(() => void refresh(), 15000); return () => clearInterval(timer); }, [refresh]);
  if (loading && deployments.length === 0) return <AsyncLoadingState label="Loading deployment status…" />;
  return <section aria-label="Contract deployment status" data-testid="deployment-status-widget" className="glass-panel p-5"><div className="flex items-center justify-between"><h2>Deployment status</h2><button type="button" onClick={() => void refresh()} aria-label="Refresh deployment status"><RefreshCw size={16} /></button></div>{error && <p role="alert">{error}</p>}<ul>{deployments.map((deployment) => <li key={deployment.id}><strong>{deployment.contract_id}</strong> <span aria-label={`status ${deployment.status}`}>{deployment.status}</span>{deployment.error_message && <small>{deployment.error_message}</small>}</li>)}</ul>{!error && deployments.length === 0 && <p>No deployments reported.</p>}</section>;
}
