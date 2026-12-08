# Phase 3 booking model

All schedule dates are Philippine local calendar dates (`YYYY-MM-DD`); event timestamps and deadlines are UTC BSON dates. Booking writes use MongoDB replica-set transactions. No external payment is processed by ImpaExplore.

## Collections

| Collection | Identity and ownership | Purpose |
| --- | --- | --- |
| `tour_offers` | unique guide ID + experience slug | Guide-defined exclusive package price, capacity, reservation fee, cancellation policy, itinerary version, and publication state. |
| `tour_departures` | generated ID, guide ID, offer ID | Joiners schedule, local start time, minimum and maximum seats, cutoff, price per person, status, held and confirmed seat counters. |
| `tourist_bookings` | generated ID; unique tourist + idempotency key | Immutable accepted offer, policy and itinerary snapshots; current booking and payment states; participant count and preferences. |
| `seat_holds` | booking ID | Temporary Joiners reservation with UTC expiry. Held seats count toward capacity until converted, cancelled, or expired. |
| `guide_availability` | unique guide ID + local date | A blocked date or one scheduled tour (exclusive booking or Joiners departure). Multiple bookings on one departure share its tour record. |
| `booking_status_history` | generated ID | Actor, old/new state, reason, UTC timestamp. |
| `departure_schedule_history` | generated ID | Previous and new Joiners departure schedule, reason, and timestamp. |
| `notifications`, `audit_logs` | existing collections | Tourist and assigned-guide events only; delivery is independent of booking state. |

The unique guide/date record prevents both simultaneous confirmed tours and collisions between a manual block, an exclusive acceptance, and an open Joiners departure. Multi-day itineraries claim every affected date. Transactions update departure counters, holds, bookings, locks and history together. Duplicate booking requests reuse the original response through the tourist-scoped idempotency key.

## States

Bookings: `pending` → `accepted_awaiting_payment` → `confirmed`; `pending` may also become `confirmed` when no fee is required. `pending` and `accepted_awaiting_payment` may become `declined`, `cancelled`, or `expired` under the applicable actor and deadline rules. `confirmed` may become `cancelled` under the frozen cancellation policy. Payment status is independently `not_required`, `awaiting_verification`, or `verified`.

Departures: `draft` → `open` → `full`/`closed` → `completed`; an open or full departure may be cancelled or rescheduled by its guide. Opening claims all dates. A departure can return from `full` to `open` when a seat is released. Cancelled departures release their date locks and active bookings and generate notifications. Rescheduling is a recorded schedule change with a new date and cutoff; participant bookings retain their accepted policy and itinerary version.

Pending requests and holds expire after the configured interval; accepted requests awaiting external payment verification expire separately. The `bookings:work` process performs expiration and seat release in transactions. Keep this process running so stale holds do not delay availability.

Both pending and payment deadlines stop at the tour start, even when configured intervals are longer. Moving a departure earlier also shortens active booking and seat-hold deadlines. Public booking options hide departures once their cutoff passes. Published itinerary tour types govern the offer shown to tourists and are checked again when guides create departures or tourists request and guides accept bookings.

An open Joiners departure records its itinerary slug, version, and locked Philippine dates. If the guide later changes that itinerary or the offer points to another itinerary, the old departure is removed from public booking choices and rejects new seat requests. Already submitted bookings retain their itinerary and policy snapshots; the guide can resolve the old departure and create a new schedule.

## Verification gate

Phase 1 authentication and role workspaces exist; Phase 2 public listings and itineraries exist but currently contain no verified live tour inventory. The local MongoDB server reports replica set `impaexplore-rs`; isolated integration tests exercised approved guide and published experience fixtures, concurrent Joiners capacity, competing Exclusive acceptance, cancellation, rescheduling, and expiration. Test fixtures are dropped after success. Never create visitor-facing guide, destination or price records as sample production data.

## Verification results (2026-12-08)

Environment: MongoDB Community 8.0.38, single-node replica set `impaexplore-rs` on 127.0.0.1:27027 (data in /tmp, test database `impaexplore_test`).

- `cargo test -- --include-ignored --test-threads=1`: all pass. This covers 16 unit tests (including the Mongo-backed Resend webhook and Turnstile tests), `booking_integration` (concurrent Joiners seats never exceed capacity, release on cancel, competing Exclusive acceptance, same-day and cross-day reschedule), `booking_rules` (4), `booking_security` (1) and the earlier suites.
- Defect found and fixed: a same-day Joiners time change was rejected with 409 although the date locks were unchanged. It is now allowed when the time or cutoff changes, and rejected only when nothing changes.
- Test compile error fixed in `tests/booking_integration.rs` (moved `departure_day`).
- Frontend: `tsc --noEmit` clean, 12 vitest tests pass, `npm run build` passes.
- Not run: `cargo clippy` (component not installed); browser end-to-end test (no live guide or published experience inventory); Resend delivery with live credentials.

## Frontend layout

`frontend/src/` is split into `routes/`, `pages/`, `components/`, `workspaces/` and `lib/` (validation, auth, booking helpers and their tests).

## UI notes

Shared `btn-primary`, `btn-secondary` and `step-dot` classes in `styles.css` give booking controls press feedback, property-specific transitions and reduced-motion support. The progress bar is a labelled `progressbar`. daisyUI 5 requires Tailwind 4 and the project uses Tailwind 3.4, so it was not adopted; migrating would restyle Phase 2.5.

## Modified and added files (Phase 3)

- Backend: `src/services/bookings.rs`, `src/http/handlers/bookings.rs`, `src/console/booking_worker.rs` (`bookings:work`), route and module registration in `src/routes/api.rs`, `src/routes/mod.rs`, `src/services/mod.rs`, `src/http/handlers/mod.rs`, `src/console/mod.rs`.
- Backend tests: `tests/booking_integration.rs`, `tests/booking_rules.rs`, `tests/booking_security.rs`.
- Frontend: `pages/BookingPage.tsx`, `workspaces/BookingWorkspaces.tsx` (tourist My Bookings, guide Bookings, availability calendar, tour setup), `components/booking/ItineraryPreview.tsx`, `lib/bookingData.ts`, `lib/bookingSubmission.ts` and their tests, `styles.css`. The rest of `frontend/src` was only moved into folders and its imports updated.

## Unresolved and deferred

- Browser end-to-end testing is deferred to the final phase by decision. It needs a throwaway guide, experience and offer, plus a way through Turnstile at login.
- `cargo clippy` has not been run (component not installed).
- Resend delivery has only been tested with mocks.
- `BookingPage.tsx` and `BookingWorkspaces.tsx` still contain long one-line JSX; further component splitting is recommended.
- The local MongoDB replica set must be started manually (`mongod --replSet impaexplore-rs --port 27027`, then `rs.initiate`); `bookings:work` must run for expirations.

## Dependencies for Phase 4

- Admin Booking Oversight (explicitly excluded here) can read `tourist_bookings`, `booking_status_history` and `audit_logs`.
- Payment verification, refunds and rescheduling workflows build on the separate `payment_status` field, the frozen policy snapshots and `departure_schedule_history`.
- Production deployment needs a MongoDB replica set (transactions), the worker process, and live Resend credentials.
