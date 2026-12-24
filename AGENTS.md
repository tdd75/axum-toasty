# Repository Guidelines

## Project Structure & Module Organization
`axum-toasty` is a Rust 2024 package. The HTTP app and reusable runtime code live in `src/`. Runtime code is organized by function first, with module-specific implementation files underneath:

- `src/api/`: Axum handlers, route resources, WebSocket handlers, and runbook HTTP adapters.
- `src/dto/`: request/response DTOs and API-facing data shapes.
- `src/model/`: Toasty models.
- `src/repository/`: Toasty persistence access.
- `src/service/`: reusable domain behavior shared across use cases.
- `src/task/`: background task handlers.
- `src/use_case/`: application workflows grouped by module, for example `src/use_case/user/create_user_use_case.rs`.
- `src/constant/`: app constants.
- `src/util/`: reusable stateless helpers such as CORS matching, JWT, password, SMTP, and URL utilities.

Core infrastructure lives in `src/core/`:

- `src/core/api/`: router and OpenAPI setup.
- `src/core/async/`: background task types, handlers, cron scheduling, worker runtime, and broker messaging.
- `src/core/broadcast/`: WebSocket connection registry, broadcasting, and broker forwarding.
- `src/core/caching/`: shared runtime cache adapters.
- `src/core/db/`: connection, unit of work, pagination, and ordering. Toasty migration artifacts live under root-level `toasty/`.
- `src/core/layer/`: Axum/Tower middleware such as auth, CORS, lang, trace, and transaction layers.
- `src/core/runbook/`: runbook registry, shared runbook types, and operational runbook implementations.

Runtime configuration lives in `src/config/`. Keep this area limited to stable configuration, app bootstrap, settings, shutdown, telemetry, and binary entry points under `src/config/bin/`; business workflows should live in `src/use_case/`, `src/service/`, `src/repository/`, `src/task/`, or `src/core/` as appropriate. Binaries are declared in `Cargo.toml`: the app binary is `axum-toasty`, with the additional `runbook` and `toasty` binaries under `src/config/bin/`. Background workers run inside the main HTTP server process. Integration tests live under `tests/`, with API behavior in `tests/api/` and focused core/config tests under `tests/core/` and `tests/config/`. Benchmarks are kept in `benchmark/`.

Always group `src/use_case/` workflows by domain, even when a domain currently contains only one use case. For `api`, `dto`, `model`, `repository`, `service`, `task`, and other areas, keep files directly under their functional parent by default. Create a nested domain module only when it contains enough closely related files that the module provides a clear, useful boundary; having two files alone is not sufficient reason. Mirror the source layout under `tests/` when practical.

## Build, Test, and Development Commands
Use the `Makefile` as the primary entry point:

- `make setup`: install `pre-commit` and `cargo-llvm-cov`.
- `make dev`: run the HTTP app with debug logging.
- `make prod`: run the HTTP app in release mode with production-oriented logging.
- `make test`: run all `axum-toasty` tests.
- `make test-cov` or `make test-cov-report`: generate coverage summaries or HTML reports.
- `make lint`: format all crates and fail on any Clippy warning.
- `make db-generate [name=<migration_name>]`: generate a new Toasty migration from model changes.
- `make db-migrate`, `make db-reset`, `make db-seed`: apply migrations, reset the database, or seed data.
- `make docker-dev`: start local dependencies from `docker-compose.yml`.
- `make docker-prod`: start the production compose stack.
- `make benchmark`: run the k6 benchmark script.

## Coding Style & Naming Conventions
Follow standard Rust style: 4-space indentation, `snake_case` for files/modules/functions, and `PascalCase` for structs/enums/traits. Keep the existing suffix-based naming scheme:

- `*_api.rs`: Axum handlers, route registration, request extraction, and response mapping.
- `*_dto.rs`: request/response DTOs and API-facing data shapes.
- `*_use_case.rs`: application workflow and transaction boundaries. Every HTTP endpoint must have a corresponding use case entry point; handlers should call the use case rather than orchestrating behavior directly.
- `*_service.rs`: reusable domain behavior only. Put logic here when it can reasonably be shared by multiple use cases; do not use services as endpoint-specific orchestration layers.
- `*_repository.rs`: Toasty persistence access.
- `*_task.rs`: background task handlers.

Prefer keeping handlers thin. Route functions should parse inputs, call use cases, and map errors/responses. Keep database-specific logic in repositories and transaction-aware or endpoint-specific orchestration in use cases. Use `anyhow` where existing code uses it for internal errors, and keep user/API error surfaces explicit at the API boundary.

