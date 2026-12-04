# IMPAEXPLORE
## Project Development Plan — Local Tour Guide Marketplace for Impasug-ong, Bukidnon

**Tagline:** Discover Places. Meet Local Guides.  
**Document type:** Project and implementation plan  
**Version:** 1.0 — 4 December 2026  
**Platform:** Progressive Web Application (PWA)  
**Frontend:** React, Vite, TypeScript, Tailwind CSS  
**Backend:** Official Laravel Rust framework (Rust language)  
**Primary database:** MongoDB  
**Geographic scope:** Impasug-ong, Bukidnon, Philippines  
**Project ownership:** Independent marketplace; no implied LGU, Municipal Tourism Office, or DOT affiliation  
**Status:** Proposed development specification; not a claim of completed features

---

## 1. Executive Summary

ImpaExplore is a mobile-first, installable Progressive Web Application that helps tourists discover destinations and book experiences with independently registered and platform-approved local tour guides in Impasug-ong, Bukidnon. The platform connects tourists and guides; it does not present itself as the tour operator, payment processor, government tourism office, or accrediting authority.

Visitors may browse public destinations, guide profiles, galleries, reviews, pricing information, and published itineraries without creating an account. A tourist account is required for bookings, favorites, and verified reviews. Approved guides manage their own services, scheduled departures, availability, bookings, itineraries, and public profiles. Administrators manage guide applications, public content, reports, and security without having a general booking-oversight workspace.

The first release supports **Exclusive Tours** (private requests) and **Joiners Tours** (scheduled group departures with seat limits), selected or requested transportation (4×4, van, habal-habal, or none), pickup arrangements, special requests, and guide-specific booking policies. Payments occur directly between guides and tourists using external channels; the platform only records clearly labeled, guide-reported payment states.

### Desired outcomes

1. Make information about local experiences and guides accessible to guests.
2. Allow guides to publish transparent services, terms, and itineraries.
3. Give tourists a consistent way to request and manage tours.
4. Prevent seat overbooking and guide scheduling conflicts.
5. Support reliable communications, safety disclosures, and accountability.
6. Provide administrators with limited, auditable tools for content and user safety.

### Non-goals for MVP

No platform-managed online payments, no built-in chat, no admin booking-oversight panel, no mandatory app installation, no AI tour generator, no guaranteed live weather data, and no native iOS/Android app.

---

## 2. Scope, Principles, and Constraints

- **Location:** Only destinations and services legitimately associated with Impasug-ong; confirm actual jurisdiction and route access before publishing.
- **Business model:** A guide-discovery and booking-request marketplace. No commission or subscription model is assumed for MVP; monetization requires a separate approved policy.
- **Tour operator identity:** Guides and/or disclosed operators arrange and conduct tours. Platform verification must not be called governmental accreditation.
- **Guest first:** Public content must work without login.
- **Mobile first:** A responsive PWA with installability, public-content offline fallback, and accessible controls.
- **Transparency:** Prices, inclusions, fees, capacities, transport options, and cancellation policies must be explicit and versioned.
- **Data minimization:** Collect only what is operationally necessary and protect private records.
- **System integrity:** All booking states, capacity rules, access controls, and price calculations are enforced server-side.

---

## 3. Target Users and Permissions

| Role or state | Public discovery | Booking actions | Guide management | Content / moderation |
|---|---|---|---|---|
| Guest (not logged in) | Yes | No; prompt to log in/register | No | No |
| Tourist | Yes | Own bookings, favorites, eligible reviews, own reports | No | Report questionable content |
| Approved Guide | Yes | Assigned bookings and own tour departures | Own profile, tours, itinerary, calendar | Manage own public material only |
| Admin (single role) | Yes | **No routine booking oversight or direct confirmation** | Review guide applications/eligibility, suspend content | Destinations, experiences, guide approvals, reports, users, logs, system settings |

