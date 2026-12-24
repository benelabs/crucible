import React from 'react';
import { WifiOff } from 'lucide-react';
import { useNetworkStatus } from '../hooks/useNetworkStatus';

/** App-shell banner shown whenever the shared backend/RPC health check fails, with a manual retry. */
export const NetworkStatusBanner: React.FC = () => {
  const { status, retryNow } = useNetworkStatus();
  if (status !== 'unreachable') return null;

  return (
    <div className="network-status-banner" role="alert" data-testid="network-status-banner">
      <WifiOff size={15} />
      <span>Backend unreachable — some features may not work until it recovers.</span>
      <button type="button" onClick={retryNow} data-testid="network-status-retry">
        Retry now
      </button>
    </div>
  );
};
