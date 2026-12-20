export const CUSTOM_NETWORKS_STORAGE_KEY = 'crucible_custom_networks';
export const RPC_TIMEOUT_MS = 5_000;
export const HEALTH_POLL_INTERVAL_MS = 15_000;
export const HEALTH_RETRY_BASE_MS = 2_000;
export const HEALTH_RETRY_MAX_MS = 60_000;
const MAX_CUSTOM_NETWORKS = 50;

export interface NetworkConfig {
  id: string;
  name: string;
  rpcUrl: string;
  passphrase: string;
  isCustom?: boolean;
}

export type NetworkStatus = 'pending' | 'online' | 'offline';

export interface NetworkHealth {
  status: NetworkStatus;
  pingMs: number | null;
  latestLedger: number | null;
  error?: string;
}

export const DEFAULT_NETWORKS: NetworkConfig[] = [
  {
    id: 'mainnet',
    name: 'Soroban Mainnet',
    rpcUrl: 'https://soroban-mainnet.stellar.org:443',
    passphrase: 'Public Global Stellar Network ; October 2015',
  },
  {
    id: 'testnet',
    name: 'Soroban Testnet',
    rpcUrl: 'https://soroban-testnet.stellar.org',
    passphrase: 'Test SDF Network ; September 2015',
  },
  {
    id: 'futurenet',
    name: 'Soroban Futurenet',
    rpcUrl: 'https://rpc-futurenet.stellar.org',
    passphrase: 'Test SDF Future Network ; October 2022',
  },
  {
    id: 'sandbox',
    name: 'Local Sandbox',
    rpcUrl: 'http://localhost:8000',
    passphrase: 'Standalone Network ; Standalone',
  },
];

export interface CustomNetworkInput {
  name: string;
  rpcUrl: string;
  passphrase: string;
}

export function validateCustomNetwork(
  input: CustomNetworkInput,
  isProduction: boolean,
): string | null {
  const name = input.name.trim();
  const passphrase = input.passphrase.trim();
  if (!name || name.length > 64 || containsControlCharacters(name)) {
    return 'Network name must be between 1 and 64 printable characters.';
  }
  if (!passphrase || passphrase.length > 256 || containsControlCharacters(passphrase)) {
    return 'Network passphrase must be between 1 and 256 printable characters.';
  }

  let url: URL;
  try {
    url = new URL(input.rpcUrl.trim());
  } catch {
    return 'Enter a valid RPC URL.';
  }

  if (url.username || url.password) return 'RPC URLs must not contain credentials.';
  if (url.hash) return 'RPC URLs must not contain fragments.';
  for (const key of url.searchParams.keys()) {
    if (/(^key$|api[_-]?key|token|secret|password|auth|credential|signature|^sig$)/i.test(key)) {
      return 'RPC URLs must not contain credentials.';
    }
  }

  const isLoopback = ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname);
  if (url.protocol !== 'https:' && !(url.protocol === 'http:' && !isProduction && isLoopback)) {
    return isProduction
      ? 'RPC URLs must use HTTPS in production.'
      : 'Use HTTPS, or HTTP for a local development endpoint.';
  }

  return null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function containsControlCharacters(value: string): boolean {
  return Array.from(value).some((character) => {
    const code = character.charCodeAt(0);
    return code <= 31 || code === 127;
  });
}

export function parseCustomNetworks(
  serialized: string | null,
  isProduction: boolean,
): { networks: NetworkConfig[]; error: string | null } {
  if (serialized === null) return { networks: [], error: null };

  try {
    const parsed: unknown = JSON.parse(serialized);
    if (!Array.isArray(parsed) || parsed.length > MAX_CUSTOM_NETWORKS) {
      return { networks: [], error: 'Saved custom networks have an invalid format.' };
    }

    const networks: NetworkConfig[] = [];
    const ids = new Set<string>();
    for (const value of parsed) {
      if (!isRecord(value)
        || typeof value.id !== 'string'
        || !/^custom-[\w-]{1,80}$/.test(value.id)
        || ids.has(value.id)
        || typeof value.name !== 'string'
        || typeof value.rpcUrl !== 'string'
        || typeof value.passphrase !== 'string') {
        return { networks: [], error: 'Saved custom networks have an invalid format.' };
      }

      const input = {
        name: value.name.trim(),
        rpcUrl: value.rpcUrl.trim(),
        passphrase: value.passphrase.trim(),
      };
      const validationError = validateCustomNetwork(input, isProduction);
      if (validationError) return { networks: [], error: `A saved custom network is invalid: ${validationError}` };

      ids.add(value.id);
      networks.push({ id: value.id, ...input, isCustom: true });
    }

    return { networks, error: null };
  } catch {
    return { networks: [], error: 'Saved custom networks could not be read because their data is invalid.' };
  }
}

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

