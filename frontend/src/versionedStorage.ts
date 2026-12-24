/**
 * Small typed helper for persisting a single versioned UI setting in
 * localStorage. Reads never throw: missing, corrupt, wrong-version or
 * invalid data all resolve to the setting's fallback value.
 */
export interface VersionedSetting<T> {
  /** localStorage key, e.g. "crucible.onboarding.progress". */
  key: string;
  /** Schema version. Stored records with any other version are ignored. */
  version: number;
  /** Value used when nothing valid is stored. */
  fallback: T;
  /** Runtime guard for the stored payload. */
  isValid: (value: unknown) => value is T;
}

type StorageLike = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>;

const defaultStorage = (): StorageLike | null => {
  try {
    return typeof window !== 'undefined' && window.localStorage ? window.localStorage : null;
  } catch {
    // Accessing localStorage can throw when storage is disabled by the browser.
    return null;
  }
};

export function readVersionedSetting<T>(setting: VersionedSetting<T>, storage: StorageLike | null = defaultStorage()): T {
  try {
    const raw = storage?.getItem(setting.key);
    if (!raw) {
      return setting.fallback;
    }
    const record = JSON.parse(raw) as { version?: unknown; data?: unknown } | null;
    if (!record || record.version !== setting.version) {
      return setting.fallback;
    }
    return setting.isValid(record.data) ? record.data : setting.fallback;
  } catch {
    return setting.fallback;
  }
}

/** Returns false when the value could not be stored (quota, storage disabled). */
export function writeVersionedSetting<T>(setting: VersionedSetting<T>, value: T, storage: StorageLike | null = defaultStorage()): boolean {
  try {
    storage?.setItem(setting.key, JSON.stringify({ version: setting.version, data: value }));
    return storage !== null;
  } catch {
    return false;
  }
}

export function clearVersionedSetting<T>(setting: VersionedSetting<T>, storage: StorageLike | null = defaultStorage()): void {
  try {
    storage?.removeItem(setting.key);
  } catch {
    /* storage unavailable; nothing persisted to clear */
  }
}
