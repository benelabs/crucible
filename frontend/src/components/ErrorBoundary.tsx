import React from 'react';

interface ErrorBoundaryProps {
  children: React.ReactNode;
  name?: string;
}

interface ErrorBoundaryState {
  error: Error | null;
}

/** Keeps one contract-invocation panel failure from taking down the dashboard. */
export default class ErrorBoundary extends React.Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    console.error('Contract invocation panel failed', error, info.componentStack);
  }

  retry = () => this.setState({ error: null });

  render() {
    if (!this.state.error) return this.props.children;
    const name = this.props.name ?? 'Contract invocation';
    return (
      <section role="alert" className="panel-status panel-status-error" data-testid="contract-invocation-error">
        <h3>{name} unavailable</h3>
        <p className="panel-status-message">
          This panel failed without affecting the rest of the dashboard. Try loading it again.
        </p>
        <button type="button" className="action-btn" onClick={this.retry}>
          Retry panel
        </button>
      </section>
    );
  }
}
