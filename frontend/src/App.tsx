import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { LanguageSwitcher } from './components/LanguageSwitcher';
import { EventListenerDashboard } from './components/EventListenerDashboard';
import { TransactionSimulator } from './components/TransactionSimulator';
import { GasCostEstimator } from './components/GasCostEstimator';
import { MultiChainDashboard } from './components/MultiChainDashboard';
import { ContractAbiExplorer } from './components/ContractAbiExplorer';
import { DeveloperOnboardingTutorial } from './components/DeveloperOnboardingTutorial';
import { WalletConnector } from './components/WalletConnector';
import { DependencyGraphVisualizer } from './components/DependencyGraphVisualizer';
import { AbiFormGenerator } from './components/AbiFormGenerator';
import { ContractFlowchartVisualizer } from './components/ContractFlowchartVisualizer';
import { TransactionTimeTravelDebugger } from './components/TransactionTimeTravelDebugger';
import { ContractDocumentationViewer } from './components/ContractDocumentationViewer';
import { AdminRouteGuard, type PortalUser } from './components/AdminRouteGuard';
import { ThemeToggle } from './components/ThemeToggle';
import { ServiceErrorNotice } from './components/ServiceErrorNotice';
import { failureFromNetworkError, failureFromResponse, type ServiceFailure } from './serviceFailure';
import { CommandPalette, type PaletteCommand } from './components/CommandPalette';
import { useKeyboardShortcuts } from './hooks/useKeyboardShortcuts';
import { Terminal, ShieldAlert, Cpu, Globe, Zap, Settings, RefreshCw, BookOpen, Wallet, Activity, Layers, GitBranch } from 'lucide-react';
import './App.css';

type Tab = 'tutorial' | 'events' | 'simulator' | 'metrics' | 'multichain' | 'abi' | 'compiler' | 'dependencies' | 'graph' | 'wallet' | 'abiform' | 'flowchart' | 'debugger' | 'docs' | 'admin';

function readPortalUser(): PortalUser | null {
  try {
    const stored = localStorage.getItem('crucible.user');
    return stored ? JSON.parse(stored) as PortalUser : null;
  } catch {
    return null;
  }
}

