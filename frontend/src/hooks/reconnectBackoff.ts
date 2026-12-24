/** Exponential delay with bounded jitter to avoid synchronized reconnect storms. */
export function reconnectDelay(
  attempt: number,
  baseDelayMs: number,
  jitterRatio = 0.2,
  random = Math.random,
): number {
  const safeAttempt = Math.max(1, attempt);
  const exponential = baseDelayMs * 2 ** (safeAttempt - 1);
  const jitter = exponential * Math.max(0, jitterRatio) * random();
  return Math.round(exponential + jitter);
}

