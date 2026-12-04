# Phase 0: Laravel Rust and MongoDB feasibility

Status: **driver spike passed; framework integration and production readiness unverified** (4 December 2026).

The official [Laravel Rust installation guide](https://laravel.com/rust/docs/installation) requires Rust 1.99 or later and its new Laravel CLI. Rust 1.100.1 and Laravel CLI 0.5.0 were installed on this machine. The CLI generated `backend/` using `laravel new backend --rust`. The old Laravel Installer 5.24.7 remains first on `PATH`, so use `/Users/yanreyestrada/.laravel/bin/laravel` for this backend.

The guide's default generated application uses PostgreSQL. The generated application still has SQL based authentication, sessions, cache, queue, migrations, and user model. The [official MongoDB Rust driver](https://www.mongodb.com/docs/drivers/rust/current/) is now pinned at 3.10.2 in `backend/Cargo.toml`; MongoDB support in Laravel Rust's native ORM has not been established. Do not run SQL migrations or use a PostgreSQL fallback as proof of this project's backend.

## Verified result

`cargo check --bin mongo_spike` compiled Laravel Rust 0.2.0 and MongoDB driver 3.10.2 together with Rust 1.100.1. A local MongoDB Community 8.0.38 replica set ran on `127.0.0.1:27027`. `cargo run --bin mongo_spike` passed ping, create/read/update/delete, unique index enforcement, a two-document transaction, and two concurrent attempts to reserve the last seat (exactly one succeeded). The spike creates and drops an isolated test database. This proves driver compatibility in the same Cargo project; it does **not** prove the generated framework subsystems use MongoDB.

The generated server started with `cargo run --bin backend`, and `GET http://127.0.0.1:8000/up` returned `200 OK`. This health route does not exercise the generated SQL based account or queue paths.

`GET /api/v1/destinations` now uses a pooled MongoDB Rust driver client to list only published, open destination summaries. Against the local replica set it returned `200 OK` with `{"data":[]}` because no verified destinations have been entered. The frontend consumes this endpoint and shows an empty state. This verifies an HTTP-to-MongoDB path inside the generated Laravel Rust app, while leaving its SQL based subsystems unresolved.

## Required spike before booking implementation

1. Replace or explicitly reimplement generated SQL based authentication, session, cache, and queue storage with MongoDB compatible facilities; document the tested approach.
2. Expand the focused catalog repository and test connection failure/recovery and expired-hold reconciliation.
3. Convert the spike into isolated integration tests, including transaction rollback and retry/idempotency behavior.
4. Pin the tested toolchain and confirm backup and restore strategy. Only then mark Phase 0 complete.

No MongoDB URI, credentials, or invented test result should be committed.
