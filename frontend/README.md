# Crucible Frontend

React + TypeScript + Vite frontend for Crucible's smart-contract playground (compiler/analyzer output, contract ABI explorer, transaction simulator, live event feed).

## Prerequisites

- **Node.js 20** (matches the version CI uses in `.github/workflows/lighthouse.yml`)
- **npm** — this project's sole supported package manager. Use `npm`, not `yarn`/`pnpm`/`bun`, so your installs match CI and `package-lock.json`.

## Install

```sh
cd frontend
npm ci
```

## Environment variables

All frontend env vars use Vite's `VITE_` prefix (see `vite.config.ts`/`import.meta.env`). The complete list actually referenced in source today:

| Variable | Required | Purpose |
| --- | --- | --- |
| `VITE_CONTRACT_DOCS_ENDPOINT` | No (has a built-in default) | Base URL `ContractDocumentationViewer` fetches contract documentation from. Only needs to be set if you want to point the docs viewer at something other than the default endpoint. |

Copy `.env.example` (if present) to `.env.local`, or export the variable in your shell, before running `npm run dev` / `npm run build`.

## Running the backend locally

This frontend talks to the real Crucible backend (Rust/Axum) for compilation, simulation, and event data — **there is currently no mock API server or fixture-based mock in this repository** (no MSW, no mirage, no local fixture server). To develop against real data, start the backend and its dependencies from the repo root:

```sh
docker compose up -d
```

This brings up the backend API (port 8080), PostgreSQL, and Redis. See `backend/README.md`/`docker-compose.yml` for backend-specific setup (migrations, `.env` configuration, etc.). Then run the frontend dev server as usual (`npm run dev`) — it will hit the real backend.

## Unit tests

```sh
npm test
```

Runs the Vitest suite (`vitest run`).

## End-to-end tests

End-to-end tests use Playwright (`frontend/e2e/`, configured in `playwright.config.ts`):

```sh
npm run test:e2e          # headless
npm run test:e2e:headed   # headed browser
npm run test:e2e:ui       # Playwright's interactive UI mode
```

The Playwright config starts its own dev server against `http://localhost:5173`; no separate `npm run dev` step is needed first.

## Other scripts

```sh
npm run dev      # Vite dev server
npm run build    # tsc -b && vite build
npm run lint      # eslint .
npm run preview  # preview a production build locally
```
