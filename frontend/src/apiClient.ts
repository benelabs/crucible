/**
 * Shared API client for all backend requests.
 * Base URL is read from VITE_API_BASE_URL (defaults to http://localhost:3000).
 */

const BASE_URL =
  (typeof import.meta !== 'undefined' && (import.meta as any).env?.VITE_API_BASE_URL) ||
  'http://localhost:3000';

export class ApiError extends Error {
  constructor(
    public readonly status: number,
    message: string,
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

async function request<T>(
  path: string,
  options: RequestInit = {},
  signal?: AbortSignal,
): Promise<T> {
  const response = await fetch(`${BASE_URL}${path}`, {
    ...options,
    signal,
    headers: {
      'Content-Type': 'application/json',
      ...(options.headers ?? {}),
    },
  });

  if (!response.ok) {
    throw new ApiError(response.status, `API error ${response.status}: ${path}`);
  }

  return response.json() as Promise<T>;
}

// ── Contracts ─────────────────────────────────────────────────────────────────

export interface CompileRequest {
  projectName: string;
  sourceCode: string;
}

export interface CompileResult {
  status: string;
  logs: string;
}

export interface AnalyzeRequest {
  cargoToml: string;
}

export interface AnalyzeResult {
  dependencies: unknown[];
  cyclesDetected: boolean;
  vulnerabilityCount: number;
}

export function compileContract(
  body: CompileRequest,
  signal?: AbortSignal,
): Promise<{ status: string; data: CompileResult }> {
  return request('/api/v1/contracts/compile', {
    method: 'POST',
    body: JSON.stringify(body),
  }, signal);
}

export function analyzeDependencies(
  body: AnalyzeRequest,
  signal?: AbortSignal,
): Promise<{ status: string; data: AnalyzeResult }> {
  return request('/api/v1/contracts/analyze-dependencies', {
    method: 'POST',
    body: JSON.stringify(body),
  }, signal);
}
