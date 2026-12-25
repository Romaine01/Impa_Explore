# Phase 7.1B — Authenticated functional QA

**Run date:** 2026-12-16 (Asia/Manila)  
**Revision:** `f8487869827b6b4a6cb59c8e8d46da028cafb506` with pre-existing uncommitted changes; `git status --short` recorded before this continuation.  
**Decision:** **NO-GO for private beta**. This is a partial functional verification, not a production security or provider audit.

## Safety and test setup

- Before mutations, `hello` confirmed writable PRIMARY `impaexplore-rs` at `127.0.0.1:27028` and selected database `impaexplore_qa`. The Python API harness and each manual Mongo inspection repeated this gate. QA frontend `127.0.0.1:5184` proxied `/api` to QA backend `127.0.0.1:8001`; the backend process was launched with the loopback replica URI and QA database. No Atlas or port 8000 endpoint was used for the tests below.
- Disposable accounts represented Tourist (including the user-provided test email), approved Guide, pending applicant, suspended Guide, unverified Tourist, and Admin. The pending applicant was seeded as Tourist with a pending application, matching the real role transition. The password was kept in a private `/private/tmp` file, outside the repository.
- A loopback Siteverify and breached-password API mock on port 8002 supplied controlled responses. The backend still used its normal verification and token replay code. `RESEND_AUTO_DELIVER=false`; queued notifications are not proof of email delivery. A local signed verification URL was generated with an explicitly invoked QA helper, opened in the headed browser, and the user's `email_verified_at` became non-null. This validates the verification route, not delivery of the link.
- All synthetic destination, tour, Joiners departure, booking, and application records remained in the disposable QA database. No production data was accessed.

## Executed tests

| ID | Module and steps | Expected | Actual and evidence | Status / severity |
| --- | --- | --- | --- | --- |
| P71B-AUTH-01 | Register QA Tourist in headed browser, verify signed local link, log in | Verified Tourist reaches workspace | Registration led to verification page; opening signed link set `email_verified_at` and reached `/tourist/dashboard` | Pass / none |
| P71B-AUTH-02 | Login six synthetic roles via API; read all three workspaces | Only correct verified role can enter; suspended login denied | Tourist 200/403/403, Guide 403/200/403, pending applicant 200/403/403, Admin 403/403/200, unverified 403/403/403; suspended login 422 | Pass / none; `qa-auth-api-smoke.py` output |
| P71B-AUTH-03 | Wrong password; duplicate registration; forgot-password request | Reject first two, accept recovery without disclosing account | 422, 422, 200 respectively; `notifications` collection contains queued records | Pass locally / none; provider delivery untested |
| P71B-AUTH-04 | Logout and read `/api/v1/auth/me` for each signed-in role | Session revoked | Logout 200 followed by `me` 401 for Tourist, Guide, pending applicant, Admin, unverified Tourist | Pass / none; API smoke output |
| P71B-AUTH-05 | Admin browser login with password and controlled Turnstile | MFA challenge before privileged session | Browser went directly to `/admin/dashboard`; `admin_login` handler has password, Turnstile, and role checks but no MFA step | **Fail / High**; [Admin screenshot](phase-7-1b-admin-dashboard.png), `backend/src/http/handlers/accounts.rs:134-151` |
| P71B-ROLE-01 | Other Tourist cancels owner booking; Tourist invokes Guide accept; Guide and guest read Admin API | All unauthorized operations rejected | 404, 403, 403, 401 respectively | Pass / none; API smoke output |
| P71B-ROLE-02 | Admin approves synthetic pending Guide in headed browser; inspect DB; relogin account | Pending application approved and role changed | Pending card disappeared; application `approved`, account `guide`; subsequent login gave Guide workspace 200 and Tourist workspace 403 | Pass / none; browser and Mongo inspection |
| P71B-MKT-01 | Tourist browser opens dashboard → Find Guides → guide profile → published itinerary → booking | Navigation stays in Tourist workspace | Paths stayed `/tourist/guides`, `/tourist/guides/qa71b-approved-guide`, `/tourist/tours/qa71b-tour/book` | Pass / none |
| P71B-MKT-02 | Save then remove synthetic approved Guide favorite | Same guide toggled once | `guide_favorites` count changed 0 → 1 → 0 | Pass / none; browser and Mongo inspection |
| P71B-MKT-03 | Headed Tourist visits Bookings, Experiences, Favorites, Reviews, Settings, Guides, and Guided Tours; refreshes Guided Tours | All account routes stay under `/tourist/*` and render | Each route retained `/tourist/*` with its expected heading; `/tourist/tours` rendered the synthetic published tour after refresh | Pass for navigation / none; [Guided Tours screenshot](phase-7-1b-tourist-tours.png) |
| P71B-BOOK-01 | Tourist browser submits one-seat Joiners request with own transport and empty pickup; Guide browser accepts | Request and acceptance succeed | Booking changed pending → confirmed; Guide dashboard displayed departure; [booking screenshot](phase-7-1b-tourist-booking.png) | Pass after fixes / none |
| P71B-BOOK-02 | Other Tourist attempts cancellation; owner cancels confirmed Joiners booking; inspect departure | Ownership enforced and seat returned | Other Tourist 404; owner cancel 200; `tourist_bookings.status=cancelled`, `active_reservation=false`, `held_seats=0`, `confirmed_seats=0` | Pass / none; API and Mongo inspection |
| P71B-BOOK-03 | Tourist submits Exclusive request and repeats same idempotency key; Guide tries Complete while pending; second request for same day is submitted, then Guide attempts both Accept actions | Repeat returns same booking, invalid transition denied, only one overlapping request confirmed | First and repeat 200 with same ID; premature Complete 409; two pending requests allowed, first Accept 200 and conflicting second Accept 409 | Pass / none; isolated API and Mongo inspection |
| P71B-UP-01 | Tourist API uploads a synthetic decodable PNG, attempts malformed and >5 MiB replacements, uploads a second PNG, then deletes | Valid files persist; rejected files preserve old URL; replacement and removal clean local storage | 200, 422, 422, 200, 200; first and second files existed under QA `storage/app/private/uploads/profiles`; failed replacements kept URL; old and final files were absent after replacement/deletion | Pass for PNG profile API / none; `qa-photo-lifecycle.py` output |
| P71B-UP-02 | Admin API attempts Tourist/Guide profile photo upload | Role guard rejects upload | 403; no profile photo created | Pass / none; `qa-photo-lifecycle.py` output |
| P71B-UP-03 | In headed Tourist Account Settings choose synthetic PNG, inspect preview, upload, then confirm Remove | Preview visible; upload switches to Replace/Remove; removal returns to empty state | Green synthetic image preview rendered; Upload became Replace and Remove; confirmed removal returned form to “No file chosen” | Pass / none; [preview screenshot](phase-7-1b-photo-preview.png), browser snapshots |
| P71B-ADMIN-01 | Headed Admin visits Dashboard, Guide Applications, Manage Guides, Manage Destinations, Reports, Users, System Settings | Protected pages render in `/admin/*` | All seven pages rendered their expected headings; pending application and synthetic approved guide appeared in relevant lists | Pass for navigation / none; [Admin screenshot](phase-7-1b-admin-dashboard.png) |
| P71B-ADMIN-02 | Admin API requests Tourist Experiences list and `/api/v1/admin/bookings` | Experiences role guard rejects Admin; Booking Oversight endpoint absent | 403 and 404 respectively; no Booking Oversight sidebar entry observed | Pass for checked endpoints / none; isolated API output |
| P71B-REG-01 | Safety-gated Rust suite, `cargo check`, `cargo fmt --check`, frontend `check`, `test`, `build` | All complete | Rust suite passed including 28 unit tests and integration tests; manual fixture helpers filtered. `cargo check` and format passed. Frontend 18/18 tests, TypeScript check, and Vite/PWA build passed | Pass / none; command output |

