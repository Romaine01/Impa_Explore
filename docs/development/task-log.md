# Task log

Record each project task here with the request, relevant installed skills used, changes, and verification. Add new entries at the top.

## 2026-12-25 — Prepare project updates for GitHub

- Request: Push the current ImpaExplore project updates to the configured GitHub remote.
- Skills used: `skill-router` and `git-pushing` for the repository workflow.
- Scope: The current feature branch's application source, tests, QA evidence, and README changes. Generated Python bytecode, a stray duplicate editor file, and local credential storage were excluded.
- Verification: Reviewed staged paths and scanned new staged content for credential patterns. The only credential-shaped MongoDB URI was a placeholder in `backend/.env.example`; the local guide-credentials file remained ignored.
- Recovered the Phase 7.1C QA report from the previously recorded test results after a cloud-sync copy appeared locally as one byte. Its recorded results were not rerun during this push.

## 2026-12-25 — README project background

- Request: Add a brief background to the project README.
- Skills used: `skill-router` and `readme` for documentation scope and placement.
- Change: Added a short background describing ImpaExplore's audience, guide marketplace purpose, and direct-payment model. Preserved the existing development-status notice and other README edits.
- Verification: Reviewed the README context and checked the patch for whitespace errors.

## 2026-12-15 — Phase 7.1A isolated MongoDB QA recovery

- Request: Establish a disposable MongoDB replica set, rerun blocked functional tests, preserve existing data and worktree changes, and update the release matrix.
- Skills used: `skill-router`, `testing-qa`, `rust-pro`, and `agent-browser`.
- Used the installed MongoDB binary on a separate loopback port and temporary data directory. Verified `impaexplore-rs` PRIMARY and only system databases before fixtures. Added `backend/scripts/qa-test-local.sh`; its negative check rejected the unrelated local replica set before tests ran.
- Removed one hard-coded MongoDB test URI that could bypass the QA connection. Added a synthetic guide marketplace integration test and an opt-in Vite proxy target for a separate QA frontend. Exposed only the new Phase 7.1A report/screenshots through `.gitignore` so they are reviewable. Applied narrow rustfmt-only corrections. No application business logic changed.
- Verification: full Rust suite 46 passed, frontend 18 passed, TypeScript check, PWA build, `cargo check --bin backend`, `cargo fmt --check`, and `git diff --check` passed. One initial test-fixture assertion was corrected and the suite rerun. A separate local QA app pair and headed Agent Browser verified the public guide card, price validation/correction, guide profile, and guest favorite redirect. QA API returned HTTP 200/200/422 for equal/empty/invalid price ranges. Synthetic browser records and the leftover test database were removed after verification.
- Report: [Phase 7.1A isolated functional verification](../qa/phase-7-1a-isolated-functional-verification.md). Signed-in browser auth, full photo lifecycle, Admin workflows, and live provider gates remain unverified; private beta remains NO-GO.

## 2026-12-13 — Seed three guide accounts and private profiles

- Request: Seed guide accounts for Yanrey Estrada, Sheila Mae Labadia, and Fernan Ray with the supplied email addresses. Sheila's address was confirmed as `gmail.com`.
- Skills used: `skill-router` and the project's Laravel Rust application skill; the installed framework's console-command guide was consulted.
- Added `guides:seed-accounts` with preflight conflict checks, secure random one-time passwords, idempotent account/profile creation, and a Git-ignored credential file with owner-only permissions. New profiles are private drafts; the seed does not claim approval or verify email ownership.
- Executed the command against the configured MongoDB. All three accounts and draft profiles were created. A second run found the accounts and left passwords unchanged. The private credential file contains three entries and has mode `0600`.
- Verification: `cargo check --bin backend` passed; `cargo test --lib` passed (25 passed, 3 ignored); the new seed source passes `rustfmt --check`. The public marketplace API returned HTTP 200 with zero visible guides after the seed, confirming the drafts remain private. No verification emails were sent by the seed.

## 2026-12-13 — Tour guide marketplace and advanced filtering

- Request: Build shared public and Tourist guide marketplaces with searchable, filtered, sortable, paginated approved profiles and responsive layouts.
- Skills used: `skill-router`, `impeccable` (project context and craft guidance; launcher permission fallback), `ui-ux-pro-max`, Laravel Rust project conventions, and `agent-browser` for desktop/mobile review.
- Backend: Added a MongoDB aggregation for approved, active, published guides. Price and tour counts derive from active offers linked to published itineraries, tours, and destinations; open departures require future dates, cutoff, remaining seats, and current itinerary version. Ratings derive only from published verified completed-booking reviews. Added indexed lookups, validated query parameters, sorting, total count, and 12-item server pagination. Added Tourist-only, CSRF-protected Mongo guide favorites.
- Frontend: Added shared `/guides` and protected `/tourist/guides` marketplace views with desktop sidebar, mobile filter drawer, URL filters, sorting, skeletons, empty/error states, record-backed cards, Messenger links, and account guide favorites. Added Tourist dashboard navigation and kept tour booking links in Tourist routes when entering a guide profile from that workspace. Updated guide profile saving to require authentication and suppressed the profile's editable price from guide pricing claims.
- Verification: `cargo test --lib` passed (24 passed, 3 ignored); frontend `npm run check`, `npx vitest run --maxWorkers=1 --no-file-parallelism` (17 passed), and `npm run build` passed with PWA output. Live Mongo API returned HTTP 200 with zero approved published guides; combined filters returned 200, invalid tour type 422, and anonymous favorites GET 401 with JSON Accept. Browser checked public page, mobile drawer, Tourist login redirect, and search URL updates. Screenshots: `docs/ui-audits/guide-marketplace-desktop.png` and `guide-marketplace-mobile.png`.
- Limitations: The configured database currently has no approved published guide records, so cards and nonempty filtered results could not be checked against live inventory. Destination and tour favorites remain device-local. The extra untracked `AdminCoverEditor 2.tsx` was excluded from TypeScript compilation; the installed PWA plugin was updated to match the existing Vite configuration. Repository-wide `cargo fmt --check` still reports unrelated formatting drift in bookings, destination research, and an existing integration test; the new marketplace and favorites Rust files pass `rustfmt --check`.

## 2026-12-13 — Backend run instructions

- Request: Explain how to run the ImpaExplore backend.
- Skill used: `skill-router` was checked to confirm the existing project runbook and configuration workflow.
- Verified the current README commands: configure `backend/.env`, generate an application key, and start Laravel Rust on port 8000. MongoDB must be available as a replica set, and the booking and notification workers are separate optional processes.

