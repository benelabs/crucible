import { lazy, type ComponentType } from 'react';

const CHUNK_RETRIES = 2;

// Browsers report a failed dynamic import with one of these messages. A stale
// deploy or a dropped connection is the usual cause; reloading fetches fresh chunks.
const CHUNK_LOAD_ERROR = /Failed to fetch dynamically imported module|Importing a module script failed|Loading chunk [\w-]+ failed/i;

export function isChunkLoadError(error: unknown): boolean {
  return error instanceof Error && CHUNK_LOAD_ERROR.test(error.message);
}

// React.lazy caches a rejected import for the life of the module, so retries
// have to happen inside the loader rather than by re-rendering.
async function importWithRetry<M>(loader: () => Promise<M>, attempt = 0): Promise<M> {
  try {
    return await loader();
  } catch (error) {
    if (attempt >= CHUNK_RETRIES || !isChunkLoadError(error)) throw error;
    await new Promise((resolve) => setTimeout(resolve, 300 * (attempt + 1)));
    return importWithRetry(loader, attempt + 1);
  }
}

/** Lazily loads one named export of a component module, with chunk-load retries. */
export function lazyTab<K extends string, C extends ComponentType<object>>(
  loader: () => Promise<Record<K, C>>,
  name: K,
) {
  return lazy(async () => {
    const mod = await importWithRetry(loader);
    const component: C = mod[name];
    return { default: component };
  });
}
