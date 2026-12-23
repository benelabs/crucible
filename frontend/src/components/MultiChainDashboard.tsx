import React, { useState, useEffect } from 'react';
import { Globe, Plus, Trash2, CheckCircle2, AlertTriangle, Cpu, Link2, Key, Activity } from 'lucide-react';
import { useDemoMode } from '../hooks/useDemoMode';
import './MultiChainDashboard.css';
import {
  DEFAULT_NETWORKS,
  checkNetworkHealth,
  getHealthRetryDelay,
  HEALTH_POLL_INTERVAL_MS,
  HEALTH_RETRY_MAX_MS,
  loadCustomNetworks,
  RPC_TIMEOUT_MS,
  saveCustomNetworks,
  validateCustomNetwork,
} from './multiChainNetworks';
import type { NetworkConfig, NetworkHealth } from './multiChainNetworks';

function persistNetworks(networks: NetworkConfig[], isProduction: boolean): string | null {
  try {
    return saveCustomNetworks(window.localStorage, networks, isProduction);
  } catch {
    return 'Custom networks could not be saved to browser storage. Check available storage and try again.';
  }
}

function getInitialNetworkConfig(isProduction: boolean): {
  networks: NetworkConfig[];
  storageError: string | null;
} {
  try {
    const loaded = loadCustomNetworks(window.localStorage, isProduction);
    return {
      networks: loaded.networks.length > 0 ? [...DEFAULT_NETWORKS, ...loaded.networks] : DEFAULT_NETWORKS,
      storageError: loaded.error,
    };
  } catch {
    return {
      networks: DEFAULT_NETWORKS,
      storageError: 'Custom networks could not be loaded from browser storage.',
    };
  }
}

const EMPTY_HEALTH: NetworkHealth = {
  status: 'pending',
  pingMs: null,
  latestLedger: null,
};

interface MultiChainDashboardProps {
  fetchImpl?: typeof fetch;
  isProduction?: boolean;
  healthTimeoutMs?: number;
  healthPollIntervalMs?: number;
}