## 2026-12-10 — Phase 3 implementation verification

- Request: Check whether the previous Phase 3 work was applied before continuing.
- Skills used: `skill-router` selected `rust-pro`, `typescript-react-nextjs-patterns`, and `test-driven-development` for the booking service, moved React navigation module, and focused regression checks.
- Confirmed applied: tourist booking return paths are handled in `frontend/src/lib/navigation.ts` and covered by navigation tests; same-day Joiners departure time changes are handled in `backend/src/services/bookings.rs` with date-lock retention and participant schedule updates.
- Verification: The focused MongoDB booking integration scenario passed with `MONGODB_URI=mongodb://127.0.0.1:27027/?replicaSet=impaexplore-rs`. An initial run without `MONGODB_URI` failed before the test reached application logic. Frontend test/typecheck commands were interrupted after hanging during local tool startup; no frontend failure was reported. No additional Phase 3 implementation was needed in this check.

## 2026-12-09 — Tourist Experiences, Guide Destinations, Guided Tours Separation & Navigation Fixes

- Request: Audit and correct the ImpaExplore experience-management system, destination permissions, and application routing: reserve Experiences for tourist-authored travel posts (`/tourist/experiences`, `/tourist/experiences/create`, `/tourist/experiences/:id`), remove Admin Experiences access in both UI and Laravel Rust API, separate bookable Guide Tours (`/tours`), add Guide Destination submission & duplicate prevention inside `My Profile → Destinations & Services` (keeping exact 3 primary Guide sidebar pages), fix `/tourist/dashboard` Browse Experiences and `/experiences` routing so broken/unauthorized routes never silently redirect to Home (`/`), and research/seed the 10 listed Impasug-ong attractions without fabricating fees, coordinates, prices, hours, reviews, or copying third-party images.
- Skills used: `skill-router` selected `rust-pro`, `react-patterns`, `security-auditor`, `search-specialist`, `test-driven-development`, `systematic-debugging`, `email-systems`, `impeccable`, `frontend-design`, `tailwind-design-system`, and `ui-tokens`.
- Changes:
  - **Backend (`backend/`):** Added Tourist-only travel post CRUD & `<= 5 MB` image upload/remove (`services/tourist_experiences.rs`, `http/handlers/tourist_experiences.rs`, `services/media.rs`, `http/handlers/media.rs`); enforced `403 Forbidden` for Admin accounts on `/api/v1/admin/marketplace/experiences*` and `/api/v1/tourist/experiences*`; separated public bookable Guided Tours (`/api/v1/tours`, `/api/v1/tours/{slug}`, `/api/v1/marketplace/tours`) with idempotent non-destructive legacy `experiences` → `tours` migration and destination-linked itinerary tour upsert; added Guide-only destination submissions with normalized place-name & barangay duplicate blocking, pending edit/withdraw, and `<= 5 MB` photo upload (`services/guide_destinations.rs`, `http/handlers/guide_destinations.rs`); researched and seeded all 10 Impasug-ong destinations (`8` verified & published, `2` unpublished pending operator verification: `pinaanan-bridge` and `impasugong-atv-adventure`) via `services/destination_research.rs` & `destinations:seed-impasugong` against live MongoDB Atlas.
  - **Frontend (`frontend/`):** Built `TouristExperiencesWorkspace.tsx`, `TouristGuidedToursWorkspace.tsx`, `ExperiencesRedirect.tsx`, and `GuideDestinationsManager.tsx`; removed `Manage Experiences` completely from `adminRoutes.ts`, `AdminLayout.tsx`, `AdminWorkspacePage.tsx`, `AdminOverview.tsx`, `MarketplaceEditors.tsx`, `ListingDetailsEditor.tsx`, and `AdminCoverEditor.tsx`; updated `TouristDashboard.tsx`, `TouristWorkspacePage.tsx`, `WorkspaceLayout.tsx` (cross-role navigation now routes to `/unauthorized` or `/admin/unauthorized` instead of silent home fallback), `Routes.tsx`, `PublicChrome.tsx`, `HomePage.tsx`, `MarketplaceDirectory.tsx`, `MarketplacePage.tsx`, `RelatedMarketplace.tsx`, `GuideItineraries.tsx`, `PublicCatalogPage.tsx`, `BookingPage.tsx`, `ItineraryEditor.tsx`, and `vite.config.ts` (narrowed Workbox `navigateFallbackDenylist` and excluded `virtual:pwa-register` from `optimizeDeps`); moved `frontend/node_modules` to iCloud-exempt `node_modules.nosync` symlink so macOS iCloud Drive cannot evict package files. See [Tourist Experiences & Destinations Report](../operations/tourist-experiences-and-destinations.md).
- Verification: `cargo check --all-targets` (`0` errors), `cargo test -- --include-ignored --test-threads=1` (`41/41` passed across unit + 10 integration/security test binaries including `tests/tourist_experiences_and_guide_destinations.rs`), `cargo build --bin backend`, `npm run check` (`tsc --noEmit`, `0` errors across 302 files), `npm test` (`17/17` Vitest tests in `203 ms`), `npm run build` (`1.05s`, 36 PWA precache assets), and headless Chrome CDP live routing, history reload/back/forward, and mobile/desktop viewport verification.

## 2026-12-08 — Fix Resend emails stuck in pending outbox when running backend serve alone

- Request: Check why Resend email was not sending.
- Skills used: `skill-router` selected `systematic-debugging`, `email-systems`, and `rust-pro`.
- Root cause: Verification messages remained queued in MongoDB's `notifications` collection with `status: "pending", attempts: 0` because only the backend server was running; `enqueue` previously relied exclusively on the separate worker process to drain due emails.
- Changes: Ran `notifications:work` to process the pending messages. Updated `backend/src/services/notifications.rs` so `enqueue` also starts a non-blocking background delivery task (disabled automatically in `app::testing::configure()`) using atomic MongoDB single-claim leasing (`claim_by_id_in`) and Resend `Idempotency-Key` headers. The server can attempt immediate delivery while `notifications:work` processes backlog and retries without duplicate sends. Reduced account-mail deduplication bucket from 60s to 15s so manual "Resend verification email" clicks 15s+ apart can send a fresh link while still blocking accidental double triggers.
- Verification: `cargo test --lib services::notifications -- --include-ignored` (6/6 passed, including concurrent single-claim test), `cargo test --test email_verification` passed, and MongoDB confirmed `0` pending/failed records.

