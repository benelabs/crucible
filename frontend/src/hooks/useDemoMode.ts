/**
 * Single source of truth for whether the app is running with simulated/mock
 * data (wallet connections, gas estimates, RPC health) instead of real
 * integrations. Baked in at build time via Vite's `import.meta.env`, so a
 * production build compiled without `VITE_DEMO_MODE=true` can never have it
 * silently turn on at runtime.
 */
const DEMO_MODE_ENABLED = import.meta.env.VITE_DEMO_MODE === 'true';

export function useDemoMode(): boolean {
  return DEMO_MODE_ENABLED;
}
