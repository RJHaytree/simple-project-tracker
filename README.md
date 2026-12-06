# Simple Project Tracker

A project tracker built as a Turborepo monorepo: a JSON API written in Rust with
[Laravel for Rust](https://laravel.com/rust/docs), and a web front end in TanStack Start.

[![CI](https://github.com/RJHaytree/simple-project-tracker/actions/workflows/ci.yml/badge.svg)](https://github.com/RJHaytree/simple-project-tracker/actions/workflows/ci.yml)

## Repository layout

| Path | What it is |
| --- | --- |
| `apps/api` | The JSON API (Laravel for Rust 0.2, SQLite in development) |
| `apps/web` | The web front end (TanStack Start) — not created yet |
| `docs/plans` | Design plans, e.g. [`projects-domain.md`](docs/plans/projects-domain.md) |
| `.github/workflows` | CI: formatting, clippy and the API test suite on Linux |

## Status

| Area | State |
| --- | --- |
| Identity (accounts, sign-in, devices, passwords, email verification) | Done |
| Projects — Phase 1 (projects core) | In progress: create, list and view |
| Projects — Phases 2–6 (members, tasks, labels, checklists, comments, attachments, activity) | Planned |
| Web front end | Not started |

## Requirements

- Rust 1.99+ and the [Laravel CLI](https://laravel.com/rust/docs/installation)
- Node.js 22.18+ (or 24.11+) and npm
- Docker Desktop, to run the API tests on Windows (see [Testing](#testing))

## Getting started

```sh
git clone https://github.com/RJHaytree/simple-project-tracker.git
cd simple-project-tracker
npm install                     # root workspace: installs Turborepo

cd apps/api
cp .env.example .env            # SQLite by default
laravel key:generate
laravel migrate
laravel dev                     # API on http://127.0.0.1:8000
```

From the root, `npm run dev`, `npm run lint` and `npm run test` run each app's task through Turborepo.

## The API

Everything is JSON under `/api/v1`. Signed-in requests send `Authorization: Bearer <access_token>`.

### Authentication (`/api/v1/auth`)

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/register` | Create an account; signs in this device and emails a verification link |
| POST | `/login` | Sign in on a new device; returns an access and a refresh token |
| POST | `/refresh` | Swap a refresh token for a new pair (single use; reuse signs the device out) |
| POST | `/logout` | Sign out this device |
| GET | `/me` | The signed-in user |
| PUT | `/password` | Change password; signs out every other device |
| POST | `/forgot-password` · `/reset-password` | Emailed reset link, then set a new password |
| GET · DELETE | `/devices` · `/devices/{device}` | List signed-in devices; sign one out |
| POST · GET | `/email/verification-notification` · `/verify-email/{id}/{hash}` | Send and confirm email verification |

Access tokens last 15 minutes and refresh tokens 30 days (`ACCESS_TOKEN_TTL`, `REFRESH_TOKEN_TTL`).
Emailed links open the app at `FRONTEND_URL`, which finishes the flow by calling the API.

### Projects (`/api/v1/projects`, verified email required)

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/projects` | Your active projects |
| POST | `/projects` | Create a project (you become its owner) |
| GET | `/projects/{project}` | View a project you belong to |

Responses are wrapped as `{"data": …}`; field names are snake_case. The full planned API is in
[`docs/plans/projects-domain.md`](docs/plans/projects-domain.md).

## Architecture

The API is organised by business domain rather than by technical type, after
*Thinking in Domains in Laravel*:

- `src/domain/` — business logic. `identity` is split into sub-domains (`accounts`, `sessions`,
  `passwords`, `verification`); `projects` follows the same pattern. Each exposes only its public
  surface; models and actions inside stay private.
- `src/http/api/` — thin handlers, requests and response resources, mirroring the domains.
- Actions are plain async functions, one per file (`identity::sessions::start(…)`).

Conventions for contributors and coding agents are in [`apps/api/AGENTS.md`](apps/api/AGENTS.md).

## Testing

The API has feature tests for every endpoint, run on in-memory SQLite.

```sh
cd apps/api
cargo test                      # Linux, macOS and CI
./scripts/test.ps1              # Windows: runs the suite in a Linux container (Docker Desktop)
```

Windows needs the container because Laravel for Rust 0.2 can't start its SQLite test databases on
Windows paths. CI runs formatting, clippy (warnings as errors) and the full suite on every push.
