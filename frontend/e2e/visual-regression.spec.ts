import { test, expect } from '@playwright/test';

/**
 * Visual-regression coverage for the main dashboard states (issue #1430).
 *
 * IMPORTANT — baseline images are intentionally NOT committed by this change.
 * `toHaveScreenshot()` compares against a baseline PNG that must be generated
 * by actually running this suite (`npx playwright test visual-regression
 * --update-snapshots`) against a real rendered app. No build/browser was run
 * to produce this file, so a human must run that command once, review the
 * generated `visual-regression.spec.ts-snapshots/` images, and commit them
 * separately before this suite can pass in CI.
 */
test.describe('Visual regression — main dashboard states', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
  });

  test('default tutorial tab', async ({ page }) => {
    await expect(page).toHaveScreenshot('tutorial-tab.png');
  });

  test('event listener tab', async ({ page }) => {
    await page.getByTestId('tab-events').click();
    await expect(page).toHaveScreenshot('events-tab.png');
  });

  test('transaction simulator tab', async ({ page }) => {
    await page.getByTestId('tab-simulator').click();
    await expect(page).toHaveScreenshot('simulator-tab.png');
  });

  test('gas cost estimator tab', async ({ page }) => {
    await page.getByTestId('tab-metrics').click();
    await expect(page).toHaveScreenshot('gas-estimator-tab.png');
  });

  test('multi-chain dashboard tab', async ({ page }) => {
    await page.getByTestId('tab-multichain').click();
    await expect(page).toHaveScreenshot('multichain-tab.png');
  });

  test('ABI explorer tab', async ({ page }) => {
    await page.getByTestId('tab-abi').click();
    await expect(page).toHaveScreenshot('abi-explorer-tab.png');
  });

  test('compiler service tab, empty state', async ({ page }) => {
    await page.getByTestId('tab-compiler').click();
    await expect(page).toHaveScreenshot('compiler-tab-empty.png');
  });

  test('dependency analyzer tab, empty state', async ({ page }) => {
    await page.getByTestId('tab-dependencies').click();
    await expect(page).toHaveScreenshot('dependencies-tab-empty.png');
  });

  test('wallet connector, disconnected state', async ({ page }) => {
    await page.getByTestId('tab-wallet').click();
    await expect(page.getByTestId('wallet-list')).toBeVisible();
    await expect(page).toHaveScreenshot('wallet-disconnected.png');
  });

  test('dependency graph tab', async ({ page }) => {
    await page.getByTestId('tab-graph').click();
    await expect(page).toHaveScreenshot('dependency-graph-tab.png');
  });

  test('docs tab', async ({ page }) => {
    await page.getByTestId('tab-docs').click();
    await expect(page).toHaveScreenshot('docs-tab.png');
  });
});
