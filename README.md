# ImpaExplore

ImpaExplore is an independent tourism discovery and guide-request Progressive Web App for Impasug-ong, Bukidnon. It connects visitors with curated destinations, approved local guides, published itineraries, and guide-run tours. It is not affiliated with the LGU, Municipal Tourism Office, or Department of Tourism.

## Background

ImpaExplore was created to give visitors one place to discover trips around Impasug-ong and connect with local guides. Tourists can explore published destinations and tour details before requesting a booking, while guides manage their own services, schedules, and requests. The platform supports the planning and booking process; guides and tourists arrange payments directly.

> **Status:** The application is under active development and is not ready for public launch. The repository does not contain verified live guides, destinations, itineraries, prices, or tour inventory. Publishing real listings requires review and confirmation by the relevant local operators.

## What is implemented

### Public discovery

- Browse published destinations and tours, and search approved guides by name, specialties, destination, activity, tour type, transport, published price, verified client rating, and open departure date. The guide directory supports sorting and server-side pagination.
- Open listing detail pages with related experiences, guide profiles, itineraries, transportation details, and visitor information where available.
- View published guide itineraries, completed-booking reviews, and destination advisories or temporary closures.
- Submit content reports and begin tour requests from published offers.
- Install the PWA. Its service worker precaches the public application shell; it does not cache API responses or private workspace pages.

### Tourist accounts and bookings

- Register and sign in, verify an email address, request a password reset, and manage account details.
- Request either an **Exclusive** private tour or seats on a scheduled **Joiners** departure.
- Review itineraries, prices, transportation options, and versioned guide policies before submitting a request.
- Track booking and payment states separately; cancel, respond to a reschedule proposal, request a participant transfer, report an external payment, and raise a booking dispute.
- View notifications, submit reports, and review eligible completed tours.
- Save approved guides to account-scoped MongoDB favorites. Destination and tour favorites remain in this browser's `localStorage` and do not sync across devices.

### Guide workspace

The guide workspace has three main sections: **Dashboard**, **Bookings**, and **My Profile**. Guides can manage their calendar and availability, booking requests, transportation and booking policies, tour offers, scheduled Joiners departures, itineraries, profile and social links, and photo gallery.

Guide onboarding starts with an application. Platform administrators review applications and control guide profile approval and publication. Approval is platform participation review; it is not government accreditation.

### Admin portal

Administrators can review guide applications, manage guide profiles and destination/experience listings, publish destination safety restrictions, and moderate content and user reports. The admin portal is intentionally not a general booking-management console: administrators do not have controls to confirm, cancel, or alter arbitrary bookings.

## Booking and trust boundaries

- ImpaExplore does **not** collect, hold, or process tour payments. Tourists and guides arrange payment directly; payment records in the app are reported by a tourist or guide and are not independently verified by the platform.
- Booking state and external-payment state are separate. A reported payment does not itself confirm a booking.
- Booking writes use MongoDB transactions for seat holds, capacity, and guide calendar locks. MongoDB must run as a replica set (or compatible transaction-capable cluster).
- Dates and calendar rules use Philippine local time (`Asia/Manila`); timestamps and expiry deadlines are stored in UTC.
- Email delivery uses a MongoDB outbox and Resend integration. The web process attempts delivery; `notifications:work` handles backlog and retries. Both need valid Resend configuration to send email.
- Authentication forms use Cloudflare Turnstile with server-side verification, CSRF protection, and rate limits. Passwords must meet the configured complexity policy and are screened against the Pwned Passwords range API; only a hash prefix is sent to that service.
- Guide gallery uploads require configured S3-compatible storage and a trusted public image URL.

## Routes

| Area | Pages |
| --- | --- |
| Public | `/`, `/about`, `/destinations`, `/destinations/:slug`, `/experiences`, `/experiences/:slug`, `/guides`, `/guides/:slug`, `/itineraries`, `/reviews` |
| Authentication | `/login`, `/register`, `/admin/login`, `/forgot-password`, `/reset-password/:token`, `/verify-email` |
| Guide onboarding | `/apply-as-guide` |
| Booking | `/book/:slug` |
| Tourist workspace | `/tourist/dashboard`, `/tourist/guides`, `/tourist/bookings`, `/tourist/experiences`, `/tourist/experiences/create`, `/tourist/tours`, `/tourist/tours/:slug`, `/tourist/tours/:slug/book`, `/tourist/favorites`, `/tourist/reviews`, `/tourist/settings` |
| Guide workspace | `/guide/dashboard`, `/guide/bookings`, `/guide/profile` |
| Admin portal | `/admin/dashboard`, `/admin/applications`, `/admin/guides`, `/admin/destinations`, `/admin/experiences`, `/admin/reports`, `/admin/users`, `/admin/settings` |

Guide profile sections include public profile, destinations and services, itineraries, photo gallery, social media, and account settings.