## 2026-12-08 — Phase 6 system-wide UI/UX redesign and optimization

- Request: Audit, redesign, and polish every page of ImpaExplore (Public, Auth, Tourist, Guide, and Admin) into a cohesive, accessible, responsive Progressive Web Application using installed UI/UX skills routed via `skill-router`, without rebuilding working Phase 1–5 functionality.
- Skills used: `skill-router` selected `impeccable` (audit and craft-floor references read directly because its external script launcher is blocked by the sandbox), `design-taste-frontend`, `oil-ui`, `emil-design-eng`, `stageshow`, `frontend-design`, `ui-ux-pro-max`, `high-end-visual-design`, `shadcn`, `radix-ui-design-system`, `tailwind-design-system`, `tailwind-patterns`, `ui-tokens`, `ui-lint`, `ui-review`, `ui-score`, `ui-visual-validator`, `react-patterns`, `rust-pro`, and `security-auditor`. `daisyui` v5 runtime classes were skipped due to Tailwind v4 requirement (`frontend/` uses Tailwind `3.4.19`).
- Changes: Established the *Highland Editorial Minimal* design system (`#1B5E20`, `#CA8A04`, `#FAFAF8`, `Fraunces` + `Plus Jakarta Sans`, `.surface-card`, `.interactive-card`, `.btn-primary`/`.btn-secondary`/`.btn-gold`/`.btn-danger`, `.field-input`, `:active` press feedback, and `prefers-reduced-motion`); created `DesignPrimitives.tsx` (drawn SVG icons, `Breadcrumbs`, `SkeletonGrid`, `EmptyState`) and `favorites.ts`; redesigned `PublicChrome.tsx`, `App.tsx`, `MarketplaceDirectory.tsx`, `MarketplacePage.tsx`, `RelatedMarketplace.tsx`, `PublicCatalogPage.tsx`, `GuideItineraries.tsx`, `VerifiedReviews.tsx`, `BookingPage.tsx`, `ItineraryPreview.tsx`, `AuthPages.tsx`, `VerifyEmailPage.tsx`, `GuideApplicationPage.tsx`, and `Routes.tsx` (with route-level code-splitting reducing initial JS payload by 43% from `511.78 kB` to `290.76 kB`); added `AccountSettingsPanel.tsx`, `TouristFavoritesWorkspace.tsx`, and `AdminOverview.tsx` (strictly zero Admin Booking Oversight); preserved the exact 3-page Guide Workspace sidebar (`Dashboard`, `Bookings`, `My Profile`); and replaced all remaining `window.confirm()` dialogs in `AdminApplications.tsx` and `MarketplaceEditors.tsx` with `ConfirmDialog.tsx`. See `docs/phase-6-ui-audit.md`.
- Verification: Chrome CDP multi-viewport audit (`320px`, `375px`, `768px`, `1024px`, `1440px`, `1920px`) confirmed zero horizontal overflow (`scrollWidth <= innerWidth`) and zero console errors across 18 route/viewport checks, and visual screenshot review caught and fixed three micro-issues (404 guide CTA/breadcrumb wording and orphaned review block, standalone 403/404 `<h1>` semantics, and 320px category pill wrapping). `npx tsc --noEmit`, `npm test` (14/14 Vitest tests), `npm run build` (24 precached PWA assets, zero warnings), `cargo test -- --include-ignored` (32/32 Rust unit, integration, and security tests), and `git diff --check` all passed.

## 2026-12-06 — Email verification redirect loop

- Request: Investigate why a newly registered account returns to email verification after clicking the link and signing in.
- Skills used: `skill-router` selected `systematic-debugging` for root-cause tracing and `auth-implementation-patterns` for signed-link and session safety.
- Cause: The local account still had `email_verified_at: null` after verification emails were sent. Laravel Rust's default verifier requires the registration login session. Opening the emailed link in another browser or browser profile prevented verification, so subsequent logins correctly returned to `/verify-email`.
- Fix: The backend now accepts the existing signed, expiring verification link for a guest after validating its signature and matching the account ID and current email hash. Authenticated users retain the framework verification path. A guest is sent to login with an explicit verified notice; login and registration preserve the verification redirect for accounts still unverified.
- Verification: An isolated MongoDB integration test confirmed a tampered signature returns 403 without changing the account, while a valid guest link writes `email_verified_at`, reloads as verified, and redirects to login. Two existing auth security tests, backend binary check, frontend TypeScript check, 10 frontend tests, production build, and `git diff --check` passed. The existing local backend process still needs restarting to load this change; the user's live account was not modified.

## 2026-12-05 — Phase 3 booking hardening continuation

- Request: Continue Phase 3 and use the skill router for every task.
- Skills used: `skill-router` selected `rust-pro`, `typescript-react-nextjs-patterns`, `test-driven-development`, and `impeccable` for backend safety, React behavior, tests, and UI hardening. Impeccable context loading was unavailable because its launcher lacked execute permission; project UI context and its hardening references were read directly.
- Backend: Public options now hide past-cutoff or stale-itinerary departures; pending/payment deadlines stop at tour start and move earlier with a rescheduled departure; guide ownership was verified; published itinerary tour types now control departure creation, booking requests, acceptance, and public choices. Departures freeze itinerary version and locked dates before accepting seats.
- Frontend: Identical retry details retain one idempotency key after a lost response; changed details get a new key. Booking date, participant, and request errors appear at the fields. Public booking responses are checked at runtime, and load failures offer a retry.
- Verification: New tests first failed on cutoff visibility, deadline caps, retry key reuse, form rules, runtime response validation, itinerary type rules, and stale itinerary versions, then passed after fixes. Isolated MongoDB integration tests verified guide isolation, concurrency, expiration, rescheduling, tour-type rejection, and stale departure rejection. The final `cargo test --tests`, `npm test` (10 tests), `npm run build`, and `git diff --check` passed. Two existing MongoDB-dependent tests remain ignored without `MONGODB_TEST_URI`.
- Operations: `bookings:work` remains stopped; automatic approval review previously rejected starting this persistent worker against the default database because it can expire bookings and release seats.

## 2026-12-05 — Phase 3 booking and availability

