# ImpaExplore

ImpaExplore is a planned mobile-first marketplace for discovering local experiences and requesting tours with independent guides in Impasug-ong, Bukidnon. The [development plan](ImpaExplore_Project_Development_Plan.md) defines the intended product and release gates.

## Current state

The `frontend/` directory contains the first public discovery interface. It uses React, Vite, TypeScript, and Tailwind CSS. Its catalog is deliberately empty until destinations, operators, images, prices, and access conditions are verified. Booking and account actions are not yet enabled. A web manifest and service worker make the public shell installable and available offline after its first visit; protected pages and APIs are excluded from caching.

The official Laravel Rust backend has been generated, and its MongoDB driver spike passed against a local replica set. The generated authentication, session, cache, and queue code still assumes SQL storage, so Phase 0 remains open. See [docs/phase-0-feasibility.md](docs/phase-0-feasibility.md) for verified results and remaining work. Do not treat this UI as a production booking service.

The first public API route, `GET /api/v1/destinations`, reads published destination summaries from MongoDB. It currently returns an empty list because no listings have been verified or published.

## Run the frontend

```sh
cd frontend
npm install
npm run dev
```

Check the build with `npm run check` and `npm run build`.

## Layout

- `frontend/` — public React PWA shell
- `backend/` — official generated Laravel Rust application and MongoDB integration spike
- `docs/` — decisions and feasibility results
- `infra/` — deployment infrastructure when selected
- `scripts/` — repeatable project tasks

No sample tour, price, guide, or booking in this repository represents a real offer.
