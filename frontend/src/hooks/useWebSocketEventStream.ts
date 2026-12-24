import { useCallback, useEffect, useRef, useState } from 'react';
import type { ContractEvent } from '../components/eventFeed';
import { reconnectDelay } from './reconnectBackoff';

export type ConnectionStatus = 'disconnected' | 'connecting' | 'connected' | 'reconnecting' | 'paused';

export interface SubscriptionConfig {
  contractId?: string;
  topics?: string[];
  autoReconnect?: boolean;
  reconnectIntervalMs?: number;
  maxReconnectAttempts?: number;
  webSocketUrl?: string;
}

export interface UseWebSocketEventStreamReturn {
  events: ContractEvent[];
  connectionStatus: ConnectionStatus;
  subscribedContracts: string[];
  error: string | null;
  subscribe: (contractId: string, topics?: string[]) => void;
  unsubscribe: (contractId: string) => void;
  connect: () => void;
  disconnect: () => void;
  pause: () => void;
  resume: () => void;
  clearEvents: () => void;
}

// Configurable per environment. Set VITE_WS_URL in .env to override.
const DEFAULT_WS_URL =
  (typeof import.meta !== 'undefined' && (import.meta as any).env?.VITE_WS_URL) ||
  'wss://soroban-rpc.mainnet.stellar.org/ws/events';

export const useWebSocketEventStream = (
  config: SubscriptionConfig = {}
): UseWebSocketEventStreamReturn => {
  const {
    autoReconnect = true,
    reconnectIntervalMs = 3000,
    maxReconnectAttempts = 5,
    webSocketUrl = DEFAULT_WS_URL,
  } = config;

  const [events, setEvents] = useState<ContractEvent[]>([]);
  const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>('disconnected');
  const [subscribedContracts, setSubscribedContracts] = useState<string[]>(
    config.contractId ? [config.contractId] : []
  );
  const [error, setError] = useState<string | null>(null);

  const wsRef = useRef<WebSocket | null>(null);
  const reconnectAttemptsRef = useRef(0);
  const reconnectTimerRef = useRef<number | null>(null);
  const isPausedRef = useRef(false);
  const subscribedContractsRef = useRef<string[]>(subscribedContracts);

  useEffect(() => {
    subscribedContractsRef.current = subscribedContracts;
  }, [subscribedContracts]);

  const clearEvents = useCallback(() => {
    setEvents([]);
  }, []);

  const subscribe = useCallback((contractId: string) => {
    setSubscribedContracts((prev) =>
      prev.includes(contractId) ? prev : [...prev, contractId]
    );

    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(
        JSON.stringify({
          action: 'subscribe',
          contractId,
        })
      );
    }
  }, []);

  const unsubscribe = useCallback((contractId: string) => {
    setSubscribedContracts((prev) => prev.filter((id) => id !== contractId));

    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(
        JSON.stringify({
          action: 'unsubscribe',
          contractId,
        })
      );
    }
  }, []);

  const disconnect = useCallback(() => {
    if (reconnectTimerRef.current) {
      window.clearTimeout(reconnectTimerRef.current);
      reconnectTimerRef.current = null;
    }
    if (wsRef.current) {
      wsRef.current.close();
      wsRef.current = null;
    }
    setConnectionStatus('disconnected');
  }, []);

  const connect = useCallback(() => {
    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      return;
    }

    setConnectionStatus(reconnectAttemptsRef.current > 0 ? 'reconnecting' : 'connecting');
    setError(null);

    try {
      const ws = new WebSocket(webSocketUrl);
      wsRef.current = ws;

      ws.onopen = () => {
        setConnectionStatus('connected');
        reconnectAttemptsRef.current = 0;
        setError(null);

        // Send pending subscriptions (read from a ref so this callback never
        // changes identity when the subscription list changes)
        subscribedContractsRef.current.forEach((contractId) => {
          ws.send(JSON.stringify({ action: 'subscribe', contractId }));
        });
      };

      ws.onmessage = (event) => {
        if (isPausedRef.current) return;

        let parsed: unknown;
        try {
          parsed = JSON.parse(event.data as string);
        } catch {
          console.warn('[WS] Received non-JSON message; dropping.');
          return;
        }

        if (
          parsed !== null &&
          typeof parsed === 'object' &&
          !Array.isArray(parsed) &&
          (parsed as Record<string, unknown>).type === 'event' &&
          (parsed as Record<string, unknown>).data !== undefined
        ) {
          const newEvent = (parsed as Record<string, unknown>).data as ContractEvent;
          setEvents((prev) => [newEvent, ...prev].slice(0, 100));
        } else if (Array.isArray(parsed)) {
          setEvents((prev) => [...(parsed as ContractEvent[]), ...prev].slice(0, 100));
        } else {
          console.warn('[WS] Unexpected message shape; dropping.', parsed);
        }
      };

      ws.onerror = () => {
        setError('WebSocket streaming error encountered');
      };

      ws.onclose = () => {
        wsRef.current = null;
        if (!isPausedRef.current && autoReconnect && reconnectAttemptsRef.current < maxReconnectAttempts) {
          setConnectionStatus('reconnecting');
          reconnectAttemptsRef.current += 1;
          const delay = reconnectDelay(reconnectAttemptsRef.current, reconnectIntervalMs);
          reconnectTimerRef.current = window.setTimeout(() => {
            connect();
          }, delay);
        } else {
          setConnectionStatus('disconnected');
        }
      };
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to establish WebSocket connection');
      setConnectionStatus('disconnected');
    }
  }, [webSocketUrl, autoReconnect, reconnectIntervalMs, maxReconnectAttempts]);

  const pause = useCallback(() => {
    isPausedRef.current = true;
    setConnectionStatus('paused');
  }, []);

  const resume = useCallback(() => {
    isPausedRef.current = false;
    if (!wsRef.current || wsRef.current.readyState !== WebSocket.OPEN) {
      connect();
    } else {
      setConnectionStatus('connected');
    }
  }, [connect]);

  useEffect(() => {
    connect();
    return () => {
      disconnect();
    };
  }, [connect, disconnect]);

  return {
    events,
    connectionStatus,
    subscribedContracts,
    error,
    subscribe,
    unsubscribe,
    connect,
    disconnect,
    pause,
    resume,
    clearEvents,
  };
};