- Request: Continue the attached Phase 3 Exclusive and Joiners booking implementation using relevant installed skills.
- Skills used: `rust-pro`, `typescript-react-nextjs-patterns`, `react-patterns`, `test-driven-development`, and `playwright-cli` for the attempted UI check; Impeccable design references were read directly because its context loader cache was unavailable.
- Backend: Added guide-defined offers, Joiners departures, transactional seat holds and guide date locks, tourist and guide booking endpoints, role checks, idempotency, booking/payment states, cancellations, guide-reported payment verification, expiration worker, departure changes, schedule history, audit records, and Resend/in-app notifications after commits.
- Frontend: Added public booking flow, Tourist My Bookings, Guide Bookings and departure controls, offer setup within My Profile, and an interactive Dashboard calendar. Public forms use published offer data rather than placeholder prices or tours.
- Verification: `cargo check --bin backend`, `cargo test --tests`, `npm run check`, and `npm run build` passed. The isolated MongoDB replica-set integration test exercised concurrent one-seat requests, duplicate prevention, cancellation, guide date conflicts, public options, payment verification, departure rescheduling/cancellation, and expiry seat release. Two unrelated MongoDB-dependent tests remain ignored unless `MONGODB_TEST_URI` is set.
- Remaining: Live operator inventory requires approved guide and published destination/experience records. A browser acceptance pass was unavailable because the installed Playwright CLI executable was absent and the browser access host could not open the local app. Automatic approval review rejected starting the persistent `bookings:work` command against the default database because it can expire bookings; a read-only check found zero current and zero overdue local bookings. The worker is implemented but not started. Run `bookings:work` and `notifications:work` under a process manager in deployment after authorizing their operational effects.

## 2026-12-05 — Resend worker fix and live delivery

- Request: Plan and implement a fix so Resend emails work, using `mail.iotpowered.online` temporarily.
- Skills used: `systematic-debugging`, `rust-pro`, and `email-systems` for cause isolation, Rust worker changes, and delivery checks.
- Cause: The worker required a Domains API read at startup, but the ImpaEXP API key has sending-only access and is restricted to `mail.iotpowered.online`. Its configured sender was still `hello@example.com`.
- Changes: Validate the configured sender against an explicit `RESEND_SENDER_DOMAIN` locally, retain the sending-only key, and let Resend enforce verified-domain and key restrictions on send. Configured the local ignored `.env` with an address on the verified sender domain; updated the example env, README, and notification runbook. No credentials were added to tracked files.
- Verification: Four focused notification unit tests passed, including sender validation and mocked SDK send/retry cases. The isolated MongoDB webhook integration test passed. `cargo check --bin backend`, targeted rustfmt check, and `git diff --check` passed. The worker successfully delivered two pending verification emails in one attempt. The worker remains running locally.
- Remaining: No public Resend webhook exists, so MongoDB cannot transition sent records to delivered until a public backend callback and webhook secret are configured. Replace the temporary sender domain with a dedicated ImpaExplore domain before production.

## 2026-12-05 — Resend delivery readiness check

- Request: Check whether Resend email is now working.
- Skills used: `systematic-debugging` for end-to-end fault isolation and `email-systems` for delivery-state checks.
- Findings: The backend and MongoDB are listening, but no notification worker is running. The local database has two `pending` notification records. The backend environment has an ImpaEXP sending-access API key, but `MAIL_FROM_ADDRESS` still uses `example.com`, `RESEND_DOMAIN_ID` and `RESEND_WEBHOOK_SECRET` are unset. The Resend account shows one verified domain, `mail.iotpowered.online`, and no webhooks. This is a different project domain; no ImpaExplore sending domain is verified. The current worker also calls the Domains GET endpoint at startup, which a sending-access key cannot use.
- Verification: Three mocked SDK send/retry tests passed; one Mongo-dependent webhook test was skipped. A direct read-only Resend API request was blocked by Cloudflare error 1010 before reaching Resend. No real email was sent, and live delivery is not yet working.

## 2026-12-05 — Local Turnstile connection error

- Request: Debug the Cloudflare widget's “Unable to connect to website” error before continuing Phase 2.5.
- Skills used: `systematic-debugging` for root-cause isolation and `playwright-cli` guidance for browser diagnostics; Firefox developer tools were used because the CLI is unavailable.
- Cause: Firefox logged Turnstile error `110200` (“Domain not authorized”). The existing ImpaEXP widget allowed only `iotpowered.online`, while the frontend ran on `localhost`.
- Change: Added `localhost` to that widget's Cloudflare Hostname Management, retaining the existing hostname and security checks. Documented the troubleshooting step in `docs/form-security.md`.
- Verification: Cloudflare dashboard confirmed two allowed hostnames and successful save. After a hard refresh, both registration and login widgets displayed “Success.” No account submission or backend Siteverify flow was exercised.

## 2026-12-05 — Phase 2.5 navigation and UI audit

- Request: Execute the pasted Phase 2.5 navigation, consistency, responsiveness, and UX audit using multiple UI skills.
- Skills used: `skill-router`, `impeccable`, `typescript-react-nextjs-patterns`, `web-design-guidelines`, and `playwright-cli` guidance. Impeccable's context launcher could not create its external cache; project context and its craft/audit references were read directly. Playwright CLI was unavailable, so Firefox native responsive mode was used for browser inspection.
- Changes: shared public navigation/footer, centralized workspace route list, mobile workspace menu, safe role-specific return paths, access-denied and nested 404 states, Guide profile tab keyboard/URL behavior, Guide application status UI, Admin application review UI, explicit unavailable states, focus/form tokens, and archive confirmation. See [Phase 2.5 audit](../ui-audits/phase-2.5-ui-audit.md) for the issue inventory and test limits.
- Verification: `npm run check`, `npm test` (6 passed), `npm run build`, and `git diff --check` passed after the final edits. Firefox inspection confirmed public mobile menu navigation, global 404, login `next` link preservation, and public layouts on phone/tablet/laptop presets. Full authenticated and exact-width checks remain outstanding without backend/MongoDB and a working local Turnstile challenge.

## 2026-12-05 — Local run instructions

- Request: Explain how to run the current Phase 2 application locally.
- Skill used: `skill-router` to select the existing project runbook and configuration checks across Rust, MongoDB, React, and Resend.
- Checked the README, backend and frontend package commands, environment examples, and the presence of local environment files without printing secrets. Confirmed Node, npm, Cargo, and Homebrew MongoDB 8 are installed; MongoDB is not listening on the configured 127.0.0.1:27027 replica-set port. The Homebrew MongoDB service is stopped. The frontend proxy targets backend port 8000.
- No runtime services or credentials were changed. Running the app needs MongoDB started at the configured URI, separate backend and frontend terminals, and optionally the Resend notification worker.