**Authorization rules:** Authentication checks and resource ownership checks are mandatory at the API layer. Tourist A cannot read Tourist B's booking; Guide A cannot access Guide B's departures or bookings. Administrator access to reports must reveal only the necessary evidence for the complaint, not general browsing of private booking data.

---

## 4. Information Architecture

### 4.1 Public website

Main navigation: **Home · Destinations · Experiences · Find Guides · About**.

Supporting pages: destination detail, experience detail, public guide profile, published itinerary, booking policy, contact/support, privacy notice, terms, safety information. Public pages are indexed where appropriate and do not require login.

### 4.2 Tourist workspace

- **My Bookings:** all requests, status, tour details, pickup/transport, payment state, cancellation/reschedule options.
- **Favorites:** saved destinations, guides, and experiences.
- **My Reviews:** eligible reviews tied to completed bookings.
- **Account Settings:** identity/contact, password/reset, consent, data requests, notification preferences.
- **Notifications:** accessible from workspace header; not necessarily a separate sidebar item.

### 4.3 Guide workspace — exactly three main sidebar items

1. **Dashboard:** pending/confirmed/completed counts, upcoming tours, availability calendar, recent requests, open/full/cancelled departures.
2. **Bookings:** requests, tourist communications outside the platform, approval/decline/cancellation, departures and seat management, external-payment tracking, reschedules, no-shows, participant transfers.
3. **My Profile:** tabs for Public Profile, Destinations & Services, Itineraries (within services), Photo Gallery, Social Media, and Settings.

No separate main sidebar links for settings, calendar, packages, or itineraries.

### 4.4 Admin portal

An isolated `/admin/login` and `/admin/dashboard`, separate layout and guards. Main sections: Dashboard, Guide Applications, Manage Guides, Manage Destinations, Manage Experiences, Reports, System Management (Users, Administrators, Roles & Permissions as applicable, System Logs, Settings).

**Explicit exclusion:** no Admin Booking Oversight page, generic bookings feed, routine booking emails to administrators, or admin override to confirm/cancel arbitrary bookings.

---

## 5. Public Catalog and Destination Content

Initial **candidate** destination/activity records, subject to verification before publishing:

- Impasug-ong Communal Ranch — scenic/cowboy and horseback experiences when offered by qualified providers.
- Panimahawa Ridge — guided hiking and applicable camping.
- CEDAR — forest and waterfall experiences; specific sites/access conditions must be verified.
- Mount Kulago — hiking.
- RotyPeaks Ridge Camp — camping/private facility; operator permission required.
- Pineapple Plantation ATV Adventure — permitted ATV excursions with an actual operator and authorized routes; do not present farms or trails as open to public access without authorization.

Each listing should include title, description, verified locale, photos with rights/consent, types of activities, guide associations, fees if independently verified, access requirements, last-verified timestamp, closure/restriction status, risk notices, and accurate source or operator attribution. Do not fabricate opening hours, pricing, contact numbers, operator approvals, or geographic coordinates.

Filters: destination, experience type, available tour type, activity, price basis when defined, offered transport, and scheduled departure date when applicable.

---

## 6. Guide Onboarding, Profiles, and Eligibility

### Guide application

Tourist applies to become a guide using `/apply-as-guide`. Admin reviews minimum identity details, experience, contact information, destination familiarity, relevant activity/transport/operator arrangements, and required evidence under a written platform policy. States: Draft, Submitted, Under Review, Changes Requested, Approved, Rejected, Suspended.

Only approved active guides can publish bookable services. Use accurate wording such as “Approved by ImpaExplore for platform participation,” **not** “DOT accredited” unless external official accreditation has actually been verified and specifically attributed.

### Public guide profile

Name, profile photo, biography, specialties, destinations/experiences, service cards, published itineraries, photo gallery, completed-booking reviews, public social links, and the **Message on Messenger** CTA. Guide enters Facebook and Messenger URLs manually; validate URL schemes and accepted hosts. Messaging takes place externally and is not proof of an ImpaExplore booking.

### Images

