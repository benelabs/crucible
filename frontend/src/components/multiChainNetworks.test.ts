import { describe, expect, it, vi } from 'vitest';
import {
  checkNetworkHealth,
  CUSTOM_NETWORKS_STORAGE_KEY,
  getHealthRetryDelay,
  loadCustomNetworks,
  parseCustomNetworks,
  saveCustomNetworks,
  validateCustomNetwork,
} from './multiChainNetworks';
import type { NetworkConfig } from './multiChainNetworks';

const network: NetworkConfig = {
  id: 'custom-test',
  name: 'Test network',
  rpcUrl: 'https://rpc.example.test',
  passphrase: 'Test Network',
  isCustom: true,
};

function rpcFetch(
  getNetworkResult: unknown = { passphrase: network.passphrase },
  ledgerResult: unknown = { sequence: 42 },
) {
  return vi.fn(async (_input: RequestInfo | URL, init?: RequestInit) => {
    const { method } = JSON.parse(String(init?.body)) as { method: string };
    const result = method === 'getNetwork' ? getNetworkResult : ledgerResult;
    return new Response(JSON.stringify({ result }), { status: 200 });
  }) as typeof fetch;
}

describe('multi-chain network health', () => {
  it('uses live network passphrase, ledger sequence, and request latency', async () => {
    const fetchImpl = rpcFetch();
    const result = await checkNetworkHealth(network, { fetchImpl });

    expect(result).toMatchObject({ status: 'online', latestLedger: 42 });
    expect(result.pingMs).toEqual(expect.any(Number));
    expect(fetchImpl).toHaveBeenCalledTimes(2);
  });

  it('reports offline when RPC data is malformed or belongs to another network', async () => {
    const invalidLedger = await checkNetworkHealth(network, {
      fetchImpl: rpcFetch(undefined, { sequence: '42' }),
    });
    const wrongPassphrase = await checkNetworkHealth(network, {
      fetchImpl: rpcFetch({ passphrase: 'Different network' }),
    });

    expect(invalidLedger).toMatchObject({ status: 'offline', latestLedger: null });
    expect(wrongPassphrase.error).toContain('passphrase');
  });

  it('bounds a slow RPC request with a timeout', async () => {
    vi.useFakeTimers();
    const fetchImpl = vi.fn((_input: RequestInfo | URL, init?: RequestInit) => new Promise<Response>((_resolve, reject) => {
      init?.signal?.addEventListener('abort', () => reject(new Error('aborted')), { once: true });
    })) as typeof fetch;
    const healthPromise = checkNetworkHealth(network, { fetchImpl, timeoutMs: 25 });

    await vi.advanceTimersByTimeAsync(25);
    await expect(healthPromise).resolves.toMatchObject({
      status: 'offline',
      latestLedger: null,
      error: 'RPC request timed out after 25 ms.',
    });
    vi.useRealTimers();
  });

  it('backs off retry intervals exponentially and caps them', () => {
    expect(getHealthRetryDelay(1)).toBe(2_000);
    expect(getHealthRetryDelay(3)).toBe(8_000);
    expect(getHealthRetryDelay(20)).toBe(60_000);
  });
});

describe('custom network validation and storage', () => {
  const validInput = {
    name: 'Private network',
    rpcUrl: 'https://rpc.example.test',
    passphrase: 'Private Test Network',
  };

  it('requires HTTPS in production and rejects URL credentials', () => {
    expect(validateCustomNetwork({ ...validInput, rpcUrl: 'http://rpc.example.test' }, true))
      .toContain('HTTPS');
    expect(validateCustomNetwork({ ...validInput, rpcUrl: 'https://user:pass@example.test' }, false))
      .toContain('credentials');
    expect(validateCustomNetwork({ ...validInput, rpcUrl: 'https://rpc.example.test?api_key=secret' }, false))
      .toContain('credentials');
    expect(validateCustomNetwork({ ...validInput, rpcUrl: 'https://rpc.example.test?key=secret' }, false))
      .toContain('credentials');
    expect(validateCustomNetwork({ ...validInput, rpcUrl: 'http://localhost:8000' }, false)).toBeNull();
    expect(validateCustomNetwork({ ...validInput, rpcUrl: 'http://localhost:8000' }, true))
      .toContain('HTTPS');
  });

  it('validates saved schema before loading and handles storage failures', () => {
    const serialized = JSON.stringify([{ ...network }]);
    expect(parseCustomNetworks(serialized, true).networks).toHaveLength(1);
    expect(parseCustomNetworks('{broken', true).error).toBeTruthy();
    expect(parseCustomNetworks(JSON.stringify([{ ...network, rpcUrl: 'http://remote.test' }]), true).networks)
      .toHaveLength(0);

    const failingStorage = {
      getItem: () => { throw new Error('storage disabled'); },
      setItem: () => { throw new Error('quota exceeded'); },
    };
    expect(loadCustomNetworks(failingStorage, false).error).toContain('could not be loaded');
    expect(saveCustomNetworks(failingStorage, [network], false)).toContain('could not be saved');
  });

  it('persists only validated custom network configuration', () => {
    const values = new Map<string, string>();
    const storage = {
      getItem: (key: string) => values.get(key) ?? null,
      setItem: (key: string, value: string) => { values.set(key, value); },
    };

    expect(saveCustomNetworks(storage, [network], true)).toBeNull();
    expect(values.has(CUSTOM_NETWORKS_STORAGE_KEY)).toBe(true);
    expect(loadCustomNetworks(storage, true).networks).toEqual([network]);
    expect(saveCustomNetworks(storage, [{ ...network, rpcUrl: 'http://remote.test' }], true))
      .toContain('HTTPS');
  });
});