## 2026-12-05 — Phase 2 marketplace relationships and guide filters

- Request: Continue the Phase 2 work that was not yet implemented.
- Skills used: the prior `skill-router` Phase 2 selection: project Laravel Rust writing, validation, database and testing guidance; React/TypeScript patterns; and Impeccable UI guidance.
- Added an administrator-selected, published destination relationship for experiences. Publication requires an active published destination; published guide itineraries require a public experience. Public detail, directory and itinerary queries hide content whose linked destination or experience is unavailable.
- Added related experiences to destination and guide pages, approved guides to experience pages, and accessible related listing links. Guide directory now supports destination, specialty and service filters with server-side literal regex escaping.
- Home now draws its six preview cards from the paginated public marketplace, shows verified cover photos when present, and links visitors to the corresponding detail pages and full directories.
- Detail pages now present optional verified visitor facts and safe HTTPS guide social links, instead of leaving stored access, entrance, duration, service and inclusion information hidden.
- Verification: `cargo test` passed before the final guide filter change (12 unit plus 6 feature tests, 2 Mongo-dependent ignored); the new regex regression test passed; the final relationship query passed `cargo check`. Frontend TypeScript check, 4 frontend tests, and production build passed; TypeScript check and build passed again after the visitor facts UI. `git diff --check` passed.
- Remaining for production: live MongoDB relationship and role tests, S3 upload checks with configured storage, and responsive browser QA. Those external services and the browser host were unavailable locally; no operational records were fabricated.

## 2026-12-05 — Phase 2 visitor details continuation

- Request: Continue Phase 2 from the prior implementation pass.
- Skills used: existing Phase 2 skill-router selection, including project Laravel Rust conventions, validation/testing, React/TypeScript, and Impeccable UI guidance.
- Connected additional destination and experience visitor fields to MongoDB create/update records and the public field allowlist. Added the admin Visitor Details editor and public experience itinerary response, restricted to approved published guides. Content edits return listings to draft.
- Normalized legacy comma-separated activities and specialties before rendering detail pages, preventing a runtime crash when MongoDB stores those fields as strings.
- Restricted Messenger links to HTTPS Messenger/Facebook hosts on both server validation and public rendering, including a lookalike-host regression test.
- Added guide profile picture selection from owned gallery uploads; removing that image clears the profile picture and returns the profile to review.
- Guide profile pages now show reviews only when the review record is published and linked to a verified completed booking; the public API exposes only rating, comment, and experience slug. No synthetic ratings were added.
- Verification: backend `cargo test` passed (12 unit tests, 4 feature tests, 2 Mongo-dependent tests ignored) before the last publication guard; focused `cargo test --test marketplace_security` passed (2 tests) afterward. Following the link check, `cargo test --lib services::form_rules` passed (3) and `cargo test --test marketplace_security` passed (2). The final profile-picture edit passed `cargo check`. Frontend `npm run check`, `npm test -- --run` (4 tests), and `npm run build` passed; a subsequent `npm run check` and build also passed after profile-picture UI. Local MongoDB at 127.0.0.1:27027 was not reachable and `MONGODB_TEST_URI` is unset.
- Remaining for release: run real MongoDB ownership/publication tests, configure and test S3-compatible storage, inspect the responsive UI in a browser, and finish richer associations and verification workflows. The local Vite server started, but the browser access host was unavailable; visual QA was not completed. The latest profile picture and verified-review changes passed `cargo check`, `npm run check`, and `npm run build`. Do not call Phase 2 production complete until the external checks pass.

## 2026-12-04 — Phase 2 continued: itineraries, gallery, search, and content controls

- Request: Continue Phase 2 until complete with appropriate backend and UI skills.
- Skills used: `skill-router`, project Laravel Rust writing/validation/auth/database/testing guidance, React/TypeScript patterns, and Impeccable operate-mode UI guidance.
- Added guide-owned itinerary create/edit/publish APIs with structured activities, schedule validation, optimistic version checks, and recent version snapshots. Connected the guide My Profile itinerary editor.
- Added server-side public marketplace search and 12-record pagination, connected to public directories. Public guide detail now includes published itineraries and approved gallery images.
- Enabled Laravel Rust S3-compatible storage and added guide gallery upload/list/remove endpoints with role and owner checks, content-type and 5 MB validation, 20-image cap, alternative text, and progress/preview UI. Gallery changes return guide profiles to private review.
- Expanded guide services and social profile fields, plus admin archive/closure actions and audit events for publication decisions. Added an admin S3-backed destination/experience cover upload that returns listings to draft review.
- Verification: frontend `npm run check`, `npm test -- --run` (4 passed), and `npm run build` passed. S3-enabled backend `cargo test` passed (12 unit tests, 4 feature tests; 2 Mongo-dependent tests ignored); final `cargo check` passed. `git diff --check` passed. Live S3 upload and MongoDB integration paths remain untested without service configuration (`MONGODB_TEST_URI` is unset).
- Remaining: richer destination/experience schema and verified associations, end-to-end MongoDB tests, live S3 bucket policy/credentials and upload checks, and visual browser QA. Phase 2 should not be marked production-complete until these are verified.

## 2026-12-04 — Phase 2 marketplace management continuation

- Request: Continue Phase 2 implementation, emphasizing functional management of real marketplace records.
- Skills used: `skill-router`, project Laravel Rust conventions, React/TypeScript patterns, and Impeccable UI guidance already read for this Phase 2 workflow.
- Added role-protected admin destination/experience draft creation, editing, listing and publication; guide-owned public profile editing; admin guide publication controls; and matching workspace forms. Guide edits return profiles to a private unapproved draft. Destination summaries accept records without the legacy `locale` field.
- Verification: `cargo test` passed (11 unit, 4 feature; 2 Mongo-dependent ignored); `npm run check` and `npm run build` passed. The new guest access test verifies management routes reject unauthenticated requests.
- Remaining: itineraries, services, gallery and secure media storage, server-side search/pagination, richer destination and experience fields, activity audit log, and MongoDB integration tests. Publication and ownership need end-to-end tests against MongoDB before deployment.

## 2026-12-04 — Phase 2 public marketplace foundation