Within each `*_use_case.rs` file, always place the public `execute` entry point before helper functions so the main workflow is visible first.

Within each `*_api.rs` resource, keep core CRUD handlers first in a consistent order: search, create, read, update, delete. Place non-CRUD endpoints for the same resource after that CRUD block, such as upload, import, export, or other custom actions.

When a function accepts a `Context` parameter alongside other arguments, always put `context` first in the parameter list.

All user-facing strings (API errors, success messages, task progress messages, assistant responses, etc.) must be localized through i18n keys in locale files. Do not hardcode user-visible text directly in Rust source files.

Toasty models are maintained by hand in `src/model/`. Keep them flat by default and introduce a nested module only for a sufficiently large, cohesive model group with a meaningful boundary. Run `make lint` before opening a PR; formatting is enforced through `cargo fmt`, `cargo clippy`, and the local pre-commit hook.

After updating code, review `README.md` and update it when module layout, setup, commands, configuration, API behavior, or documented usage changed.

## Long-Running Tasks With Progress
Follow the file export (`src/use_case/file/export_file_use_case.rs`, `src/task/file_task.rs`) when an endpoint starts work the client should watch:

1. The use case creates a `task_id` (UUID), publishes a `TaskType` variant carrying `task_id`, `user_id` and `locale` to `MessageType::Tasks`, and returns `202` with the `task_id`.
2. `ConcreteTaskHandler` builds a `ProgressReporter` (`src/core/async/progress.rs`) and calls the task in `src/task/`.
3. The task calls `reporter.report(percent, message)` while working, then `complete(message, result)` or `fail(message)`. Messages are i18n keys rendered with the task's `locale`.
4. The client subscribes to `/ws/v1/task/{task_id}/`; the latest state is cached in Redis, so subscribing after the task finished still returns its result.

Test the task directly with a recording `MessageProducer` and `ProgressReporter::new(&producer, None, ...)`, as in `tests/task/test_file_task.rs`.

## Testing Guidelines
Every completed feature or behavior change should include tests in the same change. All tests must be placed under the external `tests/` directory; do not write inline unit tests (`#[cfg(test)] mod tests { ... }`) within `src/`. Mirror the source module path when practical, for example `src/core/broadcast/websocket.rs` should be covered by `tests/core/broadcast/test_websocket.rs`, and `src/util/auth/password.rs` by `tests/util/auth/test_password.rs`. Prefer API-level integration tests under `tests/api/` with filenames like `test_user_api.rs` or `test_auth_api.rs`. Add focused core/config/util tests only for genuinely reusable or business-critical behavior that is not well covered through the API. Avoid broad tests for use cases, services, repositories, or tasks when an API test exercises the same behavior more clearly. Async tests use `#[tokio::test]`, and reusable bootstrapping belongs in `tests/setup/`.

Keep test cases concise and focused on basic happy-path behavior unless the change specifically requires edge-case or failure coverage. Avoid overbuilding tests for low-risk behavior.

After finishing code changes, run `make test-cov` when feasible and report the resulting coverage. Prefer meaningful API/core coverage over adding narrow internal tests purely to raise a percentage.

Default to lightweight SQLite-backed tests when possible. Use Postgres-specific coverage only when the behavior depends on Postgres, migrations, or SQL dialect details. For schema changes, add or update migration tests and run `make test`. For API behavior changes, prefer request/response tests in `tests/api/` and include WebSocket coverage when the route is real-time.

Coverage intentionally excludes entry points, migration code, and broker-heavy infrastructure in `Makefile` via `COV_IGNORE`. Do not remove those exclusions unless you are also making those areas testable without external services.

## Commit & Pull Request Guidelines
Git history is minimal, so keep commit messages short, imperative, and descriptive, for example `add refresh token cleanup test`. PRs should include a brief summary, the commands you ran (`make lint`, `make test`, etc.), and notes for any migration, env, or broker-related changes. Link related issues when applicable and include request/response examples when API behavior changes.

## Security & Configuration Tips
Start from `.env.example` and keep secrets out of version control. Use `make docker-dev` to provision the default local PostgreSQL and Redis services. Redis is the only supported message broker. The `Makefile` loads `.env` automatically when present. Keep JWT, SMTP, database, broker, and third-party credentials out of commits and logs.

Toasty migration files should be deterministic and named for the schema behavior they introduce when a custom name is useful. The project-local `toasty` binary reads `Toasty.toml`; use `make db-generate` or `make db-generate name=<migration_name>`, review generated SQL under `toasty/migrations/`, then run `make db-migrate`.
