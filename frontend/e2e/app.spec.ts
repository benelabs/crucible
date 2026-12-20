import { test, expect } from '@playwright/test';
import { mockBackend, COMPILE_PATH, ANALYZE_PATH } from './mockBackend';

// Critical contributor flows. Backend responses come from mockBackend.ts so the
// suite is deterministic. Add a flow by mocking its endpoint here, then driving the UI.

test.describe('tab navigation', () => {
  test('switches between panels and marks the active tab', async ({ page }) => {
    await mockBackend(page);
    await page.goto('/');

    await page.getByTestId('tab-compiler').click();
    await expect(page.getByTestId('tab-compiler')).toHaveClass(/active/);
    await expect(page.getByRole('heading', { name: 'On-Demand compilation service' })).toBeVisible();

    await page.getByTestId('tab-dependencies').click();
    await expect(page.getByTestId('tab-dependencies')).toHaveClass(/active/);
    await expect(page.getByTestId('tab-compiler')).not.toHaveClass(/active/);
    await expect(page.getByRole('heading', { name: 'Cargo Dependency Analyzer' })).toBeVisible();
  });
});

test.describe('compiler service', () => {
  test('shows the build output for a successful compile', async ({ page }) => {
    const backend = await mockBackend(page);
    backend.reply(COMPILE_PATH, {
      status: 200,
      body: { status: 'success', data: { status: 'success', logs: 'Finished release', wasmSizeBytes: 4096, compileTimeMs: 120, wasmHash: 'abc123' } },
    });
    await page.goto('/');
    await page.getByTestId('tab-compiler').click();

    await page.getByTestId('compile-button').click();

    await expect(page.getByTestId('compiler-result')).toContainText('Size: 4096 B');
    await expect(page.getByText('Finished release')).toBeVisible();
  });

  test('shows validation errors from the compiler with a retry action', async ({ page }) => {
    const backend = await mockBackend(page);
    backend.reply(
      COMPILE_PATH,
      { status: 422, body: { status: 'error', error: 'error[E0425]: cannot find value `count` in this scope' } },
      { status: 200, body: { status: 'success', data: { status: 'success', logs: 'ok', wasmSizeBytes: 10, compileTimeMs: 1, wasmHash: 'h' } } },
    );
    await page.goto('/');
    await page.getByTestId('tab-compiler').click();

    await page.getByTestId('compile-button').click();
    const error = page.getByTestId('compiler-error');
    await expect(error).toContainText('error[E0425]: cannot find value `count` in this scope');
    await expect(error).toContainText('HTTP 422');

    await page.getByTestId('compiler-error-retry').click();
    await expect(page.getByTestId('compiler-result')).toContainText('Size: 10 B');
    await expect(error).toHaveCount(0);
  });
});

test.describe('dependency analyzer', () => {
  test('a failed audit is shown as an error, never as a clean result', async ({ page }) => {
    const backend = await mockBackend(page);
    backend.reply(ANALYZE_PATH, { status: 500, body: { status: 'error', error: 'advisory database unavailable' } });
    await page.goto('/');
    await page.getByTestId('tab-dependencies').click();

    await page.getByTestId('analyze-button').click();

    const error = page.getByTestId('analyzer-error');
    await expect(error).toContainText('advisory database unavailable');
    await expect(error).toContainText('HTTP 500');
    await expect(page.getByText('Vulnerabilities:')).toHaveCount(0);
  });
});

test.describe('language switching', () => {
  test('selecting a language persists it for the next visit', async ({ page }) => {
    await mockBackend(page);
    await page.goto('/');

    const select = page.locator('#language-select');
    await select.selectOption('es');

    await expect(select).toHaveValue('es');
    await expect.poll(() => page.evaluate(() => localStorage.getItem('i18nextLng'))).toBe('es');
  });
});
