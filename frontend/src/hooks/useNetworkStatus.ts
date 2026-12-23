import { useCallback, useEffect, useRef, useState } from 'react';
import { reconnectDelay } from './reconnectBackoff';

export type NetworkStatus = 'online' | 'unreachable' | 'checking';

const HEALTH_ENDPOINT = 'http://localhost:3000/api/v1/health';
const HEALTHY_POLL_MS = 30_000;
const BASE_RETRY_DELAY_MS = 2_000;
const MAX_RETRY_DELAY_MS = 60_000;

/**
 * App-wide backend/RPC reachability. A single poller backs every consumer so
 * a down backend produces one shared banner instead of each feature failing
 * (or hanging) independently and silently, per issue #1431.
 */
export function useNetworkStatus() {
  const [status, setStatus] = useState<NetworkStatus>('checking');
  const attemptRef = useRef(0);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const check = useCallback(async () => {
    try {
      const response = await fetch(HEALTH_ENDPOINT, { method: 'GET' });
      if (!response.ok) throw new Error(`Health check failed: ${response.status}`);
      attemptRef.current = 0;
      setStatus('online');
      return true;
    } catch {
      attemptRef.current += 1;
      setStatus('unreachable');
      return false;
    }
  }, []);

  useEffect(() => {
    let cancelled = false;

    const scheduleNext = (healthy: boolean) => {
      if (cancelled) return;
      const delay = healthy
        ? HEALTHY_POLL_MS
        : Math.min(reconnectDelay(attemptRef.current, BASE_RETRY_DELAY_MS), MAX_RETRY_DELAY_MS);
      timerRef.current = setTimeout(run, delay);
    };

    const run = async () => {
      const healthy = await check();
      scheduleNext(healthy);
    };

    void run();

    return () => {
      cancelled = true;
      if (timerRef.current) clearTimeout(timerRef.current);
    };
  }, [check]);

  const retryNow = useCallback(() => {
    if (timerRef.current) clearTimeout(timerRef.current);
    setStatus('checking');
    void check();
  }, [check]);

  return { status, retryNow };
}