Limit each uploaded image to **5 MB** on frontend and backend. Prefer JPG, PNG, WebP; validate actual file signature, strip metadata as appropriate, use secure media storage and authorization. Proposed initial gallery limit: **20 images per guide**, configurable. Require publication permission for recognizable clients and provide takedown/reporting process.

---

## 7. Experience, Itinerary, and Departure Management

### Tour Experience

A reusable offering owned by an approved guide: title, description, associated destinations, category, activity eligibility, available tour types, pricing model, availability rules, inclusions/exclusions, what to bring, transport, cancellation/payment policy, linked itinerary, and publication state.

### Tour Itinerary

Guides can create draft/published single- or multi-day schedules with ordered activities, estimated times, pickup/meeting point, locations, transport arrangement, important notes, and inclusions/exclusions. Public guests view current published versions.

**Version control:** Every accepted booking stores the itinerary/policy snapshot or immutable version. A guide's later edit cannot silently overwrite accepted arrangements. Material changes (tour date, meeting point/time, destination, major services, fees) trigger notifications and may require tourist consent.

### Tour Departure

A dated, guide-owned occurrence of a tour. For Joiners: scheduled date/time, Manila timezone display, min/max seats, reservation cutoff, availability, pickup/transport details, itinerary/policy snapshot, and departure status. An Exclusive confirmation similarly occupies the guide's calendar, even though no shared seats are sold.

Recommended departure states: Draft, Open, Full, Closed, Completed, Cancelled, Rescheduled. Individual tourist bookings use their **own** lifecycle.

---

## 8. Booking Types and User Journey

### 8.1 Exclusive Tour

Tourist selects a guide/experience, requests a date and party size, chooses offered transportation, provides pickup preference and optional special requests, views itinerary and policies, then submits a request. Guide accepts, proposes changes, or declines. Confirmation depends on the guide's disclosed payment requirements.

Pricing may be per group/package and should be displayed as an actual offered rate or “Quote required,” not invented.

### 8.2 Joiners Tour

Guide publishes a dated departure with price per person, minimum/maximum seats, cutoff, meeting point, and policies. Tourist selects an existing departure and seat quantity. The backend checks availability atomically and records a pending request/temporary hold as defined by the booking policy.

Display remaining seats and whether a pending request actually holds seats. Multiple tourist bookings share **one** departure.

### Booking inputs

- Experience and chosen guide
- Tour type: Exclusive / Joiners
- Desired date (Exclusive) or scheduled departure (Joiners)
- Number of participants and only necessary participant details
- Transportation request: 4×4, van, habal-habal, or none
- Pickup: designated location, requested pickup, or arrange later
- Special requests (short text, e.g. 500 characters; avoid unnecessary sensitive data)
- Review of published itinerary, total/estimated price, inclusions/exclusions, reservation/cancellation terms
- Explicit acknowledgment of terms and the policy version accepted

### Booking statuses

Suggested: Pending, Accepted Awaiting Payment, Confirmed, Completed; exception states Declined, Expired, Cancelled, Reschedule Pending, No-Show. Keep **payment status** separate.

### Guide calendar rule

**One confirmed tour per guide per Asia/Manila calendar date.** Multiple confirmed joiners bookings on the **same** tour departure count as one tour. Multi-day tours occupy every affected local calendar date. A newly confirmed Exclusive Tour conflicts with a separate Joiners departure on the same guide/date.

---

## 9. Capacity, Holds, Expiration, and Concurrency

1. Calculate `confirmedSeats`, valid `heldSeats`, and `remainingSeats` for each Joiners departure.
2. A booking for multiple people consumes that many seats.
3. Pending bookings are not guaranteed seats unless backed by a valid hold.
4. Each hold has a configurable expiration; expired/declined/cancelled holds release seats exactly once.
5. Block over-capacity confirmation even under concurrent requests.
6. Use idempotency keys on booking requests and status-change operations.
7. Close/full/reopen a departure only according to availability, cutoff, and operator policy.
8. Auto-expire requests/holds with idempotent scheduled jobs and audit events.
9. Do not double-book a guide across distinct departures, including multi-day conflicts.

