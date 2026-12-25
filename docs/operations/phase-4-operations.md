# Phase 4 — Transportation, External Payment Tracking & Booking Policy Management

All monetary values are stored and calculated in exact Philippine peso centavos (`i64` in Rust, integer centavos in TypeScript) with zero floating-point arithmetic. ImpaExplore never collects, holds, or independently verifies tourist payments or refunds; all payment and refund tracking reflects external arrangements and guide-reported verification.

## MongoDB Collections (Phase 4 Extensions)

| Collection | Identity & Ownership | Purpose |
| --- | --- | --- |
| `guide_booking_policies` | `_id: guide_id` | Current guide-configured reservation fee requirement, accepted payment methods, payment/cancellation deadlines, balance settlement, refund/rescheduling/transfer/no-show terms, private payment instructions, and validated Messenger link (`https://m.me/...`, `https://messenger.com/...`, `https://facebook.com/...`). |
| `booking_policy_versions` | `_id: "{guide_id}:v{version}"`, unique `(guide_id, version)` | Immutable historical snapshots of every saved policy version. Accepted bookings store a frozen `policy_snapshot` so later edits never silently alter prior agreements. |
| `transportation_options` | `_id: "{guide_id}:{mode}"`, unique `(guide_id, mode)` | Guide-configured availability, fee, capacity, pickup note, designated meeting point, pickup time, instructions, and shared Joiners flag for `4x4`, `van`, `habal_habal`, and `own`. |
| `transportation_arrangements` | `_id: booking_id` | Requested vs. guide-confirmed transportation record per booking (`requested`, `confirmed`, `self_arranged`). Never automatically guaranteed before guide confirmation. |
| `tour_quotations` | `_id: booking_id` | Itemized cost breakdown (`unit_price_cents`, `base_price_cents`, `transportation_fee_cents`, `additional_charges_cents`, `total_price_cents`, `reservation_fee_cents`, `verified_paid_cents`, `remaining_balance_cents`). |
| `external_payments` | generated ID, indexed `(booking_id, created_at)` | Tourist-reported and guide-recorded external payment entries (`reservation_fee` or `balance`) with `awaiting_guide_verification`, `verified`, `declined`, or `disputed` verification status. |
| `payment_status_history` | generated ID, indexed `(booking_id, created_at)` | Audit trail of every `external_payment_status` transition (`unpaid`, `awaiting_guide_verification`, `reservation_paid`, `partially_paid`, `fully_paid`, `disputed`). |
| `cancellation_records` | generated ID, indexed `(booking_id, created_at)` | Initiating party, structured category (`tourist_request`, `guide_cancellation`, `weather`, `insufficient_participants`, `destination_closure`, `other`), frozen policy reference, and cutoff-window check. |
| `refund_resolutions` | `_id: booking_id` | External refund & resolution tracking (`not_applicable`, `resolution_required`, `refund_pending`, `refund_reported_completed`, `refund_disputed`, `rescheduling_agreed`) with guide-reported amount/date and tourist acknowledgment or dispute. |
| `rescheduling_proposals` | generated ID, indexed `(booking_id, created_at)` | Guide-proposed replacement schedule, reason, meeting/transport/itinerary updates, and tourist `accepted` / `rejected` response. Acceptance atomically swaps `guide_availability` locks while preserving `original_date` and `original_time`. |
| `participant_transfers` | generated ID, indexed `(booking_id, created_at)` | Replacement participant requests (enforced against frozen `policy_snapshot.participant_transfer_allowed`) and guide approval/rejection without duplicating seat allocations. |
| `no_show_records` | `_id: booking_id` | Guide-reported attendance record on confirmed tours with explicit non-verification disclaimer and tourist dispute option. |
| `booking_reports` | generated ID, partial unique active report per `(tourist_id, booking_id, category)` | Tourist dispute & complaint submissions for Admin Portal → Reports moderation (`open`, `under_review`, `resolved`, `dismissed`). Moderators can record notes, issue warnings, or unpublish a guide profile — **strictly zero Admin Booking Oversight** (cannot confirm, cancel, or modify bookings). |

## Security & Notification Rules

- **Private payment instructions:** Withheld from public `/api/v1/booking-options/{slug}` responses and unaccepted pending requests; exposed only to the owning guide and to the owning tourist once a booking is accepted (`accepted_awaiting_payment`, `confirmed`, or `cancelled`).
- **Safe Messenger URLs:** Validated on both backend (`form_rules::valid_messenger_url`) and frontend (`safeMessengerUrl`) to allow only `https://` `m.me`, `messenger.com`, and `facebook.com` hosts without embedded credentials.
- **Separate booking & payment state machines:** Tourist payment reports set `external_payment_status = "awaiting_guide_verification"` and never confirm a booking; only guide verification satisfying `verified_paid_cents >= reservation_fee_cents` (after passing guide approval, expiration, departure/calendar, and published catalog checks inside a MongoDB transaction) transitions `accepted_awaiting_payment` → `confirmed`.
- **Resend & in-app notifications:** Queued post-commit for payment instructions, payment reports, verifications, disputes, approaching deadlines (`bookings:work`), cancellations, refund resolutions, rescheduling proposals/responses, participant transfers, transportation updates, and no-show records (tourist and assigned guide only; never routine admin spam).

