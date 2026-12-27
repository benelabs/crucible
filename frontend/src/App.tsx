import { Suspense, useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { LanguageSwitcher } from './components/LanguageSwitcher';
import { DeveloperOnboardingTutorial } from './components/DeveloperOnboardingTutorial';
import { AdminRouteGuard, type PortalUser } from './components/AdminRouteGuard';
import { lazyTab } from './components/lazyTab';
import { TabErrorBoundary } from './components/TabErrorBoundary';
import { ThemeToggle } from './components/ThemeToggle';
import { DeploymentStatusWidget, type DeploymentStatus } from './components/DeploymentStatusWidget';
import { AsyncStatus } from './components/AsyncStatus';
import { ServiceErrorNotice } from './components/ServiceErrorNotice';
import { failureFromNetworkError, failureFromResponse, type ServiceFailure } from './serviceFailure';
import { CommandPalette, type PaletteCommand } from './components/CommandPalette';
import { DemoModeBanner } from './components/DemoModeBanner';
import { NetworkStatusBanner } from './components/NetworkStatusBanner';
import { AsyncLoadingState } from './components/AsyncLoadingState';
import { DeploymentStatusWidget } from './components/DeploymentStatusWidget';
import { useKeyboardShortcuts } from './hooks/useKeyboardShortcuts';
import { Terminal, ShieldAlert, Cpu, Globe, Zap, Settings, RefreshCw, BookOpen, Wallet, Activity, Layers, GitBranch, type LucideIcon } from 'lucide-react';
import './App.css';

type Tab = 'tutorial' | 'events' | 'simulator' | 'metrics' | 'multichain' | 'abi' | 'compiler' | 'dependencies' | 'graph' | 'wallet' | 'abiform' | 'flowchart' | 'debugger' | 'docs' | 'admin' | 'deployments';

// Visible tabs in display order. Also defines the arrow-key navigation order.
const TAB_ITEMS: { id: Tab; label: string; Icon: LucideIcon }[] = [
  { id: 'tutorial', label: 'Tutorial', Icon: BookOpen },
  { id: 'events', label: 'Event Listener', Icon: Activity },
  { id: 'simulator', label: 'Tx Simulator', Icon: Layers },
  { id: 'metrics', label: 'Gas Estimator', Icon: Zap },
  { id: 'multichain', label: 'Node Manager', Icon: Globe },
  { id: 'abi', label: 'ABI Explorer', Icon: Cpu },
  { id: 'compiler', label: 'Compiler Service', Icon: Terminal },
  { id: 'dependencies', label: 'Dep Analyzer', Icon: ShieldAlert },
  { id: 'graph', label: 'Dep Graph', Icon: GitBranch },
  { id: 'wallet', label: 'Wallet', Icon: Wallet },
  { id: 'docs', label: 'Docs', Icon: BookOpen },
  { id: 'admin', label: 'Admin', Icon: ShieldAlert },
];

const PANEL_ID = 'dashboard-panel';

// Dashboard tabs other than the default Tutorial load on demand, so heavy
// dependencies such as recharts stay out of the initial bundle.
const EventListenerDashboard = lazyTab(() => import('./components/EventListenerDashboard'), 'EventListenerDashboard');
const TransactionSimulator = lazyTab(() => import('./components/TransactionSimulator'), 'TransactionSimulator');
const GasCostEstimator = lazyTab(() => import('./components/GasCostEstimator'), 'GasCostEstimator');
const GasTrendChart = lazyTab(() => import('./components/GasTrendChart'), 'GasTrendChart');
const MultiChainDashboard = lazyTab(() => import('./components/MultiChainDashboard'), 'MultiChainDashboard');
const ContractAbiExplorer = lazyTab(() => import('./components/ContractAbiExplorer'), 'ContractAbiExplorer');
const WalletConnector = lazyTab(() => import('./components/WalletConnector'), 'WalletConnector');
const DependencyGraphVisualizer = lazyTab(() => import('./components/DependencyGraphVisualizer'), 'DependencyGraphVisualizer');
const AbiFormGenerator = lazyTab(() => import('./components/AbiFormGenerator'), 'AbiFormGenerator');
const ContractFlowchartVisualizer = lazyTab(() => import('./components/ContractFlowchartVisualizer'), 'ContractFlowchartVisualizer');
const TransactionTimeTravelDebugger = lazyTab(() => import('./components/TransactionTimeTravelDebugger'), 'TransactionTimeTravelDebugger');
const ContractDocumentationViewer = lazyTab(() => import('./components/ContractDocumentationViewer'), 'ContractDocumentationViewer');

function tabId(id: Tab): string {
  return `tab-${id}`;
}

// Shapes returned by the local compiler and dependency-analyzer endpoints.
type CompileResult =
  | { status: 'success'; logs: string; wasmSizeBytes: number; compileTimeMs: number; wasmHash: string }
  | { status: 'failed'; logs: string };

type DependencyRow = { name: string; version: string; status: string };

type AnalyzeResult = {
  dependencies: DependencyRow[];
  cyclesDetected: boolean;
  vulnerabilityCount: number;
};

function readPortalUser(): PortalUser | null {
  try {
    const stored = localStorage.getItem('crucible.user');
    return stored ? JSON.parse(stored) as PortalUser : null;
  } catch {
    return null;
  }
}

/** Every request-backed panel moves through the same four views. */
export type PanelStatus<T> =
  | { kind: 'idle' }
  | { kind: 'loading' }
  | { kind: 'error'; message: string; httpStatus: number | null }
  | { kind: 'success'; data: T };

export interface CompileData {
  status: string;
  logs?: string;
  wasmSizeBytes?: number;
  compileTimeMs?: number;
  wasmHash?: string;
}

export interface DependencyEntry {
  name: string;
  version: string;
  status: string;
}

export interface AnalysisData {
  dependencies: DependencyEntry[];
  cyclesDetected: boolean;
  vulnerabilityCount: number;
}

type EnvelopeResult<T> =
  | { ok: true; data: T }
  | { ok: false; message: string; httpStatus: number | null };

/**
 * POSTs JSON to the backend envelope API (`{ status, data | error }`).
 * Keeps the backend's error message and HTTP status instead of inventing a result.
 * Rejects only when the request was aborted, so callers can ignore stale responses.
 */
async function postEnvelope<T>(
  url: string,
  body: unknown,
  signal: AbortSignal,
  fallbackMessage: string,
): Promise<EnvelopeResult<T>> {
  let response: Response;
  try {
    response = await fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
      signal,
    });
  } catch (error) {
    if (signal.aborted) throw error;
    const reason = error instanceof Error ? error.message : 'unknown network error';
    return { ok: false, message: `Could not reach the service: ${reason}`, httpStatus: null };
  }

  const payload = (await response.json().catch(() => null)) as { status?: unknown; data?: T; error?: unknown } | null;
  if (response.ok && payload?.status === 'success' && payload.data !== undefined) {
    return { ok: true, data: payload.data };
  }
  const backendMessage = typeof payload?.error === 'string' && payload.error.trim() ? payload.error : null;
  return {
    ok: false,
    message: backendMessage ?? `${fallbackMessage} (HTTP ${response.status})`,
    httpStatus: response.status,
  };
}