## Technology and architecture

- **Frontend:** React 19, TypeScript, Vite, Tailwind CSS, React Router, Vitest, and `vite-plugin-pwa`.
- **Backend:** Laravel for Rust (the Rust framework, not PHP Laravel), Rust 2024 edition, and the official MongoDB Rust driver.
- **Database:** MongoDB stores marketplace data, accounts, sessions, cache, bookings, and notification history. The generated framework SQL configuration and migrations remain in the backend scaffold; they are not the marketplace data store.
- **External services:** Resend for outbound email, Cloudflare Turnstile for anti-bot checks, and S3-compatible object storage for guide gallery images.

The standalone PWA is in `frontend/`; the API and background commands are in `backend/`. During frontend development, Vite proxies `/api` to the backend at `http://127.0.0.1:8000`. A production deployment must provide an equivalent HTTPS routing setup and secret management; deployment infrastructure is not included here.

The backend follows Laravel for Rust's Rust project layout rather than PHP Laravel's directory names:

```text
backend/
├── src/                 # Rust application, routes, handlers, services, and config
├── database/            # Migrations, schema, and seeders
├── public/              # Static assets
├── resources/
│   ├── css/
│   ├── js/              # Inertia/Vite page assets for the backend
│   └── views/
├── storage/
└── tests/
frontend/                # The standalone ImpaExplore PWA
```

`backend/resources/js/` is intentionally present for the backend's Inertia/Vite pages; it is not the source folder for the standalone PWA. Rust application code belongs in `backend/src/`, the Rust equivalent of PHP Laravel's `app/`.

## Run locally

### Prerequisites

- Rust/Cargo 1.99 or later.
- Node.js `^22.18.0`, `^24.11.0`, or `>=26.0.0`, with npm.
- MongoDB configured as a replica set. The example URI uses replica set `impaexplore-rs` at `127.0.0.1:27027`.
- Cloudflare Turnstile keys for registration, sign-in, and password recovery forms.

### 1. Configure and run the backend

```sh
cd backend
cp .env.example .env
cargo run --bin backend -- key:generate
```

Set `MONGODB_URI`, `MONGODB_DATABASE`, and `FRONTEND_URL` in `backend/.env`. Use a unique `APP_KEY` and keep all credentials out of Git. Do not rely on the generated PostgreSQL settings for marketplace data.

Start the API:

```sh
cargo run --bin backend -- serve --port 8000
```

The health endpoint is `http://127.0.0.1:8000/up`. Public and authenticated API routes are under `/api/v1`; the frontend dev server proxies API requests to this backend.

### 2. Configure and run the PWA

In another terminal:

```sh
cd frontend
cp .env.example .env
npm install
npm run dev
```

Set `VITE_TURNSTILE_SITE_KEY` in `frontend/.env`, and set the matching private `TURNSTILE_SECRET_KEY` and `TURNSTILE_EXPECTED_HOSTNAME` in `backend/.env`. The backend fails closed if Turnstile is unavailable or invalid, so auth forms will not work until valid keys and hostname settings are configured.

Open `http://localhost:5173`. On PowerShell, use `Copy-Item .env.example .env` instead of `cp`.

### 3. Run background workers

Run the booking-expiration worker in a separate `backend/` terminal:

```sh
cargo run --bin backend -- bookings:work
```

For Resend delivery retries and queued notification processing, configure the sender and webhook values in `backend/.env`, then run:

```sh
cargo run --bin backend -- notifications:work
```

See [form-security setup](docs/security/form-security.md) and [notification setup](docs/operations/notifications.md) for provider configuration. In a deployed environment, run required workers under a process manager and monitor their failures.

### Optional: promote an administrator

Only an existing, active, email-verified account can be promoted:

```sh
cargo run --bin backend -- accounts:make-admin user@example.com
```

This command does not create an account or bypass email verification.

### Seed the requested guide accounts

From `backend/`, run the idempotent command with the three guide email addresses in this order: Yanrey Estrada, Sheila Mae Labadia, Fernan Ray.

```sh
cargo run --bin backend -- guides:seed-accounts yanrey@example.com sheila@example.com fernan@example.com
```

The command creates guide-role accounts and private draft profiles. It writes newly generated one-time passwords to an owner-readable file under `backend/storage/app/`, which Git ignores. Deliver those passwords privately, then delete the file. Guides must sign in and verify their email addresses. Their profiles remain unpublished until they provide real details and an administrator reviews them. Rerunning the command preserves existing accounts, passwords, and profiles.

## Checks and tests

Run frontend checks from `frontend/`:

```sh
npm run check
npm test
npm run build
```

Run backend checks from `backend/`:

```sh
cargo fmt --check
cargo check --bin backend
cargo test
```

The booking integration test runs during `cargo test` and requires `MONGODB_URI` to point to a disposable MongoDB replica set. Additional tests marked ignored require `MONGODB_TEST_URI`. Run the full suite serially and only against a test database, for example:

