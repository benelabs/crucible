import { describe, expect, it, vi } from 'vitest';
import {
  appendBoundedEvents,
  createInitialEvents,
  createNextEvent,
  createSimulatedStream,
  filterEvents,
  formatEventTime,
} from './eventFeed';

describe('eventFeed', () => {
  it('creates deterministic initial events', () => {
    const events = createInitialEvents();

    expect(events).toHaveLength(5);
    expect(events[0]).toMatchObject({
      type: 'contract',
      displayName: 'transfer',
      ledgerClosedAt: '2026-05-31T13:40:24.000Z',
    });
    expect(events[0].topic).toEqual(['AAAADwAAAAh0cmFuc2Zlcg==', '*', '*', '**']);
  });

  it('creates the next live event from a sequence', () => {
    vi.setSystemTime(new Date('2026-05-31T14:00:00.000Z'));

    const event = createNextEvent(2, 12940250);

    expect(event.id).toBe('0000859036408882002-0000000001');
    expect(event.ledger).toBe(12940252);
    expect(event.ledgerClosedAt).toBe('2026-05-31T14:00:00.000Z');

    vi.useRealTimers();
  });

  it('filters by severity and query', () => {
    const events = createInitialEvents();

    const filtered = filterEvents(events, {
      severity: 'critical',
      query: 'admin',
    });

    expect(filtered).toHaveLength(1);
    expect(filtered[0].displayName).toBe('admin_call');
  });

  it('formats event timestamps as compact time', () => {
    const formatted = formatEventTime('2026-05-31T13:40:24.000Z');

    expect(formatted).toMatch(/\d{2}:\d{2}:\d{2}/);
  });

  it('filters by topic and by contract', () => {
    const events = createInitialEvents();

    expect(filterEvents(events, { severity: 'all', query: '', topicLabel: 'escrow.release' })).toHaveLength(1);
    expect(filterEvents(events, { severity: 'all', query: '', topicLabel: 'all' })).toHaveLength(events.length);

    const byContract = filterEvents(events, {
      severity: 'all',
      query: '',
      contractId: events[0].contractId,
    });
    expect(byContract.every((event) => event.contractId === events[0].contractId)).toBe(true);
  });

  it('appends a batch newest-first and keeps only the configured buffer', () => {
    const current = createInitialEvents();
    const incoming = [1, 2, 3].map((sequence) => createNextEvent(sequence, 12_940_000)!);

    const { events, evicted } = appendBoundedEvents(current, incoming, 6);

    expect(events).toHaveLength(6);
    expect(events[0].id).toBe(incoming[2].id);
    expect(events[2].id).toBe(incoming[0].id);
    expect(evicted).toBe(2);
  });

  it('reports no evictions while under the limit', () => {
    const { events, evicted } = appendBoundedEvents([], [createNextEvent(1, 1)!], 10);
    expect(events).toHaveLength(1);
    expect(evicted).toBe(0);
  });

  it('simulated stream only emits for the subscribed contract and stops on unsubscribe', () => {
    vi.useFakeTimers();
    const stream = createSimulatedStream({ intervalMs: 100 });
    const received: string[] = [];
    const unsubscribe = stream.subscribe({ contractId: 'CC4RQ3KX37R4XTQGDN3Q6O5IPTVRUKZSDHFDMB4JYCNKUEK9JH6B20KV' }, (event) => {
      received.push(event.displayName);
    });

    vi.advanceTimersByTime(500);
    unsubscribe();
    vi.advanceTimersByTime(500);

    expect(received.length).toBeGreaterThan(0);
    expect(new Set(received)).toEqual(new Set(['escrow_release']));
    vi.useRealTimers();
  });
});