**MongoDB implementation requirement:** Use MongoDB sessions and transactions for multi-document state changes where appropriate, with a replica set or suitable managed cluster. Where a single departure document can act as the authoritative counter, use atomic conditional updates with concurrency-safe predicates; do not use read-then-write counts without locking/transactional protection. Test simultaneous last-seat requests, cancellation/release, retry/idempotency, and failed transaction recovery.

---

## 10. Guide-specific Prices, External Payments, and Policies

**No online checkout/payment processing in the MVP.** Guides collect funds using disclosed external methods; ImpaExplore does not custody or independently confirm money.

Each guide sets the amount and rules for their own service. The earlier **₱500 reservation fee is an example, not a platform-wide default**. Guides may specify reservation/deposit amount, price model, payment method, remaining-balance deadline, accepted transfers, cancellation windows, organizer cancellations, and minimum joiners thresholds.

Payment states: Unpaid, Awaiting Guide Verification, Deposit Reported Paid, Partially Reported Paid, Fully Reported Paid, Disputed. Display **“Guide-reported”** consistently. Tourists may report a deposit; guides manually verify evidence sent via external Messenger and record a redacted payment reference, date, amount, and verifier. Do not store bank/card credentials or require receipts on the public website.

When a guide changes payment instructions or Messenger links, log the change and show a warning to affected bookings. Preserve accepted policy/contact snapshots rather than silently replacing them.

Before launch, obtain appropriate legal review of cancellation clauses, especially non-refundable deposits and 100% late-cancellation fees; do not treat every example clause as automatically enforceable.

---

## 11. Cancellations, Rescheduling, Transfers, No-shows, and Disputes

Distinct causes include tourist cancellation, guide/operator cancellation, weather, restricted/closed destination, insufficient Joiners participants, and documented extraordinary events.

Store initiator, reason, date/time, affected seats, accepted policy snapshot, guide-reported refund/reschedule resolution, tourist acknowledgment or objection, and notification history.

- **Organizer cancellation:** Require a clearly disclosed refund/rescheduling resolution process; do not automatically forfeit the tourist's deposit.
- **Joiners threshold failure:** Guide can cancel or propose another departure. Affected tourists must agree to any transfer of booking/payment.
- **Reschedule:** Proposal → tourist accepts/rejects → backend checks capacity/calendar → commit changed booking/departure; preserve historical versions.
- **Participant transfer:** Allowed only according to guide-specific policy and approval, with identity minimization and no duplicate seats.
- **No-show:** Record evidence/reason, guide-reported status and tourist dispute channel.
- **Complaints:** Tourist can report suspected fraud, unsafe operations, inappropriate content, non-verified payment, or no-show. Admin handles the **report** with limited evidence; cannot browse/modify arbitrary bookings through an oversight system.

---

## 12. Transportation, Pickup, and Safety

Transportation choices depend on the guide/departure's actual offerings: 4×4, van, habal-habal, or none. Indicate whether the transport is included, separately priced, or quote-required. Validate passenger capacity and booking consistency. For Joiners, shared transportation may be fixed per departure rather than freely configurable.

Display confirmed meeting point, date, time, guide contact, and safe access instructions. Tourists can request pickups, but those requests are not guaranteed until approved by the guide.

For applicable experiences add basic emergency contact instructions, operator and equipment requirements, age/access restrictions if supported by the provider, weather/access caveats, and destination closure/restriction controls. The platform should not claim it operates emergency rescue services. Do not make unsupported guarantees about route or activity safety.

---

## 13. Notifications and Communication

Send both **tourist and assigned guide** email and in-app notifications for booking request, acceptance, confirmation, decline, expiration, cancellation, reschedule, payment-record updates, material itinerary/pickup changes, and completion. Reminder messages may be added after core reliability is tested. Do not notify admins about routine bookings.

