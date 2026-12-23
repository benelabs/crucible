import { renderHook } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { useDemoMode } from './useDemoMode';

describe('useDemoMode', () => {
  it('is off by default in the test environment', () => {
    const { result } = renderHook(() => useDemoMode());
    expect(result.current).toBe(false);
  });
});
