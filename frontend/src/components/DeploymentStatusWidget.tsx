import { CheckCircle2, CircleAlert, LoaderCircle } from 'lucide-react';

export type DeploymentStatus = 'idle' | 'loading' | 'success' | 'failure';

export function DeploymentStatusWidget({ status, message }: { status: DeploymentStatus; message?: string }) {
  const labels = { idle: 'Ready to deploy', loading: 'Deployment in progress', success: 'Deployment succeeded', failure: 'Deployment failed' };
  return <section aria-live="polite" data-testid="deployment-status-widget" className={`deployment-status deployment-status--${status}`}>
    {status === 'loading' ? <LoaderCircle size={18} className="spin" /> : status === 'success' ? <CheckCircle2 size={18} /> : status === 'failure' ? <CircleAlert size={18} /> : null}
    <div><strong>{labels[status]}</strong>{message && <small>{message}</small>}</div>
  </section>;
}
