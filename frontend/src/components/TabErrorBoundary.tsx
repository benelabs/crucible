import { Component, type ErrorInfo, type ReactNode } from 'react';
import { isChunkLoadError } from './lazyTab';

type Props = { children: ReactNode };
type State = { error: Error | null };

/**
 * Catches errors thrown while a lazily loaded dashboard tab renders or loads.
 * Chunk-load failures get a retry action. Lazy imports are retried inside the
 * loader itself, so a reload is only needed when the retries are exhausted.
 */
export class TabErrorBoundary extends Component<Props, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error('Tab failed to load', error, info.componentStack);
  }

  private handleRetry = (): void => {
    window.location.reload();
  };

  render(): ReactNode {
    const { error } = this.state;
    if (!error) return this.props.children;

    const chunkFailed = isChunkLoadError(error);
    return (
      <div className="tab-error" role="alert">
        <h3>{chunkFailed ? 'This section could not be downloaded' : 'This section failed to load'}</h3>
        <p>{chunkFailed ? 'Check your connection, then try again.' : error.message}</p>
        {chunkFailed && (
          <button type="button" className="action-btn" onClick={this.handleRetry}>
            Retry
          </button>
        )}
      </div>
    );
  }
}