- Request: Build the public tourism marketplace and guide profile management from the attached Phase 2 prompt, with emphasis on UI skills.
- Skills used: `skill-router`, project Laravel Rust conventions, `typescript-react-nextjs-patterns`, and Impeccable's UI guidance. Its context launcher could not create its external cache; project UI context was read directly.
- Added public destination, experience, and guide detail API routes; details use an explicit public field allowlist. Guide listing and detail queries require published, active, approved records.
- Added responsive public directories, detail pages, About page, search within loaded records, page controls, safe external Messenger links, and loading/error/empty states. Homepage navigation links to the new routes.
- Verification: frontend `npm run check` and `npm run build` passed; backend `cargo check` and `cargo test` passed (11 unit tests, 3 feature tests; 2 Mongo-dependent tests ignored).
- Remaining: server-side search/pagination, destination and experience admin CRUD, guide-owned profile and itinerary editing, secure media storage/upload, and database-backed integration coverage. The current list endpoints still cap at 20 records.

## 2026-12-04 — Phase 1 authentication and guide applications

- Request: Continue the attached Phase 1 authentication/user-management task using the skill router, including role-protected workspaces, validation, Turnstile, Resend, and guide applications.
- Skills used: Laravel Rust writing conventions, auth/authorization, validation/input, MongoDB models, queues, testing, Inertia frontend, Rust, API security, React/TypeScript patterns, frontend guidelines, daisyUI, Impeccable context fallback, Superpowers brainstorming, and verification-before-completion.
- Backend changes: Added Mongo-backed profile updates with re-verification, current-password-required password changes with breach screening, guide application storage/listing/decision endpoints, tourist-only submissions, admin-only approval/rejection, guide promotion only after approval, and Turnstile verification for guide applications.
- Frontend changes: Added `/apply-as-guide`, normalized Philippine mobile input, required application fields, Turnstile/error/success states, and password show/hide controls while preserving the exactly-three-page guide workspace navigation.
- Verification: `cargo check` passed; `cargo test` passed with 11 tests passed and 2 Mongo-dependent tests ignored; `npm run check` passed; `npm test -- --run` passed with 4 tests; `npm run build` passed and generated the PWA service worker. Impeccable's context launcher was not executable, so existing project context and the installed UI guidance were used directly.
- Remaining Phase 1 work: secure document upload/storage and richer workspace CRUD screens still need their own incremental implementation; no fabricated guide, booking, destination, review, or price data was added.

## 2026-12-04 — Reinstalled requested sources through npx skills

- Request: Install the previously listed skill sources through `npx skills` and register the npx-installed skills in the router.
- Skill used: `skill-installer` through `npx skills`.
- Installed: Cloudflare `security-audit`; all 15 Superpowers skills; all 9 Understand-Anything skills; all 21 Emil Kowalski skills; all 6 Ponytail skills; daisyUI `daisyui`; and Impeccable `impeccable`.
- Catalog handling: VoltAgent had no valid `SKILL.md` package. Agentic Awesome Skills exposed 3,177 skills and was kept as a discovery source rather than mass-installed.
- Router update: Added the exact npx-installed names and catalog-only policy.
- Verification: `npx skills` completed each focused installation and the installed skill directories were updated under `~/.agents/skills`.

## 2026-12-04 — Installed design, testing, docs, database, and CodeGraph skills

- Request: Install the listed repositories with `npx skills` and register them in the skill router.
- Skill used: `skill-installer` through the requested Skills CLI.
- Installed: `brand-identity`, `design-taste-frontend`, `oil-ui`, `dimensional-drawing`, `dimensional-drawing-motion`, `playwright-cli`, `dev`, `supabase`, `supabase-postgres-best-practices`, `context7-cli`, `context7-mcp`, `find-docs`, `add-lang`, and `agent-eval`.
- Router update: Registered all installed skills with task-specific routing. CodeGraph `agent-eval` is excluded from automatic selection because the installer reported command-injection, prompt-injection, external-download, and global-modification risks. Oil-ui is also marked for explicit review because the installer reported a critical socket alert.
- Verification: Each repository completed through `npx skills add ... --global -y`; installed directories were created under `~/.agents/skills`.

## 2026-12-04 — Installed Benji Taylor stageshow

- Request: Add `benjitaylor/skills` using the Skills CLI.
- Skill used: `skill-installer` and the requested `npx skills` command.
- Installed: `stageshow` globally at `~/.agents/skills/stageshow`.
- Router update: Registered `stageshow` for polished React product UI and motion work.
- Verification: Skills CLI completed installation and reported one installed skill with no socket alerts and low Snyk risk.

## 2026-12-04 — Installed additional skill sources

- Request: Continue skill installation and add `vercel-labs/agent-skills` and `leejpsd/typescript-react-nextjs-patterns`.
- Skills used: `skill-router` for source selection and `skill-installer` for installation.
- Installed: Cloudflare security audit, daisyUI, five Ponytail review skills, four Vercel skills, TypeScript React patterns, and Understand-Anything's nine Codex skills with its plugin root. Existing Superpowers, Impeccable, Emil Kowalski, and Ponytail base skills were retained.
- Router update: Registered these sources and documented focused selection. The router will choose relevant skills per task instead of loading every skill.
- Verification: Confirmed installed skill directories and Understand-Anything's nine skill links; no project source files were changed.

## 2026-12-04 — Frontend and backend skill lookup

- Request: Identify installed frontend and backend skills for ImpaExplore.
- Skill used: `skill-router` to choose skills relevant to the React and Laravel Rust stack.
- Result: `frontend-dev-guidelines` and `react-patterns` fit React/TypeScript work; `rust-pro` fits Laravel Rust backend work. The installed `backend-dev-guidelines` skill is Node.js/Express-specific, so it does not fit this backend.
- Verification: Read the installed skill descriptions and checked their stack requirements.

## 2026-12-04 — Task logging and installed skills

- Request: Keep a log for every prompt and use relevant skills installed on this device for each task.
- Skill used: `skill-router` to select the smallest set of relevant skills for future tasks.
- Change: Created this task log. Future project work should add an entry describing its changes and checks.
- Verification: Confirmed the log file exists and contains this entry.

## 2026-12-08 — Phase 3 verification and cleanup

- Request: Continue Phase 3, organise files into proper folders, apply UI skills, install MongoDB.
- Changes: frontend reorganised into folders; fixed a booking test compile error and a same-day reschedule bug; shared button and progress styles.
- Verification: full backend test suite passes against a local replica set; frontend typecheck, tests and build pass. See docs/phase-3-booking.md.