```sh
MONGODB_URI='mongodb://127.0.0.1:27027/?replicaSet=impaexplore-rs' \
MONGODB_TEST_URI='mongodb://127.0.0.1:27027/?replicaSet=impaexplore-rs' \
  cargo test -- --include-ignored --test-threads=1
```

## Repository layout

```text
backend/
  src/
    config/               Runtime configuration
    console/              Admin, booking, and notification commands/workers
    http/                 Handlers and middleware
    models/               Laravel Rust models
    routes/               Web, API, and webhook registration
    services/              MongoDB, auth, catalog, booking, safety, and notification logic
  database/               Framework migrations and schema scaffold
  resources/              Inertia/Vite assets for the backend's framework pages
  tests/                  Backend integration and security tests

frontend/
  src/
    components/
      auth/                Authentication components
      booking/             Public booking components
      public/              Public marketplace components
      shared/              Reusable UI primitives
    layouts/               Dedicated Admin shell plus Tourist/Guide workspace layouts
    pages/
      admin/               Admin-specific unauthorized and not-found pages
      auth/                Authentication and verification pages
      booking/             Booking request flow
      guide/               Guide application flow
      public/              Public catalog and marketplace pages
    routes/                Client-side route definitions
    workspaces/
      admin/               Admin Portal pages and modules
      booking/             Shared booking workspace modules
      guide/               Guide workspace pages and modules
      tourist/             Tourist workspace pages and modules
      shared/              Shared workspace components
    lib/                   Auth, validation, booking, and navigation helpers

docs/
  architecture/           Architecture and feasibility
  booking/                 Booking model and concurrency rules
  operations/              Worker, notification, and operations guides
  security/                Form and bot-protection guidance
  ui-audits/               UI audit reports
  development/             Project task log
```

Public pages use `site-container`, while Tourist, Guide, and Admin content uses `workspace-container`; both share responsive gutters and a 112rem (1792px) maximum width from `frontend/src/styles.css`. Listing and gallery cards use a shared content-aware grid that adjusts to the available width. Text-heavy About content uses the narrower `reading-container`, and workspace sidebars become persistent at 1024px to preserve tablet content width.

## Project documentation

- [Project development plan](ImpaExplore_Project_Development_Plan.md) — proposed scope and release gates; it is not a claim that every planned feature is complete.
- The REST routes are defined in `backend/src/routes/api.rs`, `backend/src/routes/web.rs`, and `backend/src/routes/webhooks.rs`. There is no checked-in OpenAPI specification yet.
- [MongoDB and Laravel Rust feasibility](docs/architecture/phase-0-feasibility.md)
- [Booking model and concurrency rules](docs/booking/phase-3-booking.md)

## Admin Portal route contract

The Admin route inventory and navigation are centralized in `frontend/src/lib/adminRoutes.ts`; protected routes are nested under the dedicated `AdminLayout` in `frontend/src/routes/Routes.tsx`.

| Page | Route |
| --- | --- |
| Admin sign in | `/admin/login` |
| Forgot password | `/admin/forgot-password` |
| Reset password | `/admin/reset-password` (email and reset token query parameters) |
| Email verification | `/admin/verify-email` |
| Dashboard | `/admin/dashboard` |
| Guide Applications | `/admin/guide-applications` |
| Manage Guides | `/admin/guides` |
| Manage Destinations | `/admin/destinations` |
| Manage Experiences | `/admin/experiences` |
| Reports | `/admin/reports` |
| System Management | `/admin/system` (redirects to Users) |
| Users | `/admin/system/users` |
| System Settings | `/admin/system/settings` |
| Access denied / not found | `/admin/unauthorized` / `/admin/not-found` |

Destination and experience creation/editing and application/report review currently use in-page forms or dialogs, so separate detail routes are not registered. Administrator management, role editing, and system logs are not implemented and are not linked. Booking Oversight is intentionally excluded. Admin API authorization remains enforced in the Laravel Rust handlers independently of frontend route guards.
- [Transportation and external payment operations](docs/operations/phase-4-operations.md)
- [Notifications, reviews, and safety operations](docs/operations/phase-5-operations.md)
- [Form security and Turnstile](docs/security/form-security.md)
- [Resend notification setup](docs/operations/notifications.md)
- [UI audit and responsive verification](docs/ui-audits/phase-6-ui-audit.md)
- [Development task log](docs/development/task-log.md)

## Release limitations

This repository is not production-ready. It contains no production deployment or infrastructure configuration, no verified live marketplace inventory, and no online payment processing. Before launch, configure and verify the email sender, Turnstile, object storage, replica-set backups and recovery, production monitoring, legal policies, and worker supervision. Complete independent security/privacy review and test PWA behavior on real devices. Never use real customer data or bookings until these release gates are satisfied.