Use a durable notification/outbox collection or equivalent integration, idempotent event keys, retries with backoff, failure state, and delivery diagnostics. Email delivery failures must not reverse valid booking transactions. Provide authenticated deep links and avoid exposing sensitive participant data in messages. Configure domain SPF/DKIM/DMARC and test provider behavior.

Primary guide-tourist chat remains external via guide-maintained Messenger link. No in-app chat is required for launch.

---

## 14. Reviews, Moderation, and Trust

Reviews may be submitted only by tourists with eligible completed bookings; one reviewed experience per eligible booking under a defined policy. Prevent guides from submitting synthetic reviews or reviewing themselves. Moderate abusive or privacy-infringing content without silently editing opinions. Show review date, rating, and appropriate public attribution.

Admin Reports supports complaints against profiles, listings, galleries, reviews, and relevant safety/payment issues, with a clear status workflow: Open, Under Review, Action Taken, Resolved, Closed. Limit evidence visibility; log all moderation actions and retain an appeal/contact procedure.

---

## 15. Technical Architecture

```text
Guest / Tourist / Guide / Admin
             |
        React PWA
     (Vite + TypeScript)
             |
       HTTPS REST API
             |
       Laravel Rust
     /     |       \
 Auth   Domain     Workers
         Logic    (mail/jobs)
          |          |
       MongoDB   Email Provider
          |
    Secure object storage for images (separate service)
```

### Frontend

React + Vite + TypeScript + Tailwind. React Router or equivalent routing; explicit public/authenticated layout separation, accessible controls, mobile-first cards and booking forms, coherent empty/loading/error states. PWA via vite-plugin-pwa/Workbox; cache appropriate public content only. No offline booking success claims or caching of authentication, private booking records, identity documents, payment records, or admin responses.

Brand defaults: forest green `#1B5E20`, warm gold `#CA8A04`, off-white `#FAFAF8`; clean typography, generous whitespace, responsive layouts.

### Backend

Official **Laravel Rust** (not PHP Laravel and not an unofficial similarly named Rust framework). Use native Rust handlers, middleware, authentication, authorization, queues, and validation as confirmed in version-matched official docs. Separate public vs protected API endpoints, typed payloads, resource ownership, input validation, rate limiting, audit logs, and secure error responses.

### MongoDB integration — mandatory feasibility gate

As of 4 December 2026, Laravel Rust is newly in beta. **Native MongoDB ORM support has not been verified** from official Laravel Rust database documentation. The PHP Laravel `mongodb/laravel-mongodb` Composer package is **not a Rust integration**.

Plan to use the maintained **MongoDB Rust driver** inside a dedicated infrastructure/repository module, only after a working connectivity/CRUD/transaction spike is tested against the target Laravel Rust release. Domain services should access a repository abstraction rather than assuming Laravel Rust's SQL model APIs work with MongoDB. Validate Rust crate compatibility with the exact framework/toolchain version. MongoDB remains the chosen primary store; do not silently switch to PostgreSQL.

**Go/no-go integration spike must demonstrate:** app startup; connection pool and fail/restore; create/read/update; unique indexes; MongoDB replica-set transactions (or verified managed equivalent); atomic conditional capacity update; expired holds; and isolated integration tests. If blocked by framework incompatibility, document the exact blocker and options before beginning extensive business-layer work.

### Supporting services

- MongoDB Atlas or securely configured MongoDB replica set
- Email provider with durable retry queue/outbox
- S3-compatible image storage or Cloudinary (provider choice still open)
- Optional Redis for cache/coordination only if justified; not a hidden second source of truth
- HTTPS reverse proxy, environment secret management, centralized logs and monitoring

---

## 16. Suggested MongoDB Collections and Indexing

