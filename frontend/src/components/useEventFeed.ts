import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  type ContractEvent,
  type EventFilter,
  type EventStream,
  type ListenerStatus,
  appendBoundedEvents,
  createInitialEvents,
  createSimulatedStream,
  DEFAULT_MAX_BUFFER,
  filterEvents,
} from './eventFeed';

const LIVE_INTERVAL_MS = 1800;

const defaultStream = createSimulatedStream({ intervalMs: LIVE_INTERVAL_MS });

type FeedState = {
  /** Newest first, never longer than the configured buffer. */
  events: ContractEvent[];
  /** Events discarded because the buffer was full (or a burst overflowed the pending queue). */
  dropped: number;
};

export type UseEventFeedOptions = {
  stream?: EventStream;
  maxBuffer?: number;
};

export const useEventFeed = ({ stream = defaultStream, maxBuffer: initialMaxBuffer = DEFAULT_MAX_BUFFER }: UseEventFeedOptions = {}) => {
  const [feed, setFeed] = useState<FeedState>(() => ({
    events: createInitialEvents().slice(0, initialMaxBuffer),
    dropped: 0,
  }));
  const [filter, setFilter] = useState<EventFilter>({ severity: 'all', query: '', contractId: 'all', topicLabel: 'all' });
  const [status, setStatus] = useState<ListenerStatus>('connected');
  const [maxBuffer, setMaxBufferState] = useState(initialMaxBuffer);

  // Incoming events are queued here and committed in one state update per flush,
  // so a burst of N events causes one render rather than N.
  const pendingRef = useRef<ContractEvent[]>([]);
  const pendingDroppedRef = useRef(0);
  const flushScheduledRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const maxBufferRef = useRef(initialMaxBuffer);

  const flush = useCallback(() => {
    flushScheduledRef.current = null;
    const incoming = pendingRef.current;
    const droppedBeforeFlush = pendingDroppedRef.current;
    pendingRef.current = [];
    pendingDroppedRef.current = 0;
    if (incoming.length === 0 && droppedBeforeFlush === 0) {
      return;
    }
    setFeed((current) => {
      const { events, evicted } = appendBoundedEvents(current.events, incoming, maxBufferRef.current);
      return { events, dropped: current.dropped + evicted + droppedBeforeFlush };
    });
  }, []);

  const enqueue = useCallback((event: ContractEvent) => {
    const pending = pendingRef.current;
    pending.push(event);
    // Never hold more than one buffer's worth of pending events in memory.
    if (pending.length > maxBufferRef.current) {
      const overflow = pending.length - maxBufferRef.current;
      pendingRef.current = pending.slice(overflow);
      pendingDroppedRef.current += overflow;
    }
    if (flushScheduledRef.current === null) {
      flushScheduledRef.current = setTimeout(flush, 0);
    }
  }, [flush]);

  useEffect(() => () => {
    if (flushScheduledRef.current !== null) {
      clearTimeout(flushScheduledRef.current);
    }
  }, []);

  const contractId = filter.contractId && filter.contractId !== 'all' ? filter.contractId : null;

  // Pause, disconnect and contract changes all go through the stream's subscribe/unsubscribe.
  useEffect(() => {
    if (status !== 'connected') {
      return;
    }
    return stream.subscribe({ contractId }, enqueue);
  }, [contractId, enqueue, status, stream]);

  const visibleEvents = useMemo(() => filterEvents(feed.events, filter), [feed.events, filter]);

  const metrics = useMemo(() => {
    const events = feed.events;
    const criticalCount = events.filter((event) => event.severity === 'critical').length;
    const warningCount = events.filter((event) => event.severity === 'warning').length;
    const uniqueContracts = new Set(events.map((event) => event.contractId)).size;
    const latestLedger = events[0]?.ledger ?? 0;

    return {
      totalEvents: events.length,
      criticalCount,
      warningCount,
      uniqueContracts,
      latestLedger,
    };
  }, [feed.events]);

  const setMaxBuffer = useCallback((next: number) => {
    maxBufferRef.current = next;
    setMaxBufferState(next);
    setFeed((current) => {
      if (current.events.length <= next) {
        return current;
      }
      return { events: current.events.slice(0, next), dropped: current.dropped + current.events.length - next };
    });
  }, []);

  const pause = () => setStatus('paused');
  const resume = () => setStatus('connected');
  const disconnect = () => setStatus('disconnected');

  return {
    events: feed.events,
    dropped: feed.dropped,
    maxBuffer,
    setMaxBuffer,
    visibleEvents,
    filter,
    setFilter,
    status,
    metrics,
    pause,
    resume,
    disconnect,
  };
};