function PanelError({
  testId,
  title,
  message,
  httpStatus,
  onRetry,
}: {
  testId: string;
  title: string;
  message: string;
  httpStatus: number | null;
  onRetry: () => void;
}) {
  return (
    <div className="panel-status panel-status-error" role="alert" data-testid={testId}>
      <ShieldAlert size={18} />
      <h4>{title}</h4>
      <p className="panel-status-message">{message}</p>
      {httpStatus !== null && <span className="metric-pill">HTTP {httpStatus}</span>}
      <button type="button" className="action-btn" onClick={onRetry} data-testid={`${testId}-retry`}>
        Retry
      </button>
    </div>
  );
}

function PanelLoading({ testId, label }: { testId: string; label: string }) {
  return (
    <div className="panel-status panel-status-loading" role="status" aria-live="polite" data-testid={testId}>
      <RefreshCw size={18} className="spin" />
      <p>{label}</p>
    </div>
  );
}

function App() {
  const [activeTab, setActiveTab] = useState<Tab>('tutorial');
  const [portalUser] = useState<PortalUser | null>(readPortalUser);

  // Compiler state
  const [compileProjName, setCompileProjName] = useState('my-soroban-contract');
  const [compileCode, setCompileCode] = useState(`// Paste Soroban smart contract source here\nuse soroban_sdk::{contract, contractimpl, Env};\n\n#[contract]\npub struct IncrementContract;\n\n#[contractimpl]\nimpl IncrementContract {\n    pub fn increment(env: Env) -> u32 {\n        let mut count: u32 = env.storage().instance().get(&"count").unwrap_or(0);\n        count += 1;\n        env.storage().instance().set(&"count", &count);\n        count\n    }\n}`);
  const [compiling, setCompiling] = useState(false);
  const [compileResult, setCompileResult] = useState<any>(null);
  const deploymentStatus: DeploymentStatus = compiling ? 'loading' : compileResult?.status === 'success' ? 'success' : compileResult?.status === 'failed' ? 'failure' : 'idle';
  const [compileError, setCompileError] = useState<ServiceFailure | null>(null);
  const [compileResult, setCompileResult] = useState<CompileResult | null>(null);

  // Dependency analyzer state
  const [cargoToml, setCargoToml] = useState(`[package]\nname = "my-soroban-contract"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nsoroban-sdk = "25.0.0"\nserde = { version = "1.0", features = ["derive"] }\nvulnerable-crate = "0.4.2" # triggers security warning`);
  const [analyzing, setAnalyzing] = useState(false);
  const [analyzeResult, setAnalyzeResult] = useState<any>(null);
  const [analyzeError, setAnalyzeError] = useState<ServiceFailure | null>(null);
  const [analyzeResult, setAnalyzeResult] = useState<AnalyzeResult | null>(null);
  const [compile, setCompile] = useState<PanelStatus<CompileData>>({ kind: 'idle' });
  const compileAbort = useRef<AbortController | null>(null);

  // Dependency analyzer state
  const [cargoToml, setCargoToml] = useState(`[package]\nname = "my-soroban-contract"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nsoroban-sdk = "25.0.0"\nserde = { version = "1.0", features = ["derive"] }\nvulnerable-crate = "0.4.2" # triggers security warning`);
  const [analyze, setAnalyze] = useState<PanelStatus<AnalysisData>>({ kind: 'idle' });
  const analyzeAbort = useRef<AbortController | null>(null);

  // Command palette + global shortcut state
  const [paletteOpen, setPaletteOpen] = useState(false);

  // Roving-tabindex tablist: Left/Right/Home/End move and activate a tab.
  const tabRefs = useRef<Partial<Record<Tab, HTMLButtonElement | null>>>({});
  const handleTabKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const last = TAB_ITEMS.length - 1;
    const index = TAB_ITEMS.findIndex((item) => item.id === activeTab);
    let next: number;
    switch (event.key) {
      case 'ArrowRight': next = index >= last ? 0 : index + 1; break;
      case 'ArrowLeft': next = index <= 0 ? last : index - 1; break;
      case 'Home': next = 0; break;
      case 'End': next = last; break;
      default: return;
    }
    event.preventDefault();
    const target = TAB_ITEMS[next].id;
    setActiveTab(target);
    tabRefs.current[target]?.focus();
  };
  // Cancel any in-flight panel request when the app unmounts so no state is set afterwards.
  useEffect(() => {
    return () => {
      compileAbort.current?.abort();
      analyzeAbort.current?.abort();
    };
  }, []);

  const handleCompile = async () => {
    setCompiling(true);
    setCompileResult(null);
    setCompileError(null);
    try {
      const response = await fetch('http://localhost:3000/api/v1/contracts/compile', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ projectName: compileProjName, sourceCode: compileCode })
      });
      const data = await response.json().catch(() => null);
      if (response.ok && data?.status === 'success') {
        setCompileResult(data.data);
      } else {
        setCompileError(response.ok ? { httpStatus: null, message: data?.error || 'Server compilation error' } : failureFromResponse(response.status, data));
      }
    } catch (e) {
      setCompileError(failureFromNetworkError(e));
    compileAbort.current?.abort();
    const controller = new AbortController();
    compileAbort.current = controller;
    setCompile({ kind: 'loading' });
    try {
      const data = await compileContract({ projectName: compileProjName, sourceCode: compileCode });
      if (data.status === 'success') {
        setCompileResult(data.data as CompileResult);
      } else {
        setCompileResult({ status: 'failed', logs: 'Server compilation error' });
      }
    } catch (e) {
      const msg = e instanceof ApiError ? `API error ${e.status}` : e instanceof Error ? e.message : 'Connection error';
      setCompileResult({ status: 'failed', logs: msg });
      const message = e instanceof Error ? e.message : String(e);
      setCompileResult({ status: 'failed', logs: `Connection error: ${message}` });
    } finally {
      setCompiling(false);
      const result = await postEnvelope<CompileData>(
        'http://localhost:3000/api/v1/contracts/compile',
        { projectName: compileProjName, sourceCode: compileCode },
        controller.signal,
        'Compilation request failed',
      );
      if (controller.signal.aborted) return;
      setCompile(result.ok ? { kind: 'success', data: result.data } : { kind: 'error', message: result.message, httpStatus: result.httpStatus });
    } catch {
      // Aborted by unmount or by a newer request: nothing to show.
    }
  };

  const handleAnalyze = async () => {
    setAnalyzing(true);
    setAnalyzeResult(null);
    setAnalyzeError(null);
    try {
      const response = await fetch('http://localhost:3000/api/v1/contracts/analyze-dependencies', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ cargoToml })
      });
      const data = await response.json().catch(() => null);
      if (response.ok && data?.status === 'success') {
        setAnalyzeResult(data.data);
    analyzeAbort.current?.abort();
    const controller = new AbortController();
    analyzeAbort.current = controller;
    setAnalyze({ kind: 'loading' });
    try {
      const data = await analyzeDependencies({ cargoToml });
      if (data.status === 'success') {
        setAnalyzeResult(data.data as AnalyzeResult);
      } else {
        // A failed analysis must never look like a clean scan: keep it in its own error state.
        setAnalyzeError(response.ok ? { httpStatus: null, message: data?.error || 'Dependency analysis failed' } : failureFromResponse(response.status, data));
      }
    } catch (e) {
      setAnalyzeError(failureFromNetworkError(e));
    } catch {
      setAnalyzeResult({ dependencies: [], cyclesDetected: false, vulnerabilityCount: 0 });
    } finally {
      setAnalyzing(false);
      const result = await postEnvelope<AnalysisData>(
        'http://localhost:3000/api/v1/contracts/analyze-dependencies',
        { cargoToml },
        controller.signal,
        'Dependency analysis failed',
      );
      if (controller.signal.aborted) return;
      // A failed analysis stays in its error state; it is never turned into an empty "clean" result.
      setAnalyze(result.ok ? { kind: 'success', data: result.data } : { kind: 'error', message: result.message, httpStatus: result.httpStatus });
    } catch {
      // Aborted by unmount or by a newer request: nothing to show.
    }
  };

  const handleSaveDraft = () => {
    try {
      localStorage.setItem('crucible:compile-draft', compileCode);
      localStorage.setItem('crucible:cargo-draft', cargoToml);
      localStorage.setItem('crucible:draft-saved-at', new Date().toISOString());
    } catch {
      /* storage may be unavailable; ignore */
    }
  };

  // Global keyboard shortcut manager (issue #908): Cmd/Ctrl+Enter compiles,
  // Cmd/Ctrl+S saves the current draft, Cmd/Ctrl+K toggles the command palette.
  useKeyboardShortcuts([
    { id: 'compile', combo: 'mod+enter', description: 'Compile contract source', handler: handleCompile },
    { id: 'save-draft', combo: 'mod+s', description: 'Save editor draft', handler: handleSaveDraft },
    { id: 'toggle-palette', combo: 'mod+k', description: 'Toggle command palette', handler: () => setPaletteOpen((o) => !o) },
  ]);

  const paletteCommands: PaletteCommand[] = [
    { id: 'compile', title: 'Compile Source', subtitle: 'Build WASM from editor', shortcut: '⌘↵', run: handleCompile },
    { id: 'save', title: 'Save Draft', subtitle: 'Persist editor contents', shortcut: '⌘S', run: handleSaveDraft },
    { id: 'graph', title: 'Open Dependency Graph', group: 'Navigate', run: () => setActiveTab('graph') },
    { id: 'dependencies', title: 'Open Dependency Analyzer', group: 'Navigate', run: () => setActiveTab('dependencies') },
    { id: 'compiler', title: 'Open Compiler Service', group: 'Navigate', run: () => setActiveTab('compiler') },
    { id: 'wallet', title: 'Open Wallet', group: 'Navigate', run: () => setActiveTab('wallet') },
    { id: 'palette', title: 'Toggle Command Palette', group: 'Navigate', shortcut: '⌘K', run: () => setPaletteOpen((o) => !o) },
  ];

  const { t } = useTranslation();

  return (
    <div className="app-container">
      <header className="app-header">
        <div className="header-brand">
          <h1>{t('app.title', { defaultValue: 'Crucible' })} Developer Portal</h1>
          <div className="header-badge">Soroban Toolchain</div>
          <DemoModeBanner />
          <LanguageSwitcher />
          <ThemeToggle />
        </div>
        <nav
          className="header-tabs"
          role="tablist"
          aria-label="Dashboard views"
          onKeyDown={handleTabKeyDown}
        >
          {TAB_ITEMS.map(({ id, label, Icon }) => {
            const selected = activeTab === id;
            return (
              <button
                key={id}
                type="button"
                role="tab"
                id={tabId(id)}
                aria-selected={selected}
                aria-controls={PANEL_ID}
                tabIndex={selected ? 0 : -1}
                ref={(el) => { tabRefs.current[id] = el; }}
                className={`tab-btn ${selected ? 'active' : ''}`}
                onClick={() => setActiveTab(id)}
                data-testid={`tab-${id}`}
              >
                <Icon size={15} aria-hidden="true" style={{ marginRight: '6px', verticalAlign: 'middle' }} />
                {label}
              </button>
            );
          })}
        <nav className="header-tabs" aria-label="Dashboard views">
          <button
            type="button"
            className={`tab-btn ${activeTab === 'tutorial' ? 'active' : ''}`}
            onClick={() => setActiveTab('tutorial')}
            data-testid="tab-tutorial"
          >
            <BookOpen size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Tutorial
          </button>
          <button type="button" className={`tab-btn ${activeTab === 'deployments' ? 'active' : ''}`} onClick={() => setActiveTab('deployments')} data-testid="tab-deployments">Deployments</button>
          <button
            type="button"
            className={`tab-btn ${activeTab === 'events' ? 'active' : ''}`}
            onClick={() => setActiveTab('events')}
            data-testid="tab-events"
          >
            <Activity size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Event Listener
          </button>
          <button
            type="button"
            className={`tab-btn ${activeTab === 'simulator' ? 'active' : ''}`}
            onClick={() => setActiveTab('simulator')}
            data-testid="tab-simulator"
          >
            <Layers size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Tx Simulator
          </button>
          <button 
            type="button"
            className={`tab-btn ${activeTab === 'metrics' ? 'active' : ''}`}
            onClick={() => setActiveTab('metrics')}
            data-testid="tab-metrics"
          >
            <Zap size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Gas Estimator
          </button>
          <button 
            type="button"
            className={`tab-btn ${activeTab === 'multichain' ? 'active' : ''}`}
            onClick={() => setActiveTab('multichain')}
            data-testid="tab-multichain"
          >
            <Globe size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Node Manager
          </button>
          <button 
            type="button"
            className={`tab-btn ${activeTab === 'abi' ? 'active' : ''}`}
            onClick={() => setActiveTab('abi')}
            data-testid="tab-abi"
          >
            <Cpu size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            ABI Explorer
          </button>
          <button 
            type="button"
            className={`tab-btn ${activeTab === 'compiler' ? 'active' : ''}`}
            onClick={() => setActiveTab('compiler')}
            data-testid="tab-compiler"
          >
            <Terminal size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Compiler Service
          </button>
          <button 
            type="button"
            className={`tab-btn ${activeTab === 'dependencies' ? 'active' : ''}`}
            onClick={() => setActiveTab('dependencies')}
            data-testid="tab-dependencies"
          >
            <ShieldAlert size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Dep Analyzer
          </button>
          <button
            type="button"
            className={`tab-btn ${activeTab === 'graph' ? 'active' : ''}`}
            onClick={() => setActiveTab('graph')}
            data-testid="tab-graph"
          >
            <GitBranch size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Dep Graph
          </button>
          <button
            type="button"
            className={`tab-btn ${activeTab === 'wallet' ? 'active' : ''}`}
            onClick={() => setActiveTab('wallet')}
            data-testid="tab-wallet"
          >
            <Wallet size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Wallet
          </button>
          <button
            type="button"
            className={`tab-btn ${activeTab === 'docs' ? 'active' : ''}`}
            onClick={() => setActiveTab('docs')}
            data-testid="tab-docs"
          >
            <BookOpen size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Docs
          </button>
          <button
            type="button"
            className={`tab-btn ${activeTab === 'admin' ? 'active' : ''}`}
            onClick={() => setActiveTab('admin')}
            data-testid="tab-admin"
          >
            <ShieldAlert size={15} style={{ marginRight: '6px', verticalAlign: 'middle' }} />
            Admin
          </button>
        </nav>
      </header>

      <NetworkStatusBanner />

      <main className="app-main">
        <div id={PANEL_ID} role="tabpanel" aria-labelledby={tabId(activeTab)} tabIndex={0}>
          <TabErrorBoundary key={activeTab}>
          <Suspense fallback={<div className="tab-loading" role="status">Loading…</div>}>
        {activeTab === 'tutorial' && <DeveloperOnboardingTutorial />}
        {activeTab === 'events' && <EventListenerDashboard />}
        {activeTab === 'simulator' && <TransactionSimulator />}
        {activeTab === 'metrics' && <><GasCostEstimator /><GasTrendChart /></>}
        {activeTab === 'multichain' && <MultiChainDashboard />}
        {activeTab === 'abi' && <ContractAbiExplorer />}
        {activeTab === 'wallet' && <WalletConnector />}
        {activeTab === 'abiform' && <AbiFormGenerator />}
        {activeTab === 'flowchart' && <ContractFlowchartVisualizer />}
        {activeTab === 'debugger' && <TransactionTimeTravelDebugger />}
        
        {activeTab === 'compiler' && (
          <div className="compiler-tab-panel container-panel">
            <div className="panel-info-header">
              <Terminal className="panel-info-icon" />
              <div>
                <h2>On-Demand compilation service</h2>
                <p>Compile Rust/Soroban smart contracts directly to WebAssembly format</p>
              </div>
            </div>

            <div className="compiler-content-grid">
              <div className="editor-side glass-panel">
                <div className="form-group-row">
                  <label htmlFor="compile-project-name">Project Name</label>
                  <input 
                    id="compile-project-name"
                    type="text" 
                    value={compileProjName}
                    onChange={e => setCompileProjName(e.target.value)}
                    className="project-name-input"
                  />
                </div>
                <div className="textarea-wrapper">
                  <label htmlFor="compile-source-code">Source Code</label>
                  <textarea 
                    id="compile-source-code"
                    value={compileCode}
                    onChange={e => setCompileCode(e.target.value)}
                    rows={15}
                    className="code-textarea"
                  />
                </div>
                <button 
                  className={`action-btn compile-run-btn ${compile.kind === 'loading' ? 'loading' : ''}`}
                  onClick={handleCompile}
                  disabled={compile.kind === 'loading'}
                  data-testid="compile-button"
                >
                  {compile.kind === 'loading' ? <RefreshCw size={15} className="spin" /> : <Terminal size={15} />}
                  {compile.kind === 'loading' ? 'Compiling contract...' : 'Compile Source'}
                </button>
                <AsyncStatus loading={compiling} label="Compiling contract…" />
              </div>

              <div className="terminal-side glass-panel" data-testid="compiler-result">
                <DeploymentStatusWidget status={deploymentStatus} message={compileResult?.logs} />
                <h3>Build Output Logs</h3>
                {compileError && (
                  <ServiceErrorNotice title="Compilation request failed" failure={compileError} testId="compiler-error" />
                )}
                {!compileError && compileResult ? (
                {compile.kind === 'loading' && (
                  <PanelLoading testId="compiler-loading" label="Compiling contract. Results appear here when the service responds." />
                )}
                {compile.kind === 'error' && (
                  <PanelError
                    testId="compiler-error"
                    title="Compilation request failed"
                    message={compile.message}
                    httpStatus={compile.httpStatus}
                    onRetry={handleCompile}
                  />
                )}
                {compile.kind === 'success' && (
                {compiling ? <AsyncLoadingState label="Compiling contract…" /> : compileResult ? (
                  <div className="build-output-wrapper">
                    <div className="build-metrics-row">
                      <div className="metric-pill">
                        Status: <span className={`status-text ${compile.data.status}`}>{compile.data.status}</span>
                      </div>
                      {compile.data.status === 'success' && (
                        <>
                          <div className="metric-pill">Size: {compile.data.wasmSizeBytes} B</div>
                          <div className="metric-pill">Time: {compile.data.compileTimeMs} ms</div>
                        </>
                      )}
                    </div>
                    {compile.data.status === 'success' && (
                      <div className="hash-row">
                        <span className="hash-lbl">WASM SHA256:</span>
                        <code className="hash-val">{compile.data.wasmHash}</code>
                      </div>
                    )}
                    <pre className="terminal-log-output">{compile.data.logs}</pre>
                  </div>
                ) : !compileError && (
                  <div className="terminal-empty-state">
                )}
                {compile.kind === 'idle' && (
                  <div className="terminal-empty-state" data-testid="compiler-empty">
                    <Settings size={32} />
                    <p>Trigger contract compilation to inspect console logs and compilation results.</p>
                  </div>
                )}
              </div>
            </div>
          </div>
        )}

        {activeTab === 'dependencies' && (
          <div className="dependencies-tab-panel container-panel">
            <div className="panel-info-header">
              <ShieldAlert className="panel-info-icon" />
              <div>
                <h2>Cargo Dependency Analyzer</h2>
                <p>Audit project configuration files for cycles, deprecated components, and vulnerability alerts</p>
              </div>
            </div>

            <div className="analyzer-content-grid">
              <div className="cargo-editor glass-panel">
                <div className="textarea-wrapper">
                  <label htmlFor="cargo-toml-content">Cargo.toml Manifest</label>
                  <textarea 
                    id="cargo-toml-content"
                    value={cargoToml}
                    onChange={e => setCargoToml(e.target.value)}
                    rows={15}
                    className="code-textarea"
                  />
                </div>
                <button 
                  className={`action-btn analyze-run-btn ${analyze.kind === 'loading' ? 'loading' : ''}`}
                  onClick={handleAnalyze}
                  disabled={analyze.kind === 'loading'}
                  data-testid="analyze-button"
                >
                  {analyze.kind === 'loading' ? <RefreshCw size={15} className="spin" /> : <ShieldAlert size={15} />}
                  {analyze.kind === 'loading' ? 'Analyzing package manifest...' : 'Audit Manifest'}
                </button>
                <AsyncStatus loading={analyzing} label="Analyzing manifest…" />
              </div>

              <div className="analysis-results-side glass-panel" data-testid="analyzer-result">
                <h3>Vulnerability & Audit Report</h3>
                {analyzeError && (
                  <ServiceErrorNotice title="Dependency analysis failed. No audit result is available." failure={analyzeError} testId="analyzer-error" />
                )}
                {!analyzeError && analyzeResult ? (
                {analyze.kind === 'loading' && (
                  <PanelLoading testId="analyzer-loading" label="Analyzing the manifest. Results appear here when the service responds." />
                )}
                {analyze.kind === 'error' && (
                  <PanelError
                    testId="analyzer-error"
                    title="Dependency analysis failed. No audit result is available."
                    message={analyze.message}
                    httpStatus={analyze.httpStatus}
                    onRetry={handleAnalyze}
                  />
                )}
                {analyze.kind === 'success' && (
                {analyzing ? <AsyncLoadingState label="Analyzing dependencies…" /> : analyzeResult ? (
                  <div className="audit-output-wrapper">
                    <div className="audit-metrics-row">
                      <div className="metric-pill">
                        Cycles: <span className={`status-text ${analyze.data.cyclesDetected ? 'failed' : 'success'}`}>{analyze.data.cyclesDetected ? 'Detected' : 'None'}</span>
                      </div>
                      <div className="metric-pill">
                        Vulnerabilities: <span className={`status-text ${analyze.data.vulnerabilityCount > 0 ? 'failed' : 'success'}`}>{analyze.data.vulnerabilityCount}</span>
                      </div>
                    </div>

                    {analyze.data.dependencies.length === 0 ? (
                      <div className="terminal-empty-state" data-testid="analyzer-empty">
                        <Settings size={32} />
                        <p>No dependencies were found in this manifest.</p>
                      </div>
                      {analyzeResult.dependencies.map((dep, idx) => (
                        <div key={idx} className="table-row">
                          <span className="dep-name">{dep.name}</span>
                          <span className="dep-version">{dep.version}</span>
                          <span className={`dep-status status-${dep.status}`}>{dep.status}</span>
                    ) : (
                      <div className="dependency-list-table">
                        <div className="table-header">
                          <span>Dependency</span>
                          <span>Version</span>
                          <span>Status</span>
                        </div>
                        {analyze.data.dependencies.map((dep, idx) => (
                          <div key={idx} className="table-row">
                            <span className="dep-name">{dep.name}</span>
                            <span className="dep-version">{dep.version}</span>
                            <span className={`dep-status status-${dep.status}`}>{dep.status}</span>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>
                ) : !analyzeError && (
                  <div className="terminal-empty-state">
                )}
                {analyze.kind === 'idle' && (
                  <div className="terminal-empty-state" data-testid="analyzer-empty-prompt">
                    <Settings size={32} />
                    <p>Load cargo descriptor file above and run analysis audit.</p>
                  </div>
                )}
              </div>
            </div>
          </div>
        )}

        {activeTab === 'graph' && <DependencyGraphVisualizer />}
        {activeTab === 'docs' && <ContractDocumentationViewer />}
        {activeTab === 'deployments' && <DeploymentStatusWidget />}
        {activeTab === 'admin' && (
          <AdminRouteGuard user={portalUser}>
            <section className="container-panel" data-testid="admin-dashboard">
              <h2>Admin dashboard</h2>
              <p>Manage privileged Crucible portal settings.</p>
            </section>
          </AdminRouteGuard>
        )}
          </Suspense>
          </TabErrorBoundary>
        </div>
      </main>

      <CommandPalette open={paletteOpen} onOpenChange={setPaletteOpen} commands={paletteCommands} />
    </div>
  );
}

export default App;