## Modified & Added Files (Phase 4)

- **Backend Services:**
  - `backend/src/services/booking_operations.rs` — Guide booking/payment policies & immutable versioned snapshots, transportation configuration & booking confirmation, itemized centavo quotations, external payment reporting & verification, structured cancellations, external refund resolutions, Exclusive rescheduling proposals & atomic calendar-lock swaps, participant transfers, guide-reported no-shows, and approaching payment-deadline reminders.
  - `backend/src/services/reports.rs` — Tourist complaint/dispute reports and Admin Portal → Reports moderation without Admin Booking Oversight.
  - `backend/src/services/bookings.rs` — Integrated Phase 4 policy, transportation, and quotation snapshots into booking creation, enrichment, cancellation, and `bookings:work`.
  - `backend/src/services/notifications.rs` — Extended `BookingNoticeKind` for Phase 4 Resend + in-app notification events.
- **Backend HTTP Handlers & Routes:**
  - `backend/src/http/handlers/booking_operations.rs`, `backend/src/http/handlers/reports.rs`, `backend/src/http/handlers/mod.rs`, `backend/src/services/mod.rs`, `backend/src/routes/web.rs` (with `Throttle` rate limiting).
- **Backend Tests:**
  - `backend/tests/phase4_operations.rs` — End-to-end transactional integration & unit tests covering policy versioning, Messenger URL validation, transportation capacity/fees/confirmation, external payment lifecycle (`unpaid` → `awaiting_guide_verification` → `disputed` → `reservation_paid` & `confirmed`), cross-guide isolation, participant transfers, rescheduling lock swaps, no-show disputes, weather cancellation & refund acknowledgment, and duplicate-guarded complaint moderation.
  - `backend/tests/booking_security.rs` — Unauthorized guest access checks on Phase 4 endpoints.
- **Frontend:**
  - `frontend/src/lib/bookingData.ts` & `frontend/src/lib/bookingData.test.ts` — Public policy/transportation parsing and exact integer-centavo cost breakdown calculator.
  - `frontend/src/pages/BookingPage.tsx` — Transportation selection, itemized PHP cost breakdown, and versioned booking/payment/cancellation/refund/transfer/no-show policy review.
  - `frontend/src/workspaces/booking/GuidePolicyAndTransportSetup.tsx` & `GuideTourSetup.tsx` — Editable policies, Messenger link, and transportation options under **Guide Workspace → My Profile → Destinations & Services** (zero extra sidebar pages).
  - `frontend/src/workspaces/booking/BookingCard.tsx`, `BookingOperationsModal.tsx`, `BookingsWorkspace.tsx`, `shared.ts`, `shared.test.ts` — Separate booking & external payment badges, safe Messenger links, itemized breakdown, payment reporting/verification, transportation confirmation, structured cancellations, refund tracking, rescheduling, participant transfers, no-shows, and dispute reporting.
  - `frontend/src/workspaces/AdminReports.tsx` & `Workspaces.tsx` — **Admin Portal → Reports** moderation view without booking-modification controls.

## Actual Test Results (2026-12-08)

- **Backend (`cargo test -- --include-ignored --test-threads=1` against MongoDB 8.0.38 replica set `impaexplore-rs`):**
  - 16/16 library unit tests passed (including MongoDB-backed Resend webhook and Turnstile token-reuse tests).
  - `phase4_operations`: 2/2 passed (monetary/status derivation + full transactional Phase 4 workflow).
  - `booking_integration`: 1/1 passed (concurrent Joiners seat capacity, competing Exclusive acceptance, cancellation, rescheduling).
  - `booking_rules`: 4/4 passed.
  - `booking_security`, `form_security`, `marketplace_security`, `email_verification`, `api`, `welcome`: all passed (31 total tests passing, 0 failed).
  - `cargo fmt --check`: clean.
- **Frontend:**
  - `npx tsc --noEmit`: clean (0 errors).
  - `npm test` (`vitest run`): 14/14 tests across 5 test files passed.
  - `npm run build`: succeeded (`dist/` + PWA service worker generated).

## Configuration & Unresolved Limitations

- Requires a running MongoDB replica set (`MONGODB_URI` with `replicaSet=impaexplore-rs`) for multi-document transactions, plus `notifications:work` (Resend delivery) and `bookings:work` (expirations and 6-hour payment deadline reminders), both wired into `backend/package.json` (`npm run dev`).
- `cargo clippy` component is not installed on the local Rust toolchain (`stable-aarch64-apple-darwin`).
- Interactive browser E2E testing across Turnstile-protected login/signup and visual contrast checks remains available for manual QA against the running dev servers.
