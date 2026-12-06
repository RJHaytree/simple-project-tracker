# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

This app is organized by business domain (after "Thinking in Domains in Laravel"), not by technical type. There is no `src/models/` or `src/http/handlers/`.

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/domain/<domain>/` — **Domain layer**: business logic. A domain that grows past one concern splits into **sub-domains** (`identity/{accounts, sessions, passwords, verification}`). Each (sub-)domain's `mod.rs` re-exports its public surface (`pub use`); its `models/`, `actions/` and helpers stay private (`mod`), so other code can only use what it exports and the compiler enforces the boundary. Inside a (sub-)domain:
  - `models/` — one file per model (model, then policy, then factory), e.g. `identity/sessions/models/device.rs`
  - `actions/` — one business operation per file, each a plain async function named after the file and re-exported at the (sub-)domain root, so callers write `identity::sessions::start(…)`, `identity::passwords::reset(…)`. The sub-domain supplies the context, so names drop the prefix (`passwords::reset`, not `reset_password`). Don't wrap actions in empty structs with an `execute` method; use a `#[singleton]` service only when the operation holds its own dependencies (such as a configured API client).
  - `data.rs` — plain structs (DTOs) that actions accept or return; `errors.rs` — the sub-domain's error types
  - add `queries.rs`, `events.rs`, `states/` and so on only when needed; (sub-)domains don't need identical shapes (`passwords` has no models)
  - helpers shared by sibling sub-domains live at the parent, private (`identity/app_links.rs`)
- `src/http/<app>/<feature>/<sub-feature>/` — **Application layer**: thin delivery code mirroring the domain (`http/api/auth/{accounts, sessions, passwords, verification}`). A sub-feature holds its handlers (resource-oriented: `sessions::tokens::store`, `passwords::resets::store`), `requests.rs` (`#[laravel::input]` structs that convert into domain data) and `resources.rs` (explicit JSON shapes; never serialize models directly). Shapes used by several sub-features sit in the feature's `resources.rs` (`auth/resources.rs`: `UserResource`, `MessageResource`). Handlers validate, call domain actions, and present the result.
- `src/http/api/guards.rs` — `ApiTokens` bearer-token guard for `/api` routes. Each sign-in creates a `Device` with a short-lived access token and a single-use, rotating refresh token (reuse signs the device out). Lifetimes come from `src/config/auth.rs` (`ACCESS_TOKEN_TTL`, `REFRESH_TOKEN_TTL`, in minutes).
- Password reset uses the framework's `Passwords<User>` (tokens in cache, 60-minute single-use) with the built-in `ResetPasswordEmail`, but links open `{FRONTEND_URL}/password-reset/{token}?email=…` (the app), not a server page. Resets sign out every device; changing a password signs out every device except the current one. Our devices/tokens are custom, so any new credential change must call `sessions::revoke_other_devices` itself.
- `src/console/<domain>.rs` — **Application layer for the CLI**: thin commands grouped by domain (e.g. `console/identity.rs` holds `auth:prune-expired`) that call domain actions. The schedule lives in `src/console/mod.rs`.
- Policies sit in the model's file (`DevicePolicy` in `identity/sessions/models/device.rs`). Hide other users' records with `Access::deny_as_not_found()` (404), not 403.
- `src/http/middleware/` — Shared HTTP middleware (including `HandleInertiaRequests`).
- `src/support/` — Generic helpers that belong to no domain (create when first needed).
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`). API routes are versioned: everything lives under `/api/v1/…`, one function per area in `routes/api.rs` (`auth` → `/api/v1/auth/…`; new domains add a sibling, e.g. `projects` → `/api/v1/projects`). Auth endpoints use action-style names (`/auth/login`, `/auth/logout`, `/auth/me`, `/auth/refresh`); domain resources use RESTful resource routes. A breaking change goes in a new `/v2` group, not by changing `/v1`.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` on Linux/macOS/CI (filter by name, e.g. `cargo test posts`). On Windows use `./scripts/test.ps1` (same arguments), which runs them in a Linux container; laravel-rust 0.2 can't boot SQLite test databases on Windows. Tests use in-memory SQLite (`src/testing.rs`).
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Where the bundled skills mention `src/models/`, `src/http/handlers/` or `src/actions/`, use the domain and application layout above instead.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
