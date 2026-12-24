/**
 * Typed failure for calls to the Crucible backend. A failed request is kept
 * separate from a successful result so the UI can never render a failure as
 * an empty, clean report.
 */
export interface ServiceFailure {
  /** HTTP status when the server answered; null when the request never completed. */
  httpStatus: number | null;
  message: string;
}

const readServerMessage = (body: unknown): string | null => {
  if (!body || typeof body !== 'object') {
    return null;
  }
  const candidate = body as { error?: unknown; message?: unknown };
  if (typeof candidate.error === 'string' && candidate.error.trim()) {
    return candidate.error;
  }
  if (typeof candidate.message === 'string' && candidate.message.trim()) {
    return candidate.message;
  }
  return null;
};

/** Builds a failure from a response that was received but is not a usable success. */
export const failureFromResponse = (
  httpStatus: number,
  body: unknown,
): ServiceFailure => ({
  httpStatus,
  message: readServerMessage(body) ?? `Request failed with HTTP ${httpStatus}`,
});

/** Builds a failure from a request that rejected (network down, CORS, bad body). */
export const failureFromNetworkError = (error: unknown): ServiceFailure => {
  const reason = error instanceof Error ? error.message : String(error);
  return { httpStatus: null, message: `Connection error: ${reason}` };
};
