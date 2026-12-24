/**
 * Minimal in-memory admin token store for privileged frontend features.
 *
 * Tokens are kept in module-level memory only — never written to localStorage.
 * On a 401 response the token is cleared and callers should redirect to sign-in.
 *
 * Usage:
 *   const { token, setToken, clearToken } = useAdminAuth();
 */
import { useState, useCallback } from 'react';

// Module-level store so the token survives re-renders without localStorage
let _token: string | null = null;

export function useAdminAuth() {
  const [token, setTokenState] = useState<string | null>(_token);

  const setToken = useCallback((t: string) => {
    _token = t;
    setTokenState(t);
  }, []);

  const clearToken = useCallback(() => {
    _token = null;
    setTokenState(null);
  }, []);

  return { token, setToken, clearToken };
}

/**
 * Returns the current in-memory admin token without React.
 * Use this inside the API client for header injection.
 */
export function getAdminToken(): string | null {
  return _token;
}