export function loadCustomNetworks(
  storage: StorageLike,
  isProduction: boolean,
): { networks: NetworkConfig[]; error: string | null } {
  try {
    return parseCustomNetworks(storage.getItem(CUSTOM_NETWORKS_STORAGE_KEY), isProduction);
  } catch {
    return { networks: [], error: 'Custom networks could not be loaded from browser storage.' };
  }
}

export function saveCustomNetworks(
  storage: StorageLike,
  networks: NetworkConfig[],
  isProduction: boolean,
): string | null {
  const serialized = JSON.stringify(networks);
  const validated = parseCustomNetworks(serialized, isProduction);
  if (validated.error) return validated.error;

  try {
    storage.setItem(CUSTOM_NETWORKS_STORAGE_KEY, serialized);
    return null;
  } catch {
    return 'Custom networks could not be saved to browser storage. Check available storage and try again.';
  }
}

async function rpcCall(
  network: NetworkConfig,
  method: 'getNetwork' | 'getLatestLedger',
  fetchImpl: typeof fetch,
  timeoutMs: number,
  signal?: AbortSignal,
): Promise<unknown> {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), timeoutMs);
  const abortFromCaller = () => controller.abort();
  signal?.addEventListener('abort', abortFromCaller, { once: true });

  try {
    const response = await fetchImpl(network.rpcUrl, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ jsonrpc: '2.0', id: method, method }),
      signal: controller.signal,
    });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);

    const payload: unknown = await response.json();
    if (!isRecord(payload) || payload.error !== undefined || !isRecord(payload.result)) {
      throw new Error(`Invalid ${method} response`);
    }
    return payload.result;
  } catch (error) {
    if (signal?.aborted) throw new Error('Health check cancelled.', { cause: error });
    if (controller.signal.aborted) throw new Error(`RPC request timed out after ${timeoutMs} ms.`, { cause: error });
    throw error instanceof Error ? error : new Error('RPC request failed.', { cause: error });
  } finally {
    clearTimeout(timeout);
    signal?.removeEventListener('abort', abortFromCaller);
  }
}

export async function checkNetworkHealth(
  network: NetworkConfig,
  options: {
    fetchImpl?: typeof fetch;
    timeoutMs?: number;
    signal?: AbortSignal;
  } = {},
): Promise<NetworkHealth> {
  const startedAt = Date.now();
  const timeoutMs = options.timeoutMs ?? RPC_TIMEOUT_MS;

  try {
    const fetchImpl = options.fetchImpl ?? fetch;
    const [networkResult, ledgerResult] = await Promise.all([
      rpcCall(network, 'getNetwork', fetchImpl, timeoutMs, options.signal),
      rpcCall(network, 'getLatestLedger', fetchImpl, timeoutMs, options.signal),
    ]);

    if (!isRecord(networkResult) || networkResult.passphrase !== network.passphrase) {
      throw new Error('RPC network passphrase does not match the configured network.');
    }
    if (!isRecord(ledgerResult)
      || typeof ledgerResult.sequence !== 'number'
      || !Number.isSafeInteger(ledgerResult.sequence)
      || ledgerResult.sequence < 1) {
      throw new Error('RPC returned an invalid latest ledger sequence.');
    }

    return {
      status: 'online',
      pingMs: Math.max(0, Date.now() - startedAt),
      latestLedger: ledgerResult.sequence,
    };
  } catch (error) {
    return {
      status: 'offline',
      pingMs: Math.max(0, Date.now() - startedAt),
      latestLedger: null,
      error: error instanceof Error ? error.message : 'RPC health check failed.',
    };
  }
}

export function getHealthRetryDelay(failureCount: number): number {
  return Math.min(HEALTH_RETRY_BASE_MS * (2 ** Math.max(0, failureCount - 1)), HEALTH_RETRY_MAX_MS);
}