export const MultiChainDashboard: React.FC<MultiChainDashboardProps> = ({
  fetchImpl,
  isProduction = import.meta.env.PROD,
  healthTimeoutMs = RPC_TIMEOUT_MS,
  healthPollIntervalMs = HEALTH_POLL_INTERVAL_MS,
}) => {
  const [initialNetworkConfig] = useState(() => getInitialNetworkConfig(isProduction));
  const [networks, setNetworks] = useState<NetworkConfig[]>(initialNetworkConfig.networks);
  const [healthByNetwork, setHealthByNetwork] = useState<Record<string, NetworkHealth>>({});
  const [selectedNetwork, setSelectedNetwork] = useState<string>('testnet');
  const [showAddForm, setShowAddForm] = useState<boolean>(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [storageError, setStorageError] = useState<string | null>(initialNetworkConfig.storageError);
  
interface Network {
  id: string;
  name: string;
  rpcUrl: string;
  passphrase: string;
  status: 'online' | 'offline' | 'unknown';
  pingMs: number | null;
  latestLedger: number | null;
  activeContractsCount: number | null;
  isCustom?: boolean;
}

const NETWORK_IDENTITY: Array<Pick<Network, 'id' | 'name' | 'rpcUrl' | 'passphrase'>> = [
  {
    id: 'mainnet',
    name: 'Soroban Mainnet',
    rpcUrl: 'https://soroban-mainnet.stellar.org:443',
    passphrase: 'Public Global Stellar Network ; October 2015',
  },
  {
    id: 'testnet',
    name: 'Soroban Testnet',
    rpcUrl: 'https://soroban-testnet.stellar.org',
    passphrase: 'Test SDF Network ; September 2015',
  },
  {
    id: 'futurenet',
    name: 'Soroban Futurenet',
    rpcUrl: 'https://rpc-futurenet.stellar.org',
    passphrase: 'Test SDF Future Network ; October 2022',
  },
  {
    id: 'sandbox',
    name: 'Local Sandbox',
    rpcUrl: 'http://localhost:8000',
    passphrase: 'Standalone Network ; Standalone',
  },
];

// Simulated health metrics, used only in demo mode. No network pinging
// actually happens anywhere in this component (see issue #1429) — outside
// demo mode these fields are reported as unknown rather than faked.
const DEMO_METRICS: Record<string, Pick<Network, 'status' | 'pingMs' | 'latestLedger' | 'activeContractsCount'>> = {
  mainnet: { status: 'online', pingMs: 82, latestLedger: 1045231, activeContractsCount: 1420 },
  testnet: { status: 'online', pingMs: 34, latestLedger: 452934, activeContractsCount: 328 },
  futurenet: { status: 'online', pingMs: 56, latestLedger: 98124, activeContractsCount: 94 },
  sandbox: { status: 'online', pingMs: 2, latestLedger: 4239, activeContractsCount: 15 },
};

function buildDefaultNetworks(demoMode: boolean): Network[] {
  return NETWORK_IDENTITY.map(identity => ({
    ...identity,
    ...(demoMode
      ? DEMO_METRICS[identity.id]
      : { status: 'unknown' as const, pingMs: null, latestLedger: null, activeContractsCount: null }),
  }));
}

export const MultiChainDashboard: React.FC = () => {
  const demoMode = useDemoMode();
  const [networks, setNetworks] = useState<Network[]>(() => buildDefaultNetworks(demoMode));
  const [selectedNetwork, setSelectedNetwork] = useState<string>('testnet');
  const [showAddForm, setShowAddForm] = useState<boolean>(false);

  // Form fields
  const [newName, setNewName] = useState<string>('');
  const [newRpc, setNewRpc] = useState<string>('');
  const [newPassphrase, setNewPassphrase] = useState<string>('');

  useEffect(() => {
    const controller = new AbortController();
    const timers = new Set<number>();

    networks.forEach((network) => {
      let failures = 0;
      const schedulePoll = (poll: () => Promise<void>, delay: number) => {
        const timer = window.setTimeout(() => {
          timers.delete(timer);
          void poll();
        }, delay);
        timers.add(timer);
      };

      const poll = async () => {
        const result = await checkNetworkHealth(network, {
          fetchImpl,
          timeoutMs: healthTimeoutMs,
          signal: controller.signal,
        });
        if (controller.signal.aborted) return;

        setHealthByNetwork((current) => ({ ...current, [network.id]: result }));
        if (result.status === 'online') failures = 0;
        const delay = result.status === 'online' ? healthPollIntervalMs : getHealthRetryDelay(++failures);
        schedulePoll(poll, Math.min(delay, HEALTH_RETRY_MAX_MS));
      };

      void poll();
    });

    return () => {
      controller.abort();
      timers.forEach(window.clearTimeout);
      timers.clear();
    };
  }, [networks, fetchImpl, healthTimeoutMs, healthPollIntervalMs]);
    const defaults = buildDefaultNetworks(demoMode);
    const saved = localStorage.getItem('crucible_custom_networks');
    if (saved) {
      try {
        const parsed = JSON.parse(saved) as Network[];
        setNetworks([...defaults, ...parsed]);
        return;
      } catch (e) {
        console.error('Failed to parse custom networks', e);
      }
    }
    setNetworks(defaults);
  }, [demoMode]);

  const handleAddNetwork = (e: React.FormEvent) => {
    e.preventDefault();
    const input = {
      name: newName.trim(),
      rpcUrl: newRpc.trim(),
      passphrase: newPassphrase.trim(),
    };
    const validationError = validateCustomNetwork(input, isProduction);
    if (validationError) {
      setFormError(validationError);
      return;
    }

    const newNet: NetworkConfig = {
      id: `custom-${Date.now()}`,
      ...input,
    // No real RPC ping/ledger lookup happens here — only fabricate these
    // numbers in demo mode, otherwise report them honestly as unknown.
    const newNet: Network = {
      id: `custom-${Date.now()}`,
      name: newName,
      rpcUrl: newRpc,
      passphrase: newPassphrase,
      status: demoMode ? 'online' : 'unknown',
      pingMs: demoMode ? Math.floor(Math.random() * 40) + 5 : null,
      latestLedger: demoMode ? Math.floor(Math.random() * 5000) + 100 : null,
      activeContractsCount: demoMode ? 0 : null,
      isCustom: true,
    };

    const defaults = buildDefaultNetworks(demoMode);
    const updated = [...networks.filter(n => n.isCustom), newNet];
    const saveError = persistNetworks(updated, isProduction);
    if (saveError) {
      setStorageError(saveError);
      return;
    }

    setStorageError(null);
    setFormError(null);
    setNetworks([...DEFAULT_NETWORKS, ...updated]);
    localStorage.setItem('crucible_custom_networks', JSON.stringify(updated));
    setNetworks([...defaults, ...updated]);
    setSelectedNetwork(newNet.id);

    // Reset form
    setNewName('');
    setNewRpc('');
    setNewPassphrase('');
    setShowAddForm(false);
  };

  const handleDeleteNetwork = (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    const customOnly = networks.filter(n => n.isCustom && n.id !== id);
    const saveError = persistNetworks(customOnly, isProduction);
    if (saveError) {
      setStorageError(saveError);
      return;
    }

    setStorageError(null);
    setNetworks([...DEFAULT_NETWORKS, ...customOnly]);
    localStorage.setItem('crucible_custom_networks', JSON.stringify(customOnly));
    setNetworks([...buildDefaultNetworks(demoMode), ...customOnly]);
    if (selectedNetwork === id) {
      setSelectedNetwork('testnet');
    }
  };

  const selectedNetObj = networks.find(n => n.id === selectedNetwork) || networks[1];
  const selectedHealth = healthByNetwork[selectedNetObj.id] ?? EMPTY_HEALTH;

  return (
    <div className="multichain-container">
      <div className="multichain-header">
        <div className="header-icon-wrapper">
          <Globe className="header-icon" />
        </div>
        <div>
          <h2>Multi-Chain Support</h2>
          <p>Deploy, monitor and switch between Stellar and Soroban network nodes</p>
        </div>
      </div>

      {storageError && <p role="alert" className="network-error">{storageError}</p>}

      <div className="multichain-content">
        <div className="networks-panel glass-panel">
          <div className="panel-header">
            <h3 className="section-title">Configured Networks</h3>
            <button 
              className="add-network-trigger"
              onClick={() => setShowAddForm(!showAddForm)}
              data-testid="add-network-toggle"
            >
              <Plus size={16} />
              Add Network
            </button>
          </div>

          {showAddForm && (
            <form onSubmit={handleAddNetwork} className="add-network-form glass-panel" data-testid="add-network-form">
              <h4>Add Custom Network</h4>
              <div className="form-group">
                <label htmlFor="network-name">Network Name</label>
                <input 
                  id="network-name"
                  type="text" 
                  value={newName} 
                  onChange={e => setNewName(e.target.value)} 
                  placeholder="e.g. My Local Validator"
                  required
                />
              </div>
              <div className="form-group">
                <label htmlFor="rpc-url">RPC Node URL</label>
                <input 
                  id="rpc-url"
                  type="url" 
                  value={newRpc} 
                  onChange={e => setNewRpc(e.target.value)} 
                  placeholder="http://127.0.0.1:8000"
                  required
                />
              </div>
              <div className="form-group">
                <label htmlFor="passphrase">Network Passphrase</label>
                <input 
                  id="passphrase"
                  type="text" 
                  value={newPassphrase} 
                  onChange={e => setNewPassphrase(e.target.value)} 
                  placeholder="e.g. Standalone Network ; Standalone"
                  required
                />
              </div>
              {formError && <p role="alert" className="network-error">{formError}</p>}
              <div className="form-actions">
                <button type="button" className="btn-cancel" onClick={() => setShowAddForm(false)}>Cancel</button>
                <button type="submit" className="btn-submit">Add Node</button>
              </div>
            </form>
          )}

          <div className="networks-list">
            {networks.map(net => (
              <div 
                key={net.id}
                className={`network-card ${selectedNetwork === net.id ? 'active' : ''}`}
                onClick={() => setSelectedNetwork(net.id)}
                data-testid={`network-card-${net.id}`}
              >
                <div className="card-top">
                  <div className="net-info">
                    <span className="net-name">{net.name}</span>
                    {net.isCustom && <span className="custom-badge">Custom</span>}
                  </div>
                  <div className="status-indicator">
                    <span className={`status-dot ${healthByNetwork[net.id]?.status ?? 'pending'}`}></span>
                    <span className="status-text" data-testid={`network-status-${net.id}`}>
                      {healthByNetwork[net.id]?.status ?? 'checking'}
                    </span>
                  </div>
                </div>

                <div className="card-details">
                  <div className="detail-row">
                    <Link2 size={12} className="detail-icon" />
                    <span className="detail-val truncate">{net.rpcUrl}</span>
                  </div>
                </div>

                {net.isCustom && (
                  <button 
                    className="delete-net-btn"
                    onClick={(e) => handleDeleteNetwork(net.id, e)}
                    data-testid={`delete-network-${net.id}`}
                    aria-label={`Delete network ${net.name}`}
                  >
                    <Trash2 size={14} />
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>

        <div className="active-network-details glass-panel" data-testid="active-network-details">
          <div className="details-header">
            <Cpu className="details-header-icon" />
            <div>
              <h3>Active Network Connection</h3>
              <p className="active-net-name">{selectedNetObj.name}</p>
            </div>
          </div>
          {selectedHealth.error && <p role="status" className="network-error">{selectedHealth.error}</p>}

          <div className="network-meta-grid">
            <div className="meta-card">
              <Activity size={18} className="meta-icon" />
              <div className="meta-info">
                <span className="meta-label">Node Ping</span>
                <span className="meta-value">{selectedHealth.pingMs === null ? '—' : `${selectedHealth.pingMs} ms`}</span>
                <span className="meta-value">{selectedNetObj.pingMs !== null ? `${selectedNetObj.pingMs} ms` : 'Unknown'}</span>
              </div>
            </div>

            <div className="meta-card">
              <CheckCircle2 size={18} className="meta-icon" />
              <div className="meta-info">
                <span className="meta-label">Latest Ledger</span>
                <span className="meta-value">{selectedHealth.latestLedger === null ? '—' : `#${selectedHealth.latestLedger.toLocaleString()}`}</span>
                <span className="meta-value">{selectedNetObj.latestLedger !== null ? `#${selectedNetObj.latestLedger.toLocaleString()}` : 'Unknown'}</span>
              </div>
            </div>

            <div className="meta-card">
              <AlertTriangle size={18} className="meta-icon" />
              <div className="meta-info">
                <span className="meta-label">Active Contracts</span>
                <span className="meta-value" title="The Soroban RPC API does not provide a network-wide contract count">N/A</span>
                <span className="meta-value">{selectedNetObj.activeContractsCount ?? 'Unknown'}</span>
              </div>
            </div>
          </div>

          {!demoMode && (
            <p className="network-metrics-note" data-testid="network-metrics-note">
              No live RPC health checks are wired up yet — enable demo mode to preview with simulated metrics.
            </p>
          )}

          <div className="config-block">
            <h4>Node Endpoint Config</h4>
            <div className="config-item">
              <div className="config-label"><Link2 size={12} /> RPC Endpoint</div>
              <div className="config-value" data-testid="details-rpc-url">{selectedNetObj.rpcUrl}</div>
            </div>
            <div className="config-item">
              <div className="config-label"><Key size={12} /> Network Passphrase</div>
              <div className="config-value passphrase" data-testid="details-passphrase">{selectedNetObj.passphrase}</div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
