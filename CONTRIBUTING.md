# Contributing to Crucible

## Prerequisites

- **Rust** — Install via [rustup](https://rustup.rs). The workspace uses the stable toolchain.
- **Stellar / Soroban** — The crucible crate depends on `soroban-sdk`. Ensure the `wasm32-unknown-unknown` target is installed: `rustup target add wasm32-unknown-unknown`
- **Backend** — The `backend` crate uses `sqlx` with PostgreSQL. Set `DATABASE_URL` in `backend/.env` before running migrations.
- **Node.js (optional)** — The frontend uses `npm` for dependency management and tests. `npm` is the only supported package manager for `frontend/` — install with `npm ci`, and commit changes to `frontend/package-lock.json` only. Do not add or commit a `bun.lock`, `yarn.lock`, or `pnpm-lock.yaml`; a stray lockfile from another tool creates ambiguity about which dependency graph is authoritative and can produce different installs in CI vs. locally.

## Getting Started
git clone https://github.com/benelabs/crucible.git
cd crucible
cargo build --workspace
cargo test --workspace --all-features

text

## Quality Gates

Run these locally before pushing. CI runs them on every PR:
cargo fmt --all --check
cargo clippy --workspace -- -D warnings
cargo test --workspace --all-features
cargo build --package crucible --target wasm32-unknown-unknown

text

### Documentation checks

`scripts/check-docs.sh` is a grep-based guard that rejects placeholder repository
URLs, stale repository slugs, machine-specific absolute paths, and README badges
that no longer point at the canonical repository's workflows. Run it locally
before opening a PR:

```sh
./scripts/check-docs.sh
```

The same check runs in the `Docs Check` workflow on pull requests, on pushes to
`main` that touch documentation, and weekly on `main`.

### Backend CI

`Backend CI` (`.github/workflows/backend-ci.yml`) is the required status check
for pull requests touching `backend/**`. Keep the `Backend CI / backend` job
enabled in branch protection. It provisions PostgreSQL and Redis service
containers, applies `backend/migrations` with `sqlx migrate run`, and enforces:

```sh
./backend/scripts/check-sqlx-strategy.sh
cargo fmt -p backend -- --check
cargo clippy -p backend --all-targets -- -D warnings
SQLX_OFFLINE=true cargo check -p backend --all-targets
cargo check -p backend --all-targets
cargo test -p backend --all-features
```

The backend uses runtime-checked SQLx queries, so the offline check passes from
a clean checkout today, with no `.sqlx` directory committed anywhere in the repo.

If a future PR introduces a compile-time query macro
(`sqlx::query!`/`query_as!`/`query_scalar!`), `check-sqlx-strategy.sh` will
start failing CI until a real cache is committed. That cache can only be
generated against a live, migrated database — it cannot be hand-written or
guessed, since it encodes the actual column types Postgres returns. Whoever
adds the macro must run, locally, against a Postgres instance with
`backend/migrations` applied:

```sh
cargo install sqlx-cli --locked --no-default-features --features postgres,rustls
DATABASE_URL=postgres://<user>:<password>@localhost:5432/<db> \
  cargo sqlx prepare --workspace -- -p backend
```

and commit the resulting `.sqlx/` directory. Do not commit a hand-written or
placeholder `.sqlx` cache — an incorrect cache is worse than none, since CI
would treat it as verified when it was never checked against a real schema.

## Benchmarks

Crucible uses [Criterion](https://github.com/bheisler/criterion.rs) for performance benchmarks. Benchmarks are located in:

- `backend/benches/` — Backend API performance benchmarks
- Contract-specific benchmark files

**Running benchmarks locally:**

```sh
cargo bench --workspace
```

**Benchmark CI:**

- Benchmarks run automatically on every push to `main`
- Results are uploaded as workflow artifacts
- Historical trends are tracked in the `gh-pages` branch
- View trends at: `https://benelabs.github.io/crucible/dev/bench/`

**Adding new benchmarks:**

1. Create a benchmark file in the appropriate `benches/` directory
2. Use stable benchmark names (avoid dynamic IDs) for trend tracking
3. Document what the benchmark measures and why it matters
4. Keep benchmarks fast (< 10 seconds per run)

**Example benchmark:**

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_mock_env_builder(c: &mut Criterion) {
    c.bench_function("MockEnv::build with 10 contracts", |b| {
        b.iter(|| {
            let env = MockEnv::builder()
                .with_contracts(black_box(10))
                .build();
            env
        });
    });
}

criterion_group!(benches, bench_mock_env_builder);
criterion_main!(benches);
```

## Frontend

The dashboard lives in `frontend/` (Vite + React + TypeScript). Use Node 22, which is pinned in `frontend/.nvmrc`.

```sh
cd frontend
npm ci --legacy-peer-deps   # the flag is needed: i18next has an optional typescript@^5 peer
npm run lint
npx vitest run --coverage   # thresholds are set in frontend/vite.config.ts
npx vite build              # `npm run build` also runs `tsc -b`, which currently fails on main
```

`Frontend Checks` (`.github/workflows/frontend-checks.yml`) runs `frontend / check` (lint, unit tests with coverage, build) and `frontend / e2e` on pull requests that touch `frontend/**`. Failed e2e runs upload Playwright traces, screenshots and the HTML report as the `playwright-failure-artifacts` artifact.

To make these required, add `frontend / check` and `frontend / e2e` as required status checks for `main` in the branch protection settings.

### End-to-end tests

The specs in `frontend/e2e/` run in Chromium against `vite preview`. Backend responses come from `frontend/e2e/mockBackend.ts`, which answers `http://localhost:3000` requests inside the browser, so no API server is needed.

```sh
cd frontend
npx vite build
npx playwright install chromium          # or set PLAYWRIGHT_CHROME_PATH to an installed Chrome
npm run test:e2e -- --project=chromium
npx playwright show-report               # after a failure
```

To add a flow, mock the endpoint it calls with `mockBackend(page)` and `backend.reply(PATH, { status, body })`, then drive the UI in `e2e/app.spec.ts`. Keep specs few and focused on the user-visible outcome.

### Block explorer behaviour

`BlockExplorer3D` shows a list of blocks instead of the canvas when WebGL is unavailable. When `prefers-reduced-motion: reduce` is set, the block animation is paused and the rotate control is disabled; zoom and selection still work. The render loop stops on unmount and while the tab is hidden.

## Workspace Structure

| Crate | Description |
|-------|-------------|
| crucible | Core Soroban test framework with cost tracking, fixtures, and snapshots |
| crucible-macros | Derive macros for fixture attribute |
| backend | Axum-based API server with PostgreSQL |
| frontend | Vite + React dashboard |
| examples | Reference Soroban contracts using the framework |

## Common Commands
cargo test -p crucible --all-features
cargo test -p crucible-macros
cargo test -p backend
cd frontend && npm test
cargo doc --workspace --no-deps --all-features --open

text

## Cost Snapshots

Cost snapshots capture instruction and memory metrics for contract invocations and live in `test_snapshots/cost/` next to the crate under test.

**Normal test runs** — if a snapshot file is missing, the test fails immediately with a message pointing to the missing path. No files are written. This keeps CI and contributor working trees clean.

**Creating or updating snapshots** — set `CRUCIBLE_UPDATE_SNAPSHOTS=1` before running tests:

```sh
CRUCIBLE_UPDATE_SNAPSHOTS=1 cargo test -p crucible --features snapshots
```

This writes (or overwrites) every snapshot that is exercised during the run. Review the diff with `git diff` and commit the updated files alongside your code change.

**Accepting a regression** — if an intentional cost increase exceeds the 5 % default tolerance, re-run with `CRUCIBLE_UPDATE_SNAPSHOTS=1` to record the new baseline, then commit both the code and the updated snapshot.

## Adding a New Example Contract

Before creating a new entry in `examples/`, use the architecture ownership decision tree in `ARCHITECTURE.md` ("Where New Functionality Belongs") to confirm the work belongs in examples and not in `contracts/` or `backend/`.

Use this checklist end-to-end:

- [ ] Create the crate: `cargo new --lib examples/my-example`
- [ ] Add the crate to workspace members in root `Cargo.toml`:
      `examples/my-example`
- [ ] Set `examples/my-example/Cargo.toml` dependencies:
      - `[dependencies] soroban-sdk = { workspace = true }`
      - `[dev-dependencies] crucible = { path = "../../contracts/crucible" }`
- [ ] Set `src/lib.rs` up as a Soroban contract (follow the pattern in `examples/counter/src/lib.rs`)
- [ ] Add `#[cfg(test)] mod test;` in `src/lib.rs`
- [ ] Create `src/test.rs` and write tests using `crucible::prelude::*` (follow `examples/counter/src/test.rs`)
- [ ] Run the example test target: `cargo test -p crucible-example-my-example`
- [ ] Update the Examples table in root `README.md` with links to `examples/my-example/src/lib.rs` and `examples/my-example/src/test.rs`
- [ ] Run `cargo fmt --all`, `cargo clippy --workspace -- -D warnings`, and `cargo test --workspace --all-features`
- [ ] Request review from at least one maintainer before merge

## Issue Triage

Maintainers and triagers keep the issue tracker useful by assigning labels, priorities, and statuses promptly. This section documents that process.

### Label assignment

Every open issue should carry at least one label from each relevant category:

| Category | Labels |
|----------|--------|
| **Area** | `area: backend`, `area: frontend`, `area: contracts`, `area: docs`, `area: infra` |
| **Type** | `type: bug`, `type: feature`, `type: chore`, `type: question` |
| **Priority** | `priority: P0` (critical), `priority: P1` (high), `priority: P2` (medium), `priority: P3` (low) |
| **Status** | `status: needs-triage`, `status: confirmed`, `status: in-progress`, `status: blocked`, `status: wont-fix` |

New issues land with `status: needs-triage` automatically. A triager reviews the issue, reproduces or confirms it, and swaps that label for `status: confirmed` (or `status: wont-fix` with a brief explanation if the issue is out of scope).

### Priority setting

Use this rubric when deciding priority:

- **P0** — Production is broken or data is at risk; requires immediate action.
- **P1** — Major functionality is degraded with no workaround; fix in the current cycle.
- **P2** — Important issue with a viable workaround; fix in the next planned cycle.
- **P3** — Nice-to-have improvement; schedule when capacity allows.

### Status transitions

```
needs-triage → confirmed → in-progress → (closed / merged)
             ↘ wont-fix
             ↘ blocked  (waiting on external dependency or decision)
```

1. **needs-triage** — Default state for new issues. A triager must review within 48 hours for P0/P1 and within one week for P2/P3.
2. **confirmed** — The issue is reproducible and in scope. It is ready for someone to pick up.
3. **in-progress** — A contributor has opened a linked PR or stated they are actively working on it. Add the PR link in a comment.
4. **blocked** — Progress requires an external dependency, a decision, or input from another team. Add a comment explaining what is needed.
5. **wont-fix** — The issue is out of scope, a duplicate, or intentional behaviour. Add a closing comment explaining the decision.

### Closing stale issues

Issues with no activity for 60 days are automatically marked `stale` by the bot. A triager may close stale issues or reset the timer by adding a comment if the issue is still relevant.

### Escalating urgent issues

For P0 issues, ping `@benelabs/maintainers` directly in the issue. Do not wait for the weekly triage rotation.

## Pull Request Process

1. Fork and create a feature branch
2. Make changes, add tests
3. Run quality gates locally
4. Update docs if needed
5. Open PR referencing the issue

## Release Process

Maintainers should follow the release checklist in [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) before publishing a new version. It covers version bumps, changelog prep, SDK and docs verification, packaging, and tagging for both prereleases and stable releases.

## Need Help?

Open an issue on the repository.