function App() {
  const [activeTab, setActiveTab] = useState<Tab>('tutorial');
  const [portalUser] = useState<PortalUser | null>(readPortalUser);

  // Compiler state
  const [compileProjName, setCompileProjName] = useState('my-soroban-contract');
  const [compileCode, setCompileCode] = useState(`// Paste Soroban smart contract source here\nuse soroban_sdk::{contract, contractimpl, Env};\n\n#[contract]\npub struct IncrementContract;\n\n#[contractimpl]\nimpl IncrementContract {\n    pub fn increment(env: Env) -> u32 {\n        let mut count: u32 = env.storage().instance().get(&"count").unwrap_or(0);\n        count += 1;\n        env.storage().instance().set(&"count", &count);\n        count\n    }\n}`);
  const [compiling, setCompiling] = useState(false);
  const [compileResult, setCompileResult] = useState<any>(null);
  const [compileError, setCompileError] = useState<ServiceFailure | null>(null);

  // Dependency analyzer state
  const [cargoToml, setCargoToml] = useState(`[package]\nname = "my-soroban-contract"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nsoroban-sdk = "25.0.0"\nserde = { version = "1.0", features = ["derive"] }\nvulnerable-crate = "0.4.2" # triggers security warning`);
  const [analyzing, setAnalyzing] = useState(false);
  const [analyzeResult, setAnalyzeResult] = useState<any>(null);
  const [analyzeError, setAnalyzeError] = useState<ServiceFailure | null>(null);

  // Command palette + global shortcut state
  const [paletteOpen, setPaletteOpen] = useState(false);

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
    } finally {
      setCompiling(false);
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
      } else {
        // A failed analysis must never look like a clean scan: keep it in its own error state.
        setAnalyzeError(response.ok ? { httpStatus: null, message: data?.error || 'Dependency analysis failed' } : failureFromResponse(response.status, data));
      }
    } catch (e) {
      setAnalyzeError(failureFromNetworkError(e));
    } finally {
      setAnalyzing(false);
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
          <h1>{t('app.title', 'Crucible')} Developer Portal</h1>
          <div className="header-badge">Soroban Toolchain</div>
          <LanguageSwitcher />
          <ThemeToggle />
        </div>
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
      
      <main className="app-main">
        {activeTab === 'tutorial' && <DeveloperOnboardingTutorial />}
        {activeTab === 'events' && <EventListenerDashboard />}
        {activeTab === 'simulator' && <TransactionSimulator />}
        {activeTab === 'metrics' && <GasCostEstimator />}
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
                  className={`action-btn compile-run-btn ${compiling ? 'loading' : ''}`}
                  onClick={handleCompile}
                  disabled={compiling}
                  data-testid="compile-button"
                >
                  {compiling ? <RefreshCw size={15} className="spin" /> : <Terminal size={15} />}
                  {compiling ? 'Compiling contract...' : 'Compile Source'}
                </button>
              </div>

              <div className="terminal-side glass-panel" data-testid="compiler-result">
                <h3>Build Output Logs</h3>
                {compileError && (
                  <ServiceErrorNotice title="Compilation request failed" failure={compileError} testId="compiler-error" />
                )}
                {!compileError && compileResult ? (
                  <div className="build-output-wrapper">
                    <div className="build-metrics-row">
                      <div className="metric-pill">
                        Status: <span className={`status-text ${compileResult.status}`}>{compileResult.status}</span>
                      </div>
                      {compileResult.status === 'success' && (
                        <>
                          <div className="metric-pill">Size: {compileResult.wasmSizeBytes} B</div>
                          <div className="metric-pill">Time: {compileResult.compileTimeMs} ms</div>
                        </>
                      )}
                    </div>
                    {compileResult.status === 'success' && (
                      <div className="hash-row">
                        <span className="hash-lbl">WASM SHA256:</span>
                        <code className="hash-val">{compileResult.wasmHash}</code>
                      </div>
                    )}
                    <pre className="terminal-log-output">{compileResult.logs}</pre>
                  </div>
                ) : !compileError && (
                  <div className="terminal-empty-state">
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
                  className={`action-btn analyze-run-btn ${analyzing ? 'loading' : ''}`}
                  onClick={handleAnalyze}
                  disabled={analyzing}
                  data-testid="analyze-button"
                >
                  {analyzing ? <RefreshCw size={15} className="spin" /> : <ShieldAlert size={15} />}
                  {analyzing ? 'Analyzing package manifest...' : 'Audit Manifest'}
                </button>
              </div>

              <div className="analysis-results-side glass-panel" data-testid="analyzer-result">
                <h3>Vulnerability & Audit Report</h3>
                {analyzeError && (
                  <ServiceErrorNotice title="Dependency analysis failed. No audit result is available." failure={analyzeError} testId="analyzer-error" />
                )}
                {!analyzeError && analyzeResult ? (
                  <div className="audit-output-wrapper">
                    <div className="audit-metrics-row">
                      <div className="metric-pill">
                        Cycles: <span className={`status-text ${analyzeResult.cyclesDetected ? 'failed' : 'success'}`}>{analyzeResult.cyclesDetected ? 'Detected' : 'None'}</span>
                      </div>
                      <div className="metric-pill">
                        Vulnerabilities: <span className={`status-text ${analyzeResult.vulnerabilityCount > 0 ? 'failed' : 'success'}`}>{analyzeResult.vulnerabilityCount}</span>
                      </div>
                    </div>

                    <div className="dependency-list-table">
                      <div className="table-header">
                        <span>Dependency</span>
                        <span>Version</span>
                        <span>Status</span>
                      </div>
                      {analyzeResult.dependencies.map((dep: any, idx: number) => (
                        <div key={idx} className="table-row">
                          <span className="dep-name">{dep.name}</span>
                          <span className="dep-version">{dep.version}</span>
                          <span className={`dep-status status-${dep.status}`}>{dep.status}</span>
                        </div>
                      ))}
                    </div>
                  </div>
                ) : !analyzeError && (
                  <div className="terminal-empty-state">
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
        {activeTab === 'admin' && (
          <AdminRouteGuard user={portalUser}>
            <section className="container-panel" data-testid="admin-dashboard">
              <h2>Admin dashboard</h2>
              <p>Manage privileged Crucible portal settings.</p>
            </section>
          </AdminRouteGuard>
        )}
      </main>

      <CommandPalette open={paletteOpen} onOpenChange={setPaletteOpen} commands={paletteCommands} />
    </div>
  );
}

export default App;
