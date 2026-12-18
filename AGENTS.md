# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/accounts/` — **Accounts domain**: `User` model + factory, login/logout (`sessions.rs`), one-time password-setup links (`invitation.rs` model, `invitations.rs` handlers), the change-password page (`passwords.rs`), the `user:create` / `user:invite` commands (`commands.rs`, they print a link instead of asking for a password), and its `routes()`. There is no public registration.
- `src/qr_codes/` — **QR code domain**: `QrCode` model + policy + factory, PNG rendering (`render.rs`), handlers in `handlers/` (profile, create/store/destroy, image, download), and its `routes()`.
- `src/telegram/` — **Telegram bot domain**: Bot API client (`api.rs`, always `redact_url` because the token is in the URL path), update handling (`bot.rs`), the long-polling `telegram:poll` command (`poll.rs`), one-time link codes (`link_token.rs`), and the Connect/Disconnect handlers (`links.rs`). It depends on `accounts` and `qr_codes`; neither depends on it. Tests fake the API with `client::fake()`.
- `src/routes/` — Route definitions (`web.rs` composes each domain's `routes()` and defines `home`, the page users land on after login; `api.rs`, `channels.rs`).
- `src/http/middleware/` — Shared application middleware (including `HandleInertiaRequests`).
- `src/config/` — Application configuration structs.
- `src/console/` — The schedule and app-wide console commands (domain commands live in their domain folder).
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations for every domain (the `migrations!` macro doesn't scan subfolders).
- `resources/js/pages/` — Inertia React page components, one folder per domain (`Accounts/`, `QrCodes/`); shared types in `resources/js/types/`.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Organize code by domain, not by kind: a feature's model, policy, factory, handlers, commands and routes live in its domain folder (`src/<domain>/`), which overrides the skills' `src/models/` and `src/http/handlers/` locations. Dependencies point one way: `qr_codes` may use `accounts`, `telegram` may use both, but `accounts` must never import another domain (redirect to `crate::routes::web::home` instead). Add a new domain as a new folder with its own `routes()` wired up in `src/routes/web.rs`.
- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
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
