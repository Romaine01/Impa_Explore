# Phase 0: Laravel Rust and MongoDB feasibility

Status: **driver spike and MongoDB-backed auth/session/cache HTTP path passed; booking and production readiness unverified** (4 December 2026).

The official [Laravel Rust installation guide](https://laravel.com/rust/docs/installation) requires Rust 1.99 or later and its new Laravel CLI. Rust 1.100.1 and Laravel CLI 0.5.0 were installed on the development machine. The CLI generated `backend/` using `laravel new backend --rust`. If an older Laravel Installer takes precedence on `PATH`, use `$HOME/.laravel/bin/laravel` for this backend.

The guide's default generated application uses PostgreSQL. The app now registers MongoDB-backed account, session, and cache providers; notifications use the synchronous queue connection. Generated SQL configuration and migrations remain in the scaffold, but marketplace routes do not rely on them. The [official MongoDB Rust driver](https://www.mongodb.com/docs/drivers/rust/current/) is pinned at 3.10.2 in `backend/Cargo.toml`; MongoDB support in Laravel Rust's native ORM has not been established. Do not run SQL migrations or use a PostgreSQL fallback as proof of this project's backend.

## Verified result

`cargo check --bin mongo_spike` compiled Laravel Rust 0.2.0 and MongoDB driver 3.10.2 together with Rust 1.100.1. A local MongoDB Community 8.0.38 replica set ran on `127.0.0.1:27027`. `cargo run --bin mongo_spike` passed ping, create/read/update/delete, unique index enforcement, a two-document transaction, and two concurrent attempts to reserve the last seat (exactly one succeeded). The spike creates and drops an isolated test database. This proves driver compatibility in the same Cargo project; it does **not** prove the generated framework subsystems use MongoDB.

The generated server started with `cargo run --bin backend`, and `GET http://127.0.0.1:8000/up` returned `200 OK`. This health route does not exercise the generated SQL based account or queue paths.

`GET /api/v1/destinations` uses a pooled MongoDB Rust driver client to list only published, open destination summaries. Against the local replica set it returned `200 OK` with `{"data":[]}` because no verified destinations have been entered. Other public catalog endpoints use the same driver.

An isolated `impaexplore_auth_test` database was used with the running Laravel Rust server. A synthetic Tourist account registered and logged in through MongoDB; the session persisted across requests and was invalidated by logout. Guest access to `/api/v1/auth/me` returned 401 with a JSON Accept header. A Tourist session was denied Admin login and workspace access with 403. After the verification gate was added, an unverified login redirected to `/verify-email` and the Tourist workspace endpoint returned 403. Password-reset request and verification-resend endpoints responded successfully with the local log mailer, but following their emailed links, Resend delivery, and expired-token behavior have not yet been verified.

## Required spike before booking implementation

1. Convert the auth and booking flows into repeatable isolated integration tests, including signed verification/reset links, expired tokens, transaction rollback, retries, and idempotency.
2. Implement and test booking hold expiration, capacity conflicts, and connection failure/recovery before accepting reservations.
3. Verify Resend delivery with a configured account and domain; test operational queue behavior or replace the synchronous queue when background delivery is required.
4. Pin the tested toolchain and confirm backup and restore strategy. Only then mark Phase 0 complete.

No MongoDB URI, credentials, or invented test result should be committed.
