# Simple Project Tracker

A Turborepo monorepo.

- `apps/api` — the JSON API (Laravel for Rust). Its own `AGENTS.md` holds the API's structure and
  conventions; read it before working there.
- `apps/web` — the web front end (TanStack Start). Not created yet.
- `docs/plans/` — design plans for the whole project (e.g. `projects-domain.md`).

Commands from the root: `npm run dev`, `npm run lint`, `npm run test` (Turborepo runs each app's
task). App-specific commands (`laravel …`, `cargo …`, `./scripts/test.ps1`) run inside `apps/api`.