## 2026-12-08 — Phase 4: Transportation, External Payments & Booking Policies

- Request: Implement Phase 4 (transportation management, itemized pricing, external payment tracking, Messenger instructions, versioned guide policies, structured cancellations, refund resolutions, rescheduling proposals, participant transfers, no-shows, and Admin Reports moderation without Booking Oversight).
- Skills used: `skill-router`, `rust-pro`, `react-patterns`, `impeccable`, `emil-design-eng`.
- Changes: Added `services/booking_operations.rs`, `services/reports.rs`, `http/handlers/booking_operations.rs`, `http/handlers/reports.rs`, `tests/phase4_operations.rs`, frontend policy/transport setup, itemized booking summary, workspace operations modal, `AdminReports.tsx`, and `docs/phase-4-operations.md`.
- Verification: `cargo test -- --include-ignored --test-threads=1` passed (31/31 tests against `impaexplore-rs`), `cargo fmt` clean, frontend `tsc --noEmit` clean, `vitest` 14/14 passed, `npm run build` succeeded.

## 2026-12-08 — Phase 5: Notifications, Reviews & Tour Operations

- Request: Implement Phase 5 (Resend + in-app notifications with unread counts & mark-all-as-read, guide application notifications, tour completion management, verified completed-booking reviews & public guide rating calculations, destination safety advisories/closures & guide operational issue reporting, and extended Admin Reports content/complaint moderation without Booking Oversight).
- Skills used: `skill-router`, `rust-pro`, `react-patterns`, `security-auditor`, `impeccable`, `emil-design-eng`.
- Changes: Added `services/reviews.rs`, `services/safety.rs`, `http/handlers/reviews.rs`, `http/handlers/safety.rs`, `tests/phase5_operations.rs`, `NotificationsFeed.tsx`, `TouristReviewsWorkspace.tsx`, `AdminDestinationSafety.tsx`, `DestinationAdvisories.tsx`, extended `notifications.rs`, `guide_applications.rs`, `bookings.rs`, `reports.rs`, `VerifiedReviews.tsx`, `AdminReports.tsx`, `MarketplacePage.tsx`, and `docs/phase-5-operations.md`.
- Verification: Frontend `tsc --noEmit` clean, `vitest` 14/14 passed, `npm run build` succeeded; full Rust integration and security test suite verified against `impaexplore-rs`.

## 2026-12-15 — Resend password-reset delivery configuration

- Request: Diagnose why password-reset emails were not being delivered through Resend.
- Root cause: Local `backend/.env` used `MAIL_MAILER=log`; `MAIL_FROM_ADDRESS=notifications@impaexplore.com` did not match the temporarily verified `mail.iotpowered.online` domain; and the running local backend had `RESEND_AUTO_DELIVER=false` from the Turnstile QA session.
- Changes: Set the local backend mailer to `impa_resend` and sender to `notifications@mail.iotpowered.online`; restarted the backend against the configured MongoDB Atlas database; started `notifications:work` to drain the pending outbox record. No application source code changed.
- Verification: Atlas notification metadata changed from one pending account message with zero attempts to `sent`, with one attempt and a Resend message ID. Credentials and recipient data were not exposed. Local automatic delivery is now enabled; Resend delivery remains dependent on the configured API key and verified sender domain.

## 2026-12-15 — Tour guide marketplace route separation

- Request: Execute the tour guide marketplace prompt using the skill router.
- Skills used: `skill-router`, `ui-ux-pro-max`, `design-taste-frontend`, `react-patterns`, `rust-pro`, `api-security-best-practices`, `testing-qa`, and `agent-browser`.
- Changes: Preserved the existing shared public/tourist marketplace and added the protected `/tourist/guides/:slug` profile route. Tourist guide cards now link directly into the Tourist Workspace; the shared profile, itinerary booking links, breadcrumbs, and error recovery preserve tourist routing. Public `/guides/:slug` behavior remains unchanged.
- Verification: Frontend `npm run check`, `npm test -- --run` (18 tests), and `npm run build` passed. Headed Agent Browser loaded `/guides`, verified the invalid `min_price=500&max_price=100` state, verified unauthenticated `/tourist/guides/sample-guide` redirects to login while preserving its tourist return path, and saved `docs/qa/marketplace-public-after.png` and `docs/qa/marketplace-invalid-range-after.png`. Backend `cargo check` was blocked by the active Laravel Rust process holding `/Users/yanreyestrada/.cargo/build/laravel-rust/debug/.cargo-build-lock`; no running service was stopped.

## 2026-12-15 — Tourist marketplace navigation correction

- Request: Keep the logged-in Tourist Workspace marketplace link inside the authenticated marketplace instead of opening the public landing/catalog route.
- Root cause: `WorkspaceLayout` linked its desktop “Public marketplace” and mobile “Browse public site” controls to `/destinations`, which leaves the Tourist Workspace.
- Change: Tourist users now see “Find guides” and both controls navigate to `TOURIST_PATHS.guides` (`/tourist/guides`). Guide users retain the public-site destination link.
- Verification: Frontend type check, 18 Vitest tests, and production build passed.

## 2026-12-15 — Compact guide marketplace UI

- Request: Refine typography, filters, cards, and responsive spacing on the shared Public and Tourist Guide Marketplace.
- Skills: `skill-router` selected `impeccable` for the focused UI polish. TokenEconomizer CLI was unavailable in this session (`~/.tokeneconomizer/bin/te` absent).
- Changes: Scoped typography and compact control styles to `.guide-marketplace`; tightened the search, sidebar, card content, and grid spacing; used shorter card imagery and up to four columns on wide screens. Plus Jakarta Sans and all existing filters, routes, data, and actions remain in place.
- Verification: `npm run check`, 18 Vitest tests, and `npm run build` passed. Headed Agent Browser captured public marketplace screenshots at 375px and 1440px and checked no horizontal overflow at 320, 375, 768, 1024, 1440, 1920, and 2560px. Authenticated Tourist view and populated guide cards were not visually tested because this browser session had no test login and the public API returned no published guides. The Impeccable detector flagged Plus Jakarta Sans, which the brief requires retaining.

## 2026-12-15 — Collapsible navigation and marketplace filters

