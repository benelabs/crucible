/**
 * Offline storage and optimistic UI helper using IndexedDB.
 * Falls back to a no-op in-memory store when IndexedDB is unavailable
 * (private browsing, storage quota exceeded, or disabled).
 */

const DB_NAME = 'CrucibleOfflineDB';
const DB_VERSION = 1;
const STORE_DASHBOARD = 'dashboard_state';
const STORE_PENDING_MUTATIONS = 'pending_mutations';

/** TTL for dashboard cache entries: 5 minutes */
const CACHE_TTL_MS = 5 * 60 * 1000;
/** Maximum number of pending mutations to queue */
const MAX_PENDING_MUTATIONS = 50;

// ── Availability check ────────────────────────────────────────────────────────

function isIndexedDBAvailable(): boolean {
  try {
    return typeof indexedDB !== 'undefined' && indexedDB !== null;
  } catch {
    return false;
  }
}

// ── In-memory fallback store ──────────────────────────────────────────────────

const memoryCache = new Map<string, { data: unknown; timestamp: number }>();
const memoryMutations: Array<{ id: number; action: string; payload: unknown; timestamp: number }> = [];
let memoryMutationIdCounter = 1;

// ── IndexedDB open ────────────────────────────────────────────────────────────

function openDB(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, DB_VERSION);

    request.onupgradeneeded = (event) => {
      const db = (event.target as IDBOpenDBRequest).result;
      if (!db.objectStoreNames.contains(STORE_DASHBOARD)) {
        db.createObjectStore(STORE_DASHBOARD, { keyPath: 'id' });
      }
      if (!db.objectStoreNames.contains(STORE_PENDING_MUTATIONS)) {
        db.createObjectStore(STORE_PENDING_MUTATIONS, { keyPath: 'id', autoIncrement: true });
      }
    };

    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

// ── Dashboard cache ───────────────────────────────────────────────────────────

export async function saveDashboardCache(id: string, data: unknown): Promise<void> {
  const entry = { id, data, timestamp: Date.now() };

  if (!isIndexedDBAvailable()) {
    memoryCache.set(id, { data, timestamp: entry.timestamp });
    return;
  }

  try {
    const db = await openDB();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE_DASHBOARD, 'readwrite');
      tx.objectStore(STORE_DASHBOARD).put(entry);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } catch (err) {
    if (err instanceof DOMException && err.name === 'QuotaExceededError') {
      console.warn('[offlineStorage] Quota exceeded; using in-memory fallback.');
      memoryCache.set(id, { data, timestamp: entry.timestamp });
      return;
    }
    throw err;
  }
}

export async function getDashboardCache<T = unknown>(id: string): Promise<T | null> {
  if (!isIndexedDBAvailable()) {
    const entry = memoryCache.get(id);
    if (!entry || Date.now() - entry.timestamp > CACHE_TTL_MS) return null;
    return entry.data as T;
  }

  try {
    const db = await openDB();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE_DASHBOARD, 'readonly');
      const request = tx.objectStore(STORE_DASHBOARD).get(id);
      request.onsuccess = () => {
        const result = request.result as { data: T; timestamp: number } | undefined;
        if (!result || Date.now() - result.timestamp > CACHE_TTL_MS) {
          resolve(null);
        } else {
          resolve(result.data);
        }
      };
      request.onerror = () => reject(request.error);
    });
  } catch {
    return null;
  }
}

// ── Pending mutations ─────────────────────────────────────────────────────────

export async function addPendingMutation(action: string, payload: unknown): Promise<number> {
  if (!isIndexedDBAvailable()) {
    if (memoryMutations.length >= MAX_PENDING_MUTATIONS) {
      console.warn('[offlineStorage] Pending mutation queue full; dropping oldest entry.');
      memoryMutations.shift();
    }
    const id = memoryMutationIdCounter++;
    memoryMutations.push({ id, action, payload, timestamp: Date.now() });
    return id;
  }

  try {
    const db = await openDB();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE_PENDING_MUTATIONS, 'readwrite');
      const store = tx.objectStore(STORE_PENDING_MUTATIONS);
      // Enforce queue size: drop oldest if at limit
      const countReq = store.count();
      countReq.onsuccess = () => {
        if (countReq.result >= MAX_PENDING_MUTATIONS) {
          const cursorReq = store.openCursor();
          cursorReq.onsuccess = () => {
            const cursor = cursorReq.result;
            if (cursor) cursor.delete();
          };
        }
        const addReq = store.add({ action, payload, timestamp: Date.now() });
        addReq.onsuccess = () => resolve(addReq.result as number);
        addReq.onerror = () => reject(addReq.error);
      };
      tx.onerror = () => reject(tx.error);
    });
  } catch (err) {
    if (err instanceof DOMException && err.name === 'QuotaExceededError') {
      console.warn('[offlineStorage] Quota exceeded adding mutation; using in-memory fallback.');
      const id = memoryMutationIdCounter++;
      memoryMutations.push({ id, action, payload, timestamp: Date.now() });
      return id;
    }
    throw err;
  }
}

export async function getPendingMutations(): Promise<
  Array<{ id: number; action: string; payload: unknown }>
> {
  if (!isIndexedDBAvailable()) {
    return memoryMutations.map(({ id, action, payload }) => ({ id, action, payload }));
  }

  try {
    const db = await openDB();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE_PENDING_MUTATIONS, 'readonly');
      const request = tx.objectStore(STORE_PENDING_MUTATIONS).getAll();
      request.onsuccess = () => resolve(request.result || []);
      request.onerror = () => reject(request.error);
    });
  } catch {
    return [];
  }
}

export async function clearPendingMutation(id: number): Promise<void> {
  if (!isIndexedDBAvailable()) {
    const idx = memoryMutations.findIndex((m) => m.id === id);
    if (idx !== -1) memoryMutations.splice(idx, 1);
    return;
  }

  try {
    const db = await openDB();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE_PENDING_MUTATIONS, 'readwrite');
      tx.objectStore(STORE_PENDING_MUTATIONS).delete(id);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } catch {
    // Best-effort; don't throw on cleanup failure
  }
}
