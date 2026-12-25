import { describe, it, expect } from 'vitest';
import {
  clearVersionedSetting,
  readVersionedSetting,
  writeVersionedSetting,
  type VersionedSetting,
} from './versionedStorage';

type Counter = { count: number };

const isCounter = (value: unknown): value is Counter =>
  typeof value === 'object' && value !== null && Number.isInteger((value as Counter).count);

const setting: VersionedSetting<Counter> = {
  key: 'test.counter',
  version: 2,
  fallback: { count: 0 },
  isValid: isCounter,
};

const memoryStorage = () => {
  const data = new Map<string, string>();
  return {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
    raw: data,
  };
};

describe('versionedStorage', () => {
  it('returns the fallback when nothing is stored', () => {
    expect(readVersionedSetting(setting, memoryStorage())).toEqual({ count: 0 });
  });

  it('round-trips a value written with the current version', () => {
    const storage = memoryStorage();
    expect(writeVersionedSetting(setting, { count: 7 }, storage)).toBe(true);
    expect(readVersionedSetting(setting, storage)).toEqual({ count: 7 });
  });

  it('ignores records with a different version', () => {
    const storage = memoryStorage();
    storage.setItem('test.counter', JSON.stringify({ version: 1, data: { count: 5 } }));
    expect(readVersionedSetting(setting, storage)).toEqual({ count: 0 });
  });

  it('ignores corrupt JSON and payloads that fail validation', () => {
    const storage = memoryStorage();
    storage.setItem('test.counter', '{oops');
    expect(readVersionedSetting(setting, storage)).toEqual({ count: 0 });

    storage.setItem('test.counter', JSON.stringify({ version: 2, data: { count: 'many' } }));
    expect(readVersionedSetting(setting, storage)).toEqual({ count: 0 });
  });

  it('clears the stored record', () => {
    const storage = memoryStorage();
    writeVersionedSetting(setting, { count: 3 }, storage);
    clearVersionedSetting(setting, storage);
    expect(storage.raw.has('test.counter')).toBe(false);
    expect(readVersionedSetting(setting, storage)).toEqual({ count: 0 });
  });

  it('never throws when storage is unavailable', () => {
    expect(readVersionedSetting(setting, null)).toEqual({ count: 0 });
    expect(writeVersionedSetting(setting, { count: 1 }, null)).toBe(false);
    expect(() => clearVersionedSetting(setting, null)).not.toThrow();
  });

  it('reports a failed write when storage throws (quota)', () => {
    const throwing = {
      getItem: () => null,
      setItem: () => {
        throw new DOMException('quota', 'QuotaExceededError');
      },
      removeItem: () => undefined,
    };
    expect(writeVersionedSetting(setting, { count: 1 }, throwing)).toBe(false);
  });
});
