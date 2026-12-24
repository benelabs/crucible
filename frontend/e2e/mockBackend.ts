import type { Page, Route } from '@playwright/test';

/**
 * Deterministic stand-in for the Crucible API on http://localhost:3000.
 * Requests are answered inside the browser with Playwright route handlers, so no
 * server process is needed and every response is fixed by the test.
 *
 * Any API path that a test does not override answers 404 so that unrelated
 * background requests fail fast instead of hanging.
 */
export const API_ORIGIN = 'http://localhost:3000';

export type MockReply = { status: number; body: unknown } | { abort: true };

export interface MockBackend {
  /** Replace the reply for a path (e.g. '/api/v1/contracts/compile'). Replies are consumed in order; the last one repeats. */
  reply(path: string, ...replies: MockReply[]): void;
  /** Requests seen so far for a path, in order. */
  calls(path: string): number;
}

export async function mockBackend(page: Page): Promise<MockBackend> {
  const queues = new Map<string, MockReply[]>();
  const counts = new Map<string, number>();

  await page.route(`${API_ORIGIN}/**`, async (route: Route) => {
    const path = new URL(route.request().url()).pathname;
    counts.set(path, (counts.get(path) ?? 0) + 1);
    const queue = queues.get(path);
    const next = queue && queue.length > 1 ? queue.shift()! : queue?.[0];
    if (!next) {
      await route.fulfill({ status: 404, contentType: 'application/json', body: JSON.stringify({ status: 'error', error: 'not mocked' }) });
      return;
    }
    if ('abort' in next) {
      await route.abort('failed');
      return;
    }
    await route.fulfill({ status: next.status, contentType: 'application/json', body: JSON.stringify(next.body) });
  });

  return {
    reply(path, ...replies) {
      queues.set(path, replies);
    },
    calls(path) {
      return counts.get(path) ?? 0;
    },
  };
}

export const COMPILE_PATH = '/api/v1/contracts/compile';
export const ANALYZE_PATH = '/api/v1/contracts/analyze-dependencies';