| Collection | Purpose | Critical indexes / notes |
|---|---|---|
| `users` | Tourist/guide/admin accounts | unique normalized email; role/state; verified timestamps |
| `guide_applications` | Evidence and approval history | applicant, review state; restricted evidence refs |
| `guide_profiles` | Public guide information | unique slug, owner ID, status |
| `destinations` | Verified local places | slug, publication/closure status; geographic index only if actual coordinates verified |
| `experiences` | Reusable tour offerings | guide ID, published state, destination refs |
| `itineraries` / `itinerary_versions` | Schedule drafts and immutable versions | experience ID and version |
| `tour_departures` | Scheduled joiners/private tour occupancy | guide ID, local date range, status; concurrency version/seat counts |
| `bookings` | Tourist booking lifecycle | tourist ID, guide ID, departure ID, status, idempotency key |
| `seat_holds` | Temporary capacity allocations if modeled separately | departure, expiry, state; indexes; TTL only after explicit state reconciliation |
| `booking_policy_versions` | Agreed rules and snapshots | guide, experience, version, effective date |
| `payment_records` | External guide-reported payment history | booking ID and limited reference; no financial credentials |
| `booking_change_proposals` | Rescheduling/material terms approvals | booking ID, response state |
| `reviews` | Eligible client feedback | unique booking+review policy, moderation state |
| `favorites` | Tourist saved items | unique user+target |
| `reports` | Complaints/abuse/safety | status, subject, restricted evidence |
| `notifications` / `notification_outbox` | In-app and durable email events | user ID, delivery state, dedupe key |
| `audit_logs` | Security and privileged actions | event time, actor, action; retention policy |

**Design guidelines:** Prefer references for changing, shared records; embed compact immutable booking snapshots (price/policy/itinerary version) as appropriate. Declare indexes explicitly. Define currency amounts as minor units (centavos) or exact decimal representation; never binary floating point for financial calculations. Timestamps stored in UTC; guide-date scheduling computed in `Asia/Manila`.

MongoDB TTL deletion alone is **not** a reliable booking release workflow: mark/release expired holds through idempotent jobs and use TTL only for safely disposable artifacts after durable state reconciliation.

---

## 17. Proposed REST API Areas

Actual route syntax must follow the installed Laravel Rust version. The following are **logical contracts**, not claims about generated code:

**Public**
- `GET /api/v1/destinations`, `GET /api/v1/destinations/{slug}`
- `GET /api/v1/experiences`, `GET /api/v1/experiences/{slug}`
- `GET /api/v1/guides`, `GET /api/v1/guides/{slug}`
- `GET /api/v1/experiences/{id}/departures`
- `GET /api/v1/experiences/{id}/itineraries/published`

**Authentication and Tourist**
- Register/login/logout/verify email/reset password/session identity
- Own bookings (create/read/cancel/accept reschedule/report payment)
- Favorites, eligible reviews, notifications, account/privacy requests, reports

**Guide (approved + owner checks)**
- Dashboard summary, calendar and availability
- Own profile/services/itineraries/gallery/social links
- Departure create/update/cancel, booking respond/confirm/complete/no-show
- Guide-reported payment records, reschedule proposals, seat capacity

**Admin (isolated + least privilege)**
- Guide application review and guide-account moderation
- Destination/experience publication and closure controls
- Report triage and restricted evidence viewing
- User security actions, System Logs and Settings
- **No generic bookings list or admin booking status override**

Use a documented API schema, consistent validation errors, authentication/authorization guards, idempotency keys for write operations, and pagination for public searches and private lists.

---

## 18. Security, Privacy, and Compliance

- HTTPS, secure sessions/tokens, email verification, password-reset flow, throttling and appropriate MFA for Admin.
- Server-enforced role, ownership, and resource-level authorization; no reliance on frontend route guards alone.
- File upload cap and signature validation, secure storage, no executable uploads, media consent and takedown.
- Do not expose private guide application files, booking participant contact details, or complete transaction references publicly.
- Document privacy notice, purpose and lawful basis of processing, retention periods, deletion/access-request procedures, incident escalation, backups and restore drills.
- Assess Philippine Data Privacy Act obligations and seek professional review of consumer-policy and guide/operator requirements before production.
- All admin moderation and security-sensitive guide changes go into audit logs, without secrets or unredacted identity evidence.
- If using third-party geocoding, email, analytics, or image vendors, disclose their data handling and configure access appropriately.

