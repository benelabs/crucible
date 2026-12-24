# E2E tests

Run with `npm run test:e2e` (or `test:e2e:ui` / `test:e2e:headed`).

## Visual regression (`visual-regression.spec.ts`)

These tests compare screenshots of the main dashboard states against
committed baseline PNGs using Playwright's `toHaveScreenshot()`. No baseline
images are checked in yet.

To generate baselines for the first time (or after an intentional layout
change):

```sh
npx playwright test visual-regression --update-snapshots
```

Review the resulting images under `visual-regression.spec.ts-snapshots/`,
then commit them. CI (`.github/workflows/visual-regression.yml`) skips the
comparison step with a notice if that directory doesn't exist yet, and runs
the real comparison once it does.
