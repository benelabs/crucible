import React, { useEffect, useState } from 'react';
import { fetchDashboardDataServer } from './rsc/rsc';
import type { DashboardServerData } from './rsc/rsc';
import './MultiChainDashboard.css';

export const RscDashboard: React.FC = () => {
  const [data, setData] = useState<DashboardServerData | null>(null);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let isMounted = true;
    setLoading(true);
    setError(null);

    fetchDashboardDataServer()
      .then((serverData) => {
        if (isMounted) {
          setData(serverData);
          setLoading(false);
        }
      })
      .catch((err: unknown) => {
        if (isMounted) {
          setError(err instanceof Error ? err.message : 'Failed to load dashboard data.');
          setLoading(false);
        }
      });

    return () => {
      isMounted = false;
    };
  }, []);

  if (loading) {
    return (
      <div className="rsc-dashboard-loading" data-testid="rsc-loading">
        <p>Loading dashboard…</p>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="rsc-dashboard-error" data-testid="rsc-error" role="alert">
        <p>Unable to load dashboard data.</p>
        {error && <p className="rsc-error-detail">{error}</p>}
      </div>
    );
  }

  return (
    <div className="rsc-dashboard-container" data-testid="rsc-dashboard">
      <header className="rsc-dashboard-header">
        <h2>Crucible RSC Dashboard</h2>
        <span className="rsc-badge">Live</span>
      </header>

      <div className="rsc-grid">
        <div className="rsc-card" data-testid="active-contracts-card">
          <h3>Active Contracts</h3>
          <p className="rsc-value">{data.contractsActive}</p>
        </div>

        <div className="rsc-card" data-testid="transactions-card">
          <h3>Total Transactions</h3>
          <p className="rsc-value">{data.totalTransactions.toLocaleString()}</p>
        </div>

        <div className="rsc-card" data-testid="health-card">
          <h3>System Status</h3>
          <p className="rsc-value status-ok">{data.systemHealth}</p>
        </div>

        <div className="rsc-card" data-testid="latency-card">
          <h3>Avg Response Latency</h3>
          <p className="rsc-value">{data.responseLatencyMs} ms</p>
        </div>
      </div>
    </div>
  );
};

export default RscDashboard;