---

## 19. PWA and UI/UX Acceptance Requirements

- Responsive from small phones to desktop; test at least 320, 375, 768, 1024, and 1440 px.
- Public browse without login; install prompt does not block browsing.
- Clear booking choice: Exclusive vs Joiners.
- Joiners departure card shows schedule, price per person, min/max participants, remaining seats and actual hold/confirmation status.
- Exclusive tour booking uses a requested date/party size and clearly labels quote-required services.
- Transport choices only when offered; pickup and extra charges reviewed before request.
- Every published service displays inclusions/exclusions, itinerary, guide terms, and safety notes.
- No deceptive success states: “Request sent” is not “Confirmed”; “Payment reported” is not “Verified.”
- Guide dashboard calendar distinguishes pending requests, held seats, confirmed tours and unavailable dates.
- Accessible forms, keyboards, semantic labels, high-contrast indicators, confirmation dialogs, loading/error/empty states.
- Service worker must exclude private APIs and protected pages from public cache.

---

## 20. Implementation Roadmap

| Phase | Workstream | Deliverable and exit criteria |
|---|---|---|
| **0 — Feasibility** | Install pinned Laravel Rust version; integrate official MongoDB Rust driver; test CRUD, transactions and capacity updates | Working test backend connected to MongoDB, documented dependencies and integration results |
| **1 — Foundations** | React PWA, Laravel Rust API, env/secrets, auth and user roles | Public home and protected accounts; role authorization tested |
| **2 — Marketplace catalog** | Destinations, experiences, guide applications/profiles, media, social links | Guest can browse published verified content; admin can approve/suspend guides |
| **3 — Tour publishing** | Guide services, itinerary builder/versioning, departures, guide calendar | Approved guide can publish bookable offerings and scheduled Joiners departures |
| **4 — Bookings and capacity** | Exclusive and Joiners flows, atomic seats, holds, conflicts, expirations, pickup | Concurrent last-seat and date-conflict tests pass |
| **5 — Operations** | External payments, cancellation, reschedule, refunds/transfer resolution, notifications | Status transitions, snapshots, and email retries verified |
| **6 — Trust and administration** | Reviews, reports, safety closures, privacy requests, logs, account protection | Moderation and role boundaries verified; no admin booking oversight |
| **7 — Release readiness** | E2E/regression/security/accessibility tests, backups, deployment, legal review | Deployment checklist signed off with known limitations |

### Suggested MVP release gate

Launch only after real MongoDB integration has been proven, guide applications and authorization work, joiners concurrency tests pass, cancellation/payment terms are explicit, public listings are reviewed, privacy/security operations are ready, and successful production-like backup restoration has been tested.

---

## 21. Verification and Quality Assurance

**Unit tests:** price/fee parsing, state transitions, policy snapshots, booking expiration, date range calculations, inclusion/exclusion rules.

**Integration tests:** authentication/ownership, MongoDB repository operations, transaction behavior, queue failure/retry, guide suspension, itinerary versions.

**Concurrency tests:** two simultaneous requests for the last seat, overlapping multi-day guide tours, duplicate submissions, cancelled holds/expiry races.

**End-to-end tests:** guest→guide discovery→exclusive request; tourist→joiners scheduled seats→guide response→external-payment state→confirmation; weather closure and reschedule; completed booking→review; reported abuse→limited admin response.

**Security tests:** IDOR/BOLA, unauthorized guide-admin routes, brute force/rate limiting, malicious file uploads, script injection in special requests, PWA cache leakage.

**Operations:** queue retries, cold start, database outage, notification delivery failure, monitored error event, backup restore and incident rehearsal.

Record actual results; never invent passed test cases, completed modules, tour data, prices, or guide credentials.

