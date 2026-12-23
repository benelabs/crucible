import { defineConfig, devices } from '@playwright/test';

/**
 * E2E suite for the developer portal.
 *
 * Local: `npx vite build && npm run test:e2e` (preview serves dist/ on port 4173).
 * CI: the frontend workflow builds with `npx vite build` and then runs
 * `npx playwright test --project=chromium`.
 * Set PLAYWRIGHT_CHROME_PATH to reuse an installed Chrome instead of downloading one.
 */
const isCI = !!process.env.CI;
const chromePath = process.env.PLAYWRIGHT_CHROME_PATH;

export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  forbidOnly: isCI,
  retries: isCI ? 2 : 0,
  workers: isCI ? 1 : undefined,
  timeout: 30_000,
  reporter: isCI
    ? [['github'], ['html', { open: 'never' }]]
    : [['list'], ['html', { open: 'never' }]],
  use: {
    baseURL: 'http://127.0.0.1:4173',
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
  },
  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        launchOptions: chromePath ? { executablePath: chromePath } : {},
      },
    },
  ],
  webServer: {
    command: 'npm run preview -- --host 127.0.0.1 --port 4173 --strictPort',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: !isCI,
    // Demo mode (issue #1429) is enabled for e2e runs because app.spec.ts's
    // wallet-connection and integration flows exercise the simulated
    // connect/disconnect path on purpose; it must stay off in real builds.
    command: 'npm run dev',
    url: 'http://localhost:5173',
    reuseExistingServer: !process.env.CI,
    env: {
      VITE_DEMO_MODE: 'true',
    },
  },
});
