import { renderHook, act } from '@testing-library/react';
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { useWebSocketEventStream } from './useWebSocketEventStream';

class MockWebSocket {
  static instances: MockWebSocket[] = [];

  url: string;
  readyState = WebSocket.CONNECTING;
  onopen: (() => void) | null = null;
  onmessage: ((event: { data: string }) => void) | null = null;
  onerror: (() => void) | null = null;
  onclose: (() => void) | null = null;
  sentMessages: string[] = [];
  closed = false;

  constructor(url: string) {
    this.url = url;
    MockWebSocket.instances.push(this);
    setTimeout(() => {
      this.readyState = WebSocket.OPEN;
      if (this.onopen) this.onopen();
    }, 10);
  }

  send(data: string) {
    this.sentMessages.push(data);
  }

  close() {
    this.closed = true;
    this.readyState = WebSocket.CLOSED;
    if (this.onclose) this.onclose();
  }
}

describe('useWebSocketEventStream', () => {
  const originalWebSocket = global.WebSocket;

  beforeEach(() => {
    MockWebSocket.instances = [];
    vi.stubGlobal('WebSocket', MockWebSocket);
  });

  afterEach(() => {
    vi.stubGlobal('WebSocket', originalWebSocket);
    vi.restoreAllMocks();
  });

  it('initializes with default state and connects', async () => {
    const { result } = renderHook(() =>
      useWebSocketEventStream({ autoReconnect: false })
    );

    expect(result.current.events).toEqual([]);
    expect(result.current.connectionStatus).toBe('connecting');

    // Wait for mock WebSocket open
    await vi.waitFor(() => {
      expect(result.current.connectionStatus).toBe('connected');
    });
  });

  it('allows subscribing and unsubscribing from contract IDs', () => {
    const { result } = renderHook(() =>
      useWebSocketEventStream({ autoReconnect: false })
    );

    act(() => {
      result.current.subscribe('CONTRACT_ABC');
    });

    expect(result.current.subscribedContracts).toContain('CONTRACT_ABC');

    act(() => {
      result.current.unsubscribe('CONTRACT_ABC');
    });

    expect(result.current.subscribedContracts).not.toContain('CONTRACT_ABC');
  });

  it('handles pause, resume, and clearEvents', () => {
    const { result } = renderHook(() =>
      useWebSocketEventStream({ autoReconnect: false })
    );

    act(() => {
      result.current.pause();
    });
    expect(result.current.connectionStatus).toBe('paused');

    act(() => {
      result.current.clearEvents();
    });
    expect(result.current.events).toEqual([]);
  });

  it('does not tear down and reopen the socket when subscriptions change', async () => {
    const { result } = renderHook(() =>
      useWebSocketEventStream({ autoReconnect: false })
    );

    await vi.waitFor(() => {
      expect(result.current.connectionStatus).toBe('connected');
    });

    expect(MockWebSocket.instances).toHaveLength(1);
    const liveSocket = MockWebSocket.instances[0];

    act(() => {
      result.current.subscribe('CONTRACT_ABC');
    });
    act(() => {
      result.current.subscribe('CONTRACT_DEF');
    });
    act(() => {
      result.current.unsubscribe('CONTRACT_ABC');
    });

    // The same underlying WebSocket must stay open across subscription
    // changes instead of the connect/mount-effect cycle closing and
    // reopening it on every subscribe/unsubscribe call.
    expect(MockWebSocket.instances).toHaveLength(1);
    expect(liveSocket.closed).toBe(false);
    expect(liveSocket.sentMessages).toContain(
      JSON.stringify({ action: 'subscribe', contractId: 'CONTRACT_ABC' })
    );
    expect(liveSocket.sentMessages).toContain(
      JSON.stringify({ action: 'unsubscribe', contractId: 'CONTRACT_ABC' })
    );
  });
});