---

## 22. Risk Register

| Risk | Impact | Mitigation |
|---|---|---|
| Laravel Rust beta API changes | High | Pin tested framework/toolchain; version-matched docs; early smoke tests |
| No proven native Laravel Rust + MongoDB integration | Critical | Phase 0 Rust driver spike and repository abstraction; block booking work until verified |
| Concurrent Joiners overbooking | Critical | Atomic conditional update/transaction, idempotency, concurrency tests |
| External-payment fraud or redirection | High | Verify guide contacts, preserve payment-instruction snapshots, report channel, visible warnings |
| Guide/transport eligibility uncertainty | High | Admin review and operator verification before listing |
| Weather/access disruption | High | Closure status, alerting, rescheduling/refund procedures |
| Privacy breach | Critical | Minimize personal data, access controls, private storage, incident processes |
| Incorrect destination access/location information | High | Verify each listing and periodically update the last-verified date |
| Email delivery failures | Medium | Durable outbox and retries with in-app history |
| PWA caching sensitive records | High | Public-only caching policies and offline security tests |

---

## 23. Open Decisions (Do Not Fabricate)

1. Will ImpaExplore eventually charge commission/subscription/listing fees? **Not decided.**
2. Exact guide identity/qualification documents and verification criteria. **Requires legal and operational review.**
3. Default booking request and seat-hold duration. **Configurable; value not yet approved.**
4. Whether guides may choose no-deposit confirmation for particular experiences. **Supported as policy option, default not decided.**
5. Specific legal cancellation penalties/refund wording. **Requires qualified review.**
6. Image-storage and email-delivery provider. **Pending selection.**
7. Exact MongoDB deployment (Atlas vs self-hosted replica set) and backup provider. **Pending selection.**
8. Actual guide fees, schedules, operator permissions and venue access conditions. **Must be collected from real providers.**
9. Whether a tourist can hold seats before guide acceptance, and length of hold. **Needs explicit business rule.**
10. Supported booking party size and participant consent/emergency fields by activity. **Determine by actual operations.**

---

## 24. Official Documentation and Research Notes

Primary sources checked on **4 December 2026**:

- Laravel. (2026, December 1). *Introducing Laravel Rust*. https://laravel.com/blog/introducing-laravel-for-rust
- Laravel. (2026). *Laravel Rust: Database*. https://laravel.com/rust/docs/database
- Laravel. (2026). *Laravel for Rust framework repository*. https://github.com/laravel/rust-framework
- MongoDB. *Rust driver documentation*. https://www.mongodb.com/docs/drivers/rust/current/
- Laravel. *MongoDB integration for Laravel PHP*. https://laravel.com/php/docs/mongodb — **not applicable as a Rust driver**.

**Source qualification:** Laravel Rust's December 2026 beta introduction and official Rust database documentation have been checked. The specific official native MongoDB ORM capability for Laravel Rust has **not** been established, so direct driver integration remains a required feasibility test, not a completed integration. Do not substitute MongoDB-PHP instructions for the Rust backend.

---

## 25. Immediate Next Actions

1. Create the repo with separate `frontend/`, `backend/`, `docs/`, `infra/`, and `scripts/` directories.
2. Run the official Laravel Rust installer using the current version-matched documentation; do not fake generated application files.
3. Complete the **Laravel Rust + MongoDB integration spike** and commit verified tests.
4. Define the role/ownership policy and typed API request/response conventions.
5. Implement public destination/guide data models, then guide applications and publishing.
6. Implement tour departures, booking snapshots and concurrent Joiners capacity before financial-status features.
7. Add external payment reporting, cancellation/reschedule operations, notifications and trust/reporting workflows.
8. Perform acceptance and security testing before claiming readiness.

**Planning decision:** ImpaExplore is a **React PWA + official Laravel Rust API + MongoDB marketplace**. Public discovery is open to guests, guides control their own bookings and profiles, and administrators manage trust/content/security without a general booking-oversight role.
