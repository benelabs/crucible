import { Profiler } from 'react';
import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { EventListenerDashboard } from './EventListenerDashboard';
import { createNextEvent, type ContractEvent, type EventStream } from './eventFeed';

/** Controllable stand-in for the event stream; records subscribe/unsubscribe calls. */
const createFakeStream = () => {
  const listeners = new Set<(event: ContractEvent) => void>();
  const subscribe = vi.fn((_options: { contractId: string | null }, listener: (event: ContractEvent) => void) => {
    listeners.add(listener);
    return () => {
      listeners.delete(listener);
    };
  });
  const emit = (count: number, startSequence = 1) => {
    for (let index = 0; index < count; index += 1) {
      const event = createNextEvent(startSequence + index, 12_940_000, null);
      if (event) {
        listeners.forEach((listener) => listener(event));
      }
    }
  };
  return { stream: { subscribe } as EventStream, subscribe, emit, listenerCount: () => listeners.size };
};

/** Advances the live stream and then drains the zero-delay batch flush that commits its events. */
const advanceLive = (ms: number) => {
  act(() => {
    vi.advanceTimersByTime(ms);
    vi.advanceTimersByTime(1);
  });
};

describe('EventListenerDashboard', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-05-31T14:00:00.000Z'));
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('renders listener status, metrics, feed, and details', () => {
    render(<EventListenerDashboard />);

    expect(screen.getByText('Event Listener')).toBeInTheDocument();
    expect(screen.getByTestId('listener-status')).toHaveTextContent('connected');
    expect(screen.getByText('Events')).toBeInTheDocument();
    expect(screen.getByTestId('event-feed')).toBeInTheDocument();
    expect(screen.getByTestId('event-details')).toHaveTextContent('transfer');
  });

  it('filters events by severity', () => {
    render(<EventListenerDashboard />);

    fireEvent.click(screen.getByTestId('severity-critical'));

    expect(screen.getByTestId('severity-critical')).toHaveClass('active');
    expect(screen.getByTestId('event-feed')).toHaveTextContent('admin_call');
    expect(screen.getByTestId('event-feed')).not.toHaveTextContent('transfer');
  });

  it('filters events by search query', () => {
    render(<EventListenerDashboard />);

    fireEvent.change(screen.getByTestId('event-search'), {
      target: { value: 'escrow' },
    });

    expect(screen.getByTestId('event-feed')).toHaveTextContent('escrow_release');
    expect(screen.getByTestId('event-feed')).not.toHaveTextContent('admin_call');
  });

  it('shows an empty state when filters match no events', () => {
    render(<EventListenerDashboard />);

    fireEvent.change(screen.getByTestId('event-search'), {
      target: { value: 'does-not-exist' },
    });

    expect(screen.getByTestId('empty-feed')).toBeInTheDocument();
    expect(screen.getByTestId('event-details')).toHaveTextContent('No event selected.');
  });

  it('selects an event and updates the detail panel', () => {
    render(<EventListenerDashboard />);

    fireEvent.click(screen.getByTestId('event-row-0000859036408881149-0000000004'));

    expect(screen.getByTestId('event-details')).toHaveTextContent('admin_call');
    expect(screen.getByTestId('event-details')).toHaveTextContent('governance.admin');
  });

  it('appends live events while connected', () => {
    render(<EventListenerDashboard />);

    advanceLive(1800);

    expect(screen.getByTestId('event-row-0000859036408882001-0000000001')).toBeInTheDocument();
    expect(screen.getByTestId('event-feed')).toHaveTextContent('approval');
  });

  it('pauses and resumes the live feed', () => {
    render(<EventListenerDashboard />);

    fireEvent.click(screen.getByTestId('pause-feed'));
    expect(screen.getByTestId('listener-status')).toHaveTextContent('paused');

    advanceLive(1800);
    expect(screen.queryByTestId('event-row-0000859036408882001-0000000001')).not.toBeInTheDocument();

    fireEvent.click(screen.getByTestId('resume-feed'));
    expect(screen.getByTestId('listener-status')).toHaveTextContent('connected');

    advanceLive(1800);
    expect(screen.getByTestId('event-row-0000859036408882001-0000000001')).toBeInTheDocument();
  });

  it('disconnects the listener', () => {
    render(<EventListenerDashboard />);

    fireEvent.click(screen.getByTestId('disconnect-feed'));

    expect(screen.getByTestId('listener-status')).toHaveTextContent('disconnected');
    expect(screen.getByTestId('resume-feed')).toBeInTheDocument();
  });

  it('filters buffered events by topic on the client', () => {
    render(<EventListenerDashboard />);

    fireEvent.change(screen.getByTestId('topic-filter'), { target: { value: 'escrow.release' } });

    expect(screen.getByTestId('event-feed')).toHaveTextContent('escrow_release');
    expect(screen.getByTestId('event-feed')).not.toHaveTextContent('transfer');
    expect(screen.getByTestId('event-feed')).not.toHaveTextContent('admin_call');
  });

  it('subscribes the stream to the selected contract and unsubscribes the previous one', () => {
    const fake = createFakeStream();
    render(<EventListenerDashboard stream={fake.stream} />);
    expect(fake.subscribe).toHaveBeenLastCalledWith({ contractId: null }, expect.any(Function));
    expect(fake.listenerCount()).toBe(1);

    fireEvent.change(screen.getByTestId('contract-filter'), { target: { value: 'CC4RQ3KX37R4XTQGDN3Q6O5IPTVRUKZSDHFDMB4JYCNKUEK9JH6B20KV' } });

    expect(fake.subscribe).toHaveBeenLastCalledWith(
      { contractId: 'CC4RQ3KX37R4XTQGDN3Q6O5IPTVRUKZSDHFDMB4JYCNKUEK9JH6B20KV' },
      expect.any(Function),
    );
    expect(fake.listenerCount()).toBe(1);
  });

  it('unsubscribes from the stream while paused and resubscribes on resume', () => {
    const fake = createFakeStream();
    render(<EventListenerDashboard stream={fake.stream} />);

    fireEvent.click(screen.getByTestId('pause-feed'));
    expect(fake.listenerCount()).toBe(0);

    fireEvent.click(screen.getByTestId('resume-feed'));
    expect(fake.listenerCount()).toBe(1);
  });

  it('keeps the buffer within the selected limit and reports dropped events', () => {
    const fake = createFakeStream();
    render(<EventListenerDashboard stream={fake.stream} />);
    expect(screen.queryByTestId('events-dropped')).not.toBeInTheDocument();

    fireEvent.change(screen.getByTestId('buffer-limit'), { target: { value: '20' } });
    expect(screen.queryByTestId('events-dropped')).not.toBeInTheDocument();

    act(() => {
      fake.emit(30);
      vi.advanceTimersByTime(1);
    });

    expect(screen.getByTestId('event-feed').querySelectorAll('.event-row')).toHaveLength(20);
    // 5 seeded + 30 live = 35 received, 20 kept, so 15 were dropped.
    expect(screen.getByTestId('events-dropped')).toHaveTextContent('15 events dropped (buffer limit 20)');
  });

  it('bounds memory and render count during a burst of 5,000 events', () => {
    const fake = createFakeStream();
    let commits = 0;
    const { container } = render(
      <Profiler id="event-dashboard" onRender={() => { commits += 1; }}>
        <EventListenerDashboard stream={fake.stream} />
      </Profiler>,
    );
    const commitsBeforeBurst = commits;

    act(() => {
      fake.emit(5000, 1);
      vi.advanceTimersByTime(1);
    });

    const rows = container.querySelectorAll('.event-row');
    expect(rows.length).toBeLessThanOrEqual(80);
    expect(within(container).getByTestId('events-dropped')).toHaveTextContent(/[\d,]+ events dropped/);
    // The burst is committed as one batch, not one render per event.
    expect(commits - commitsBeforeBurst).toBeLessThanOrEqual(3);
  });
});
