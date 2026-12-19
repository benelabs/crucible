import { describe, expect, it } from 'vitest';
import { reconnectDelay } from './reconnectBackoff';

describe('reconnectDelay', () => {
  it('doubles the base delay for each retry and adds bounded jitter', () => {
    expect(reconnectDelay(1, 1000, 0.2, () => 0)).toBe(1000);
    expect(reconnectDelay(2, 1000, 0.2, () => 0.5)).toBe(2200);
    expect(reconnectDelay(3, 1000, 0.2, () => 1)).toBe(4800);
  });

  it('never produces a negative delay for invalid inputs', () => {
    expect(reconnectDelay(0, -100, 0.2, () => 1)).toBe(0);
  });
});

