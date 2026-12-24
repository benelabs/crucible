import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  Area,
  AreaChart,
} from 'recharts';
import { Zap, Activity, Cpu, Shield, ArrowRight, Download } from 'lucide-react';
import { Zap, Activity, Cpu, Shield, ArrowRight } from 'lucide-react';
import { useDemoMode } from '../hooks/useDemoMode';
import './GasCostEstimator.css';
import { downloadCsv, toCsv } from '../utils/csvExport';

export type ComplexityRisk = 'Low' | 'Medium' | 'High';

export interface GasHistoryPoint {
  time: string;
  cost: number;
  projected?: number;
}

export interface GasEstimatePayload {
  estimatedCost: number;
  source: 'api' | 'rpc';
  history?: GasHistoryPoint[];
}

export interface GasEstimateQuery {
  contractType: string;
  complexity: number;
  simulate: boolean;
}

export interface GasCostEstimatorProps {
  apiBaseUrl?: string;
  demoMode?: boolean;
  fetcher?: (query: GasEstimateQuery, signal: AbortSignal) => Promise<GasEstimatePayload>;
}

const SAMPLE_HISTORICAL_DATA: GasHistoryPoint[] = [
  { time: '10:00', cost: 1200 },
  { time: '10:05', cost: 1400 },
  { time: '10:10', cost: 1350 },
  { time: '10:15', cost: 1600 },
  { time: '10:20', cost: 1550 },
  { time: '10:25', cost: 1800 },
  { time: '10:30', cost: 1750 },
];

const CONTRACT_TYPES: ReadonlyArray<{
  id: string;
  name: string;
  baseGas: number;
  risk: ComplexityRisk;
}> = [
  { id: 'token', name: 'Token Transfer', baseGas: 1500, risk: 'Low' },
  { id: 'nft', name: 'NFT Mint', baseGas: 4500, risk: 'Medium' },
  { id: 'defi', name: 'DeFi Swap', baseGas: 8000, risk: 'High' },
  { id: 'custom', name: 'Custom Logic', baseGas: 12000, risk: 'High' },
];

