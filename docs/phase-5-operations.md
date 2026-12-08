# Phase 5 — Notifications, Reviews & Tour Operations

Phase 5 completes transactional Resend + in-app notification tracking, verified tour completion, completed-booking client reviews & public rating calculations, destination safety advisories & guide operational issue reporting, and extended content/complaint moderation without Admin Booking Oversight.

## MongoDB Collections (Phase 5 Extensions)

| Collection | Identity & Indexes | Purpose |
| --- | --- | --- |
| `notifications` & `notification_webhook_events` | `_id: idempotent_key`, `(user_id, read_at, created_at)` | Durable Resend email outbox + in-app notification records with unread counts, read/unread toggles, mark-all-as-read, exponential retry backoff, and verified Svix/Resend webhook event deduplication. |
| `tour_completions` | `_id: booking_id` | Immutable completion record created when an assigned guide marks an eligible past `confirmed` tour (or Joiners departure) as `completed`. Required before a tourist can submit a review. |
| `reviews` | `_id: review_id`, unique `booking_id`, `(guide_id, status, created_at)` | Authentic 1–5 star ratings and written feedback submitted exclusively by the owning tourist of a `completed` booking. Prevents duplicate reviews, guide self-reviews, and unauthorized edits; bounded by a configurable edit window (`REVIEW_EDIT_DAYS`, default 14 days, max 3 edits). |
| `review_reports` | `_id: report_id`, unique `(reporter_id, review_id)` | Deduplicated reports of abusive or policy-violating public reviews, linked directly into `booking_reports` for Admin moderation. |
| `destination_restrictions` | `_id: restriction_id`, `(destination_slug, active, created_at)` | Administrator-published verified safety advisories, activity/access restrictions, temporary destination closures, and verified emergency contact notes. Active restrictions and closures automatically queue `SafetyAlert` notifications to tourists and guides with upcoming bookings. |
| `operational_reports` | `_id: issue_id`, `(guide_id, created_at)` | Guide-reported operational issues (`trail_hazard`, `weather_disruption`, `transport_breakdown`, `access_restriction`, `other`) on owned bookings or Joiners departures, with optional fan-out notifications to affected tourists while preserving booking and itinerary histories. |
| `booking_reports` (extended) | `_id: report_id`, partial unique open report per `(tourist_id, target_key, category)` | Supports both booking-linked complaints and content/profile complaints (`misleading_guide_info`, `inappropriate_review`, `inappropriate_photograph`, `unsafe_tour_experience`, `guide_no_show`, `external_payment_dispute`, `cancellation_or_refund_complaint`) with `resolution_history` and target-scoped moderation (`review_hidden`, `review_restored`, `photo_removed`, `guide_unpublished`, `warning_issued`, `note_recorded`). **Zero Admin Booking Oversight.** |
| `audit_logs` | generated ID | Records every tour completion, review submission/edit, safety restriction, operational report, and moderation decision. |

## Modified & Added Files (Phase 5)

- **Backend Services & Handlers:**
  - `backend/src/services/notifications.rs` & `backend/src/http/handlers/notifications.rs` — Added `Completed` and `SafetyAlert` notice kinds, upgraded responsive branded HTML email template with accessible CTA button and independent-platform footer, `unread_count_for_user`, and `mark_all_read` (`POST /api/v1/notifications/read-all`).
  - `backend/src/http/handlers/guide_applications.rs` — Added Resend + in-app notifications on guide application submission and approval/rejection.
  - `backend/src/services/bookings.rs` & `backend/src/http/handlers/bookings.rs` — Added `BookingStatus::Completed` & `BookingAction::Complete`, schedule & no-show eligibility validation, `tour_completions` persistence, and automatic completion of confirmed Joiners bookings when a departure is completed.
  - `backend/src/services/reviews.rs` & `backend/src/http/handlers/reviews.rs` — Verified completed-booking review creation, bounded editing, public guide rating summary calculation (`average_rating`, `review_count`), and review reporting.
  - `backend/src/services/safety.rs` & `backend/src/http/handlers/safety.rs` — Verified destination safety advisories/restrictions/closures and guide operational issue reporting with tourist notifications.
  - `backend/src/services/reports.rs` & `backend/src/http/handlers/reports.rs` — Extended complaint categories, content/profile target reporting, `resolution_history` tracking, and review/photo/profile moderation actions without booking modification.
  - `backend/src/services/public_catalog.rs`, `backend/src/http/handlers/public_catalog.rs`, `backend/src/routes/web.rs`.
- **Backend Tests:**
  - `backend/tests/phase5_operations.rs` — End-to-end transactional tests covering premature completion blocking, cross-guide/tourist completion authorization, duplicate completion prevention, unread count & mark-all-read scoping, review eligibility & duplicate prevention, rating recalculation, edit-window enforcement, review reporting & admin hiding without altering booking state, Joiners departure completion -> review flow, destination closure/reopen & public advisories, and guide operational issue isolation.
  - `backend/tests/booking_security.rs` — Guest unauthorized checks across Phase 5 endpoints.
- **Frontend:**
  - `frontend/src/workspaces/NotificationsFeed.tsx` & `Workspaces.tsx` — Header bell icon with live unread badge, mark-all-as-read, read/unread toggles, deep links, and integrated notification feeds on Tourist and Guide Dashboards.
  - `frontend/src/workspaces/TouristReviewsWorkspace.tsx` — **Tourist Workspace → My Reviews** with accessible 1–5 SVG star radio group, eligible completed-booking selector, and review editing.
  - `frontend/src/components/VerifiedReviews.tsx` — Public guide profile **Client experiences** section showing calculated average star rating, verified review count, reviewer first name, experience title, date, and **Report review** modal.
  - `frontend/src/components/DestinationAdvisories.tsx`, `frontend/src/workspaces/AdminDestinationSafety.tsx`, `frontend/src/pages/MarketplacePage.tsx`, `frontend/src/routes/Routes.tsx` — Public destination visitor notices, Admin destination safety/closure publisher, and signed-in listing/photo reporting.
  - `frontend/src/workspaces/AdminReports.tsx`, `BookingCard.tsx`, `BookingOperationsModal.tsx`, `BookingsWorkspace.tsx`, `shared.ts` — Guide tour completion action, operational issue modal, review status/links on completed bookings, and extended Admin Reports moderation with resolution history.

## Actual Verification Results (2026-12-08)

- **Backend (`cargo test -- --include-ignored --test-threads=1` on MongoDB 8.0.38 replica set `impaexplore-rs`):**
  - **32/32 tests passed, 0 failed** (16 library unit tests including MongoDB-backed Resend webhook & Turnstile reuse tests, `phase5_operations`, `phase4_operations`, `booking_integration`, `booking_rules`, `booking_security`, `form_security`, `marketplace_security`, `email_verification`, `api`, `welcome`).
  - `cargo fmt`: clean, 0 compiler warnings.
- **Frontend:**
  - `npx tsc --noEmit`: clean (0 errors).
  - `npm test` (`vitest run`): **14/14 tests passed** across 5 test files.
  - `npm run build`: succeeded (`dist/` + PWA Workbox precache generated).

## Unresolved Notes

- `cargo clippy` component is not installed on the local `stable-aarch64-apple-darwin` toolchain.
- Keep `notifications:work` and `bookings:work` running (configured under `npm run dev` in `backend/package.json`) so queued Resend emails and booking expirations/reminders execute continuously.