## Confirmed defects and fixes

1. **Optional booking details rejected.** Browser submitted empty pickup/special-request fields for a valid own-transport Joiners booking. The HTTP input binder required both strings and returned validation error before service logic. `BookingInput` now accepts optional values and maps absent values to empty strings in `backend/src/http/handlers/bookings.rs`. The same headed booking flow then created a pending record. Server booking rules remain in the service.
2. **Guide acceptance rejected without a reason.** The Guide UI sent an empty reason for Accept, but the HTTP binder required a nonempty `reason` string. `DecisionInput.reason` is now optional with an empty default. The service's reasons for actions that need one remain enforced. The headed Guide acceptance then confirmed the booking; the later Tourist cancellation released its seat.
3. **Admin MFA missing.** Admin authentication succeeds with password and mocked Turnstile only. This is an unresolved release blocker. Turnstile is bot protection and does not constitute MFA. Implement MFA with server-enforced enrollment/challenge/recovery and audit it before private beta.

The regular QA runner now excludes the two explicitly manual fixture helpers so `--include-ignored` cannot reseed the database or create signed links by accident. `docs/qa/phase-7-1b-*` artifacts are allowed through `.gitignore`.

## Remaining coverage and release blockers

| Area | Status | Next verification |
| --- | --- | --- |
| Password reset completion and session expiry | Not Tested | Consume a real QA reset token locally; test expiry/replay and forced session invalidation |
| Live Cloudflare, breached-password provider, and Resend delivery | Blocked by controlled-provider QA setup | Separate approved staging integration with real credentials and provider logs |
| Tourist combined filters, sorting, pagination, and direct refresh of the other account routes | Not Tested this phase | Headed route and API matrix using synthetic listings |
| Guide profile edits, destination submissions, tour publication, itinerary management | Not Tested end to end | Browser actions and record inspection |
| JPEG/WebP, gallery, Tourist experience attachments, cross-user media ownership | Not Tested end to end | Extend isolated upload cases and inspect files/UI |
| Concurrent last seat, expiration, reschedule and payment authorization | Not Tested end to end in this phase | Authenticated API/browser cases; earlier Rust integration tests alone do not satisfy this gate |
| Admin mutations beyond one guide approval; logs/permissions; other Tourist Experience operations | Not Tested dynamically | Endpoint and browser authorization cases |
| Independent security audit and deployment infrastructure | Not executed | Complete required isolated audit and release gates |

The Admin sidebar had no Booking Oversight entry during browser inspection, and the checked API endpoint returned 404. Admin access to the Tourist Experiences list returned 403; other operations have not been exercised. `npm run typecheck` and `npm run lint` are not configured scripts; the configured TypeScript command is `npm run check`, which passed. No lint result is claimed.