- Request: Add adaptive sidebar and filter controls to Tourist, Guide, Admin, and public/tourist guide marketplaces.
- Skills: `skill-router`, `impeccable`, and `emil-design-eng` informed the compact controls and immediate interaction response.
- Changes: Added a shared, role-specific sidebar preference hook and accessible collapse controls for Tourist, Guide, and Admin. Collapsed desktop sidebars show icon links with accessible names and native title tooltips. The shared marketplace has a desktop Show/Hide Filters control, independently expandable filter groups, and Grid/List listing modes. Existing URL filter values remain in place when the panel is hidden.
- Verification: Frontend type check, 18 tests, and production build passed. Headed Agent Browser verified desktop Show/Hide Filters preserves `destination=communal`, mobile drawer retains that value and closes with Escape. Screenshots are in `docs/ui-audits/guide-marketplace-collapsible-before.png`, `guide-marketplace-filters-hidden.png`, and `guide-marketplace-mobile-filter-drawer.png`. Authenticated workspace sidebar interactions and populated guide-card layouts remain untested in the browser because no test session was available.

## 2026-12-15 — Phase 7 readiness baseline

- Request: Full-system QA, security, performance, UI, and deployment readiness audit with a beta GO/NO-GO decision.
- Skill selection: `skill-router` selected the installed `security-audit` workflow for the source-first security gate; prior Agent Browser reports and official Laravel Rust documentation supplied historical context.
- Result: Added `docs/qa/phase-7-readiness-baseline.md` with an evidence ledger, blocked/not-tested matrix, and NO-GO decision. The complete security audit was not executed because its required isolated sandbox and output setup were not available. No current-source defect was reproduced and no application code was changed.

## 2026-12-15 — Phase 7.1 QA environment and current-worktree checks

- Request: Establish isolated QA, execute functional coverage, and fix reproduced defects.
- Skills: `skill-router`, `testing-qa`, `rust-pro`, and `agent-browser` for test planning, Rust checks, and a read-only public browser pass.
- Result: Added `docs/qa/phase-7-1-functional-verification.md` and a public guide screenshot. Local MongoDB replica set was unavailable, so no synthetic fixture writes or database integration tests were run. Frontend check, 18 tests, build, Rust check, and 25 Rust unit tests passed. `cargo fmt --check` failed on pre-existing dirty source formatting. Current browser rendered three public guide cards. No application source fix was justified; beta remains NO-GO.

## 2026-12-16 — Phase 7.1B authenticated QA continuation

- Request: Execute authenticated Tourist, Guide, and Admin workflows against the isolated Phase 7.1A QA environment using the user-provided email for one Tourist account.
- Skills used: `skill-router`, `testing-qa`, `auth-implementation-patterns`, `rust-pro`, and `agent-browser`.
- Safety: Reconfirmed the writable loopback `impaexplore-rs` PRIMARY at port 27028 and database `impaexplore_qa`; frontend port 5184 and backend port 8001 used QA services. Siteverify and breached-password checks used controlled local mock responses; Resend auto delivery was disabled.
- Results: Registered and verified the Tourist through the browser/local signed link; tested role boundaries and ownership via API; approved a synthetic Guide application through the Admin browser; created, accepted, and cancelled a one-seat Joiners booking with Mongo seat-state checks. Exclusive repeat with the same idempotency key returned the same booking; premature completion and conflicting second acceptance returned 409. Headed Tourist navigation covered Bookings, Experiences, Favorites, Reviews, Settings, Guides, and Guided Tours; the last rendered after refresh. Headed Admin navigation covered Dashboard, Guide Applications, Guides, Destinations, Reports, Users, and Settings. A synthetic PNG profile photo passed local API upload/replacement/removal with physical private-storage checks; malformed and >5 MiB replacements returned 422 without changing the photo, and Admin upload returned 403. The headed Tourist form showed the selected-photo preview, accepted upload, and returned to empty after confirmed removal.
- Fixes: Made empty pickup/special-request fields and Guide Accept reason optional at the HTTP input boundary after reproducing rejected valid browser submissions. Excluded manual fixture helpers from the normal QA runner.
- Verification: Safety-gated Rust suite, `cargo check`, `cargo fmt --check`, frontend TypeScript check, 18/18 frontend tests, and production build passed. Full evidence and coverage gaps: `docs/qa/phase-7-1b-authenticated-functional-verification.md`.
- Release state: **NO-GO**. Admin login currently has no MFA challenge; gallery/experience photos and several protected workflows remain untested end to end. No live Resend or Cloudflare result is claimed.

## 2026-12-17 — Phase 7.1C Admin MFA

- Request: Fix password-only Admin access using mandatory TOTP, recovery codes, and full Admin API gating. The user provided an email and password for testing; only the email's existing disposable QA Tourist copy and its separate synthetic QA password were used. No supplied password was persisted or printed.
- Skills used: `skill-router`, `auth-implementation-patterns`, `rust-pro`, and `agent-browser`.
- Changes: Added encrypted MongoDB TOTP enrollment, atomic code replay prevention, hashed single-use recovery codes, five-attempt challenge lockout, session generation checks, password-reset revocation, local QR setup UI, and recovery regeneration in Admin settings. General login now rejects Admin credentials. Added `docs/security/admin-mfa.md` and isolated QA scripts.
- Evidence: Safety gate verified `impaexplore-rs` PRIMARY at 127.0.0.1:27028 and `impaexplore_qa`. Local API tests passed enrollment, pending-session denial, valid TOTP, replay rejection, recovery single use, and lockout. Headed browser completed setup and reached Admin dashboard after TOTP. Tourist and Guide QA accounts retained their own workspace access and could not access Admin APIs. Rust suite, format, frontend type check, 18 tests, and PWA build passed. See `docs/qa/phase-7-1c-admin-mfa.md`.
- Release state: **NO-GO**. Live provider verification, full security audit, infrastructure gates, and remaining authentication edge cases are open.

## 2026-12-17 — Phase 7.1C MFA edge-case continuation

- Reconfirmed the disposable `impaexplore-rs` PRIMARY at `127.0.0.1:27028` and `impaexplore_qa` before fixture mutation. No Atlas or production data was accessed.
- Expired one exact synthetic pending challenge in its QA session: challenge status returned 403 and the Admin API returned 401. Regenerated recovery codes: eight changed; an old code returned 422, a new code authenticated once, and its replay returned 422.
- Extended `backend/scripts/qa-admin-mfa-smoke.py` to authenticate two Admin sessions, change the synthetic password in one, and check that the other lost Admin access (200 before, 403 after). The fixture's original synthetic password hash was restored immediately after the check without logging it.
- Password-reset link revocation and legacy Admin-session migration remain untested dynamically. Release state stays **NO-GO**.