export const GasCostEstimator: React.FC = () => {
  const demoMode = useDemoMode();
  const [selectedContract, setSelectedContract] = useState(contractTypes[0].id);
  const [complexity, setComplexity] = useState(1);
  const [isSimulating, setIsSimulating] = useState(false);

  const contract = contractTypes.find(c => c.id === selectedContract)!;

  // No real RPC-based cost simulator is wired up yet, so outside demo mode we
  // show nothing rather than a randomized number dressed up as a measurement.
  const estimatedCost = useMemo(() => {
    if (!demoMode) return null;
    return Math.floor(contract.baseGas * complexity * (1 + (Math.random() * 0.1)));
  }, [demoMode, contract.baseGas, complexity, isSimulating]); // added isSimulating to trigger re-calc on simulate
function isGasEstimatePayload(value: unknown): value is GasEstimatePayload {
  if (!value || typeof value !== 'object') return false;
  const record = value as Record<string, unknown>;
  return (
    typeof record.estimatedCost === 'number' &&
    Number.isFinite(record.estimatedCost) &&
    record.estimatedCost >= 0 &&
    (record.source === 'api' || record.source === 'rpc')
  );
}

async function fetchGasEstimateFromApi(
  query: GasEstimateQuery,
  signal: AbortSignal,
  apiBaseUrl: string,
): Promise<GasEstimatePayload> {
  const normalizedBase = apiBaseUrl.replace(/\/+$/, '');
  const params = new URLSearchParams({
    contractType: query.contractType,
    complexity: query.complexity.toFixed(1),
    simulate: String(query.simulate),
  });

  const response = await fetch(`${normalizedBase}/gas/estimate?${params.toString()}`, {
    method: 'GET',
    signal,
    headers: { Accept: 'application/json' },
  });

  if (!response.ok) {
    throw new Error(`Gas estimate request failed (${response.status})`);
  }

  const data: unknown = await response.json();
  if (!isGasEstimatePayload(data)) {
    throw new Error('Malformed gas estimate response');
  }

  return data;
}

export const GasCostEstimator: React.FC<GasCostEstimatorProps> = ({
  apiBaseUrl = process.env.NEXT_PUBLIC_API_BASE_URL || '/api/v1',
  demoMode = process.env.NEXT_PUBLIC_DEMO_MODE === 'true',
  fetcher,
}) => {
  const [selectedContract, setSelectedContract] = useState<string>(CONTRACT_TYPES[0].id);
  const [complexity, setComplexity] = useState<number>(1);
  const [simulationNonce, setSimulationNonce] = useState<number>(0);
  const [isSimulating, setIsSimulating] = useState<boolean>(false);

  const [estimatedCost, setEstimatedCost] = useState<number | null>(null);
  const [historySeries, setHistorySeries] = useState<GasHistoryPoint[]>([]);
  const [dataSource, setDataSource] = useState<'api' | 'rpc' | 'sample'>(
    demoMode ? 'sample' : 'api',
  );
  const [error, setError] = useState<string | null>(null);

  const requestSeqRef = useRef<number>(0);

  const contract = useMemo(
    () => CONTRACT_TYPES.find((c) => c.id === selectedContract) ?? CONTRACT_TYPES[0],
    [selectedContract],
  );

  useEffect(() => {
    if (demoMode) {
      const sampleEstimate = Math.round(contract.baseGas * complexity);
      setEstimatedCost(sampleEstimate);
      setHistorySeries(SAMPLE_HISTORICAL_DATA);
      setDataSource('sample');
      setError(null);
      setIsSimulating(false);
      return;
    }

    const controller = new AbortController();
    const requestId = ++requestSeqRef.current;
    const simulate = simulationNonce > 0;

    setIsSimulating(true);
    setError(null);

    const query: GasEstimateQuery = {
      contractType: contract.id,
      complexity,
      simulate,
    };

    const requestPromise = fetcher
      ? fetcher(query, controller.signal)
      : fetchGasEstimateFromApi(query, controller.signal, apiBaseUrl);

    requestPromise
      .then((payload) => {
        if (controller.signal.aborted || requestId !== requestSeqRef.current) return;
        setEstimatedCost(payload.estimatedCost);
        setHistorySeries(payload.history ?? []);
        setDataSource(payload.source);
        setError(null);
        setIsSimulating(false);
      })
      .catch((err: unknown) => {
        if (controller.signal.aborted || requestId !== requestSeqRef.current) return;
        const message = err instanceof Error ? err.message : 'Unable to fetch gas estimate';
        setError(message);
        setEstimatedCost(null);
        setHistorySeries([]);
        setIsSimulating(false);
      });

    return () => {
      controller.abort();
    };
  }, [apiBaseUrl, complexity, contract.baseGas, contract.id, demoMode, fetcher, simulationNonce]);

  const handleSimulate = () => {
    if (demoMode) return;
    setSimulationNonce((prev) => prev + 1);
  };

  const chartData = useMemo(() => {
    if (!demoMode) return [];
    return historicalData.map(d => ({
      ...d,
      projected: d.cost * (complexity * 0.8 + 0.2)
    }));
  }, [demoMode, complexity]);
    const baseSeries = dataSource === 'sample' ? SAMPLE_HISTORICAL_DATA : historySeries;
    return baseSeries.map((point) => ({
      ...point,
      projected:
        point.projected ?? Math.round(point.cost * (complexity * 0.8 + 0.2)),
    }));
  }, [complexity, dataSource, historySeries]);

  const isSampleData = demoMode || dataSource === 'sample';

  const exportCostReport = () => downloadCsv('crucible-cost-report.csv', toCsv(
    chartData.map(({ time, cost, projected }) => ({
      contract: contract.name,
      time,
      historicalCost: cost,
      projectedCost: Math.round(projected),
    })),
    ['contract', 'time', 'historicalCost', 'projectedCost'],
  ));

  return (
    <div className="gas-estimator-container">
      <div className="gas-estimator-header">
        <div className="header-icon-wrapper">
          <Zap className="header-icon" />
        </div>
        <div>
          <h2>Gas Cost Estimator</h2>
          <p>
            {isSampleData
              ? 'Sample data (demo mode) for Soroban contract estimation'
              : `Deterministic ${dataSource.toUpperCase()} estimation for Soroban contracts`}
          </p>
        </div>
      </div>

      <div className="gas-estimator-content">
        <div className="controls-section glass-panel">
          <h3 className="section-title">Configuration</h3>

          <div className="form-group">
            <label>Contract Type</label>
            <div className="contract-selector">
              {CONTRACT_TYPES.map((c) => (
                <button
                  key={c.id}
                  type="button"
                  className={`contract-btn ${selectedContract === c.id ? 'active' : ''}`}
                  onClick={() => setSelectedContract(c.id)}
                  data-testid={`select-${c.id}`}
                >
                  {c.name}
                </button>
              ))}
            </div>
          </div>

          <div className="form-group">
            <label>
              Complexity Multiplier: <span>{complexity.toFixed(1)}x</span>
            </label>
            <input
              type="range"
              min="1"
              max="5"
              step="0.1"
              value={complexity}
              onChange={(e) => setComplexity(parseFloat(e.target.value))}
              className="complexity-slider"
              data-testid="complexity-slider"
            />
          </div>

          <div className="stats-grid">
            <div className="stat-card">
              <Activity className="stat-icon" size={16} />
              <div className="stat-info">
                <span className="stat-label">Base Cost</span>
                <span className="stat-value">{contract.baseGas}</span>
              </div>
            </div>
            <div className="stat-card">
              <Shield className="stat-icon" size={16} />
              <div className="stat-info">
                <span className="stat-label">Risk Level</span>
                <span className={`stat-value risk-${contract.risk.toLowerCase()}`}>
                  {contract.risk}
                </span>
              </div>
            </div>
          </div>

          <button
            type="button"
            className={`simulate-btn ${isSimulating ? 'simulating' : ''}`}
            onClick={handleSimulate}
            disabled={isSimulating || demoMode}
            data-testid="simulate-btn"
          >
            {isSimulating ? 'Analyzing...' : 'Run Simulation'}
            {!isSimulating && <ArrowRight size={16} />}
          </button>
        </div>

        <div className="visualization-section glass-panel">
          <div className="estimation-result">
            <div className="result-header">
              <Cpu className="result-icon" />
              <h3>Estimated Execution Cost</h3>
              <button type="button" className="action-btn" onClick={exportCostReport} data-testid="export-cost-csv">
                <Download size={15} /> Export CSV
              </button>
              <span className="data-source-badge" data-testid="data-source-badge">
                {isSampleData ? 'Sample Data' : `${dataSource.toUpperCase()} Estimate`}
              </span>
            </div>
            {demoMode ? (
              <div className="result-value" data-testid="estimated-cost">
                {estimatedCost!.toLocaleString()} <span className="unit">stroops</span>
              </div>
            ) : (
              <div className="result-value-empty" data-testid="estimated-cost-unavailable">
                No live cost simulator connected. Enable demo mode to preview with simulated data.

            {error ? (
              <div role="alert" className="error-state" data-testid="estimator-error">
                {error}
              </div>
            ) : (
              <div className="result-value" data-testid="estimated-cost">
                {estimatedCost !== null ? estimatedCost.toLocaleString() : '—'}{' '}
                <span className="unit">stroops</span>
              </div>
            )}
          </div>

          <div className="chart-container" data-testid="chart-container">
            <h4 className="chart-title">Cost Projection Analysis</h4>
            {!demoMode && (
              <p className="chart-empty-note" data-testid="chart-empty-note">
                Historical cost data requires demo mode or a real RPC metrics source.
              </p>
            )}
            <h4 className="chart-title">
              {isSampleData ? 'Cost Projection Analysis (Sample)' : 'Cost Projection Analysis'}
            </h4>
            <ResponsiveContainer width="100%" height={250}>
              <AreaChart data={chartData} margin={{ top: 10, right: 10, left: -20, bottom: 0 }}>
                <defs>
                  <linearGradient id="colorCost" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#8b5cf6" stopOpacity={0.3} />
                    <stop offset="95%" stopColor="#8b5cf6" stopOpacity={0} />
                  </linearGradient>
                  <linearGradient id="colorProjected" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#06b6d4" stopOpacity={0.3} />
                    <stop offset="95%" stopColor="#06b6d4" stopOpacity={0} />
                  </linearGradient>
                </defs>
                <CartesianGrid strokeDasharray="3 3" stroke="#334155" vertical={false} />
                <XAxis
                  dataKey="time"
                  stroke="#94a3b8"
                  fontSize={12}
                  tickLine={false}
                  axisLine={false}
                />
                <YAxis
                  stroke="#94a3b8"
                  fontSize={12}
                  tickLine={false}
                  axisLine={false}
                  tickFormatter={(val) => `${val / 1000}k`}
                />
                <Tooltip
                  contentStyle={{
                    backgroundColor: 'rgba(15, 23, 42, 0.9)',
                    borderColor: '#334155',
                    borderRadius: '8px',
                  }}
                  itemStyle={{ color: '#e2e8f0' }}
                />
                <Area
                  type="monotone"
                  dataKey="cost"
                  stroke="#8b5cf6"
                  strokeWidth={2}
                  fillOpacity={1}
                  fill="url(#colorCost)"
                  name={isSampleData ? 'Sample Historical Cost' : 'Historical Cost'}
                />
                <Area
                  type="monotone"
                  dataKey="projected"
                  stroke="#06b6d4"
                  strokeWidth={2}
                  fillOpacity={1}
                  fill="url(#colorProjected)"
                  name="Projected Cost"
                />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        </div>
      </div>
    </div>
  );
};