# Phase 2.5 navigation and UI audit

## Route inventory

| Surface | Routes | Current state |
| --- | --- | --- |
| Public | `/`, `/destinations`, `/destinations/:slug`, `/experiences`, `/experiences/:slug`, `/guides`, `/guides/:slug`, `/about`, `/reviews`, `/itineraries` | Browsable without sign in; records come from public APIs. |
| Account | `/login`, `/register`, `/forgot-password`, `/reset-password/:token`, `/verify-email`, `/apply-as-guide` | Auth and guide application forms; Turnstile required for protected submissions. |
| Tourist | `/tourist/dashboard`, `/tourist/bookings`, `/tourist/favorites`, `/tourist/reviews`, `/tourist/settings` | Role gate exists; Phase 3 booking, favorites, and review screens have unavailable states. |
| Guide | `/guide/dashboard`, `/guide/bookings`, `/guide/profile` | Three sidebar items; profile contains six internal sections. |
| Admin | `/admin/login`, `/admin/dashboard`, `/admin/applications`, `/admin/guides`, `/admin/destinations`, `/admin/experiences`, `/admin/reports`, `/admin/users`, `/admin/settings` | Isolated role gate; no Booking Oversight. |

## Findings before changes

1. Public navigation is implemented in three different headers; directory and detail pages lack an active state and most public pages lack the common footer.
2. The workspace sidebar becomes a horizontal scrolling strip on narrow screens; its navigation context and active state are easy to miss.
3. A guest sent from a protected route to login loses the intended destination.
4. Unknown nested workspace routes fall into the global 404, which does not use the role layout. The global 404 reloads the document through a plain anchor.
5. Guide profile tab buttons have roles but lack a linked panel and keyboard tab behavior.
6. The Guide application “Go back” action depends on browser history and can leave the site.
7. Many visible Phase 3 placeholders imply that records are being loaded; they need explicit unavailable states.

## Resolved in this pass

- Replaced competing public headers with a shared header, active route indication, mobile menu, and common footer on the public directories, details, About, reviews, and itineraries. Removed the duplicate logo from catalog pages.
- Centralized workspace routes and sidebar labels; the Guide sidebar remains exactly Dashboard, Bookings, and My Profile. Replaced the narrow-screen horizontal link strip with a menu.
- Preserved supported role-specific destinations through the login and registration flow. Unknown workspace routes now render inside their workspace. A backend 403 reaches a dedicated access-denied route. The global 404 uses client-side navigation.
- Added keyboard-operable, URL-addressable Guide profile tabs. Home category controls now use button-group semantics with a pressed state. Added shared form and focus styles and reduced-motion scroll behavior.
- Replaced history-dependent Guide application back navigation with a stable dashboard link. Tourist Dashboard now links to the application route; the route shows the existing application status and hides repeat submissions while pending or approved.
- Connected the Admin Guide Applications screen to the existing pending and decision APIs, with a confirmation before approve/reject. Archive also requests confirmation. Admin review explicitly states that the current application record contains only a document filename.
- Replaced unimplemented booking, favorites, and review content with direct unavailable copy. No Phase 3 booking functionality was created.

## Verification performed

- `npm run check`, `npm test`, and `npm run build` passed after the navigation refactor (6 tests, including safe return-path and exact Guide sidebar checks). `git diff --check` passed.
- Firefox native UI inspection observed Home, Destinations, login with a preserved `next` path, and the global 404. The Home mobile menu opened and the Destinations link navigated correctly. Screenshots were inspected in Firefox responsive mode using an iPhone preset, an 820px iPad preset, a 1280px laptop preset, and the full desktop window. The public header at tablet width was tight, so its desktop navigation breakpoint was moved to 1024px. The Home console showed Vite/React development messages and no application runtime exception in that inspected state.

## Remaining limits before Phase 3

- Exact rendered checks at every requested width (320, 375, 768, 1024, 1440, 1920) were not all confirmed; Firefox device presets did not reliably apply custom-width input. Physical mobile devices and non-Firefox browsers were not tested.
- Authenticated Tourist, Guide, and Admin journeys, protected-route redirects, Guide tab interaction, and Admin decisions still need browser checks with a running MongoDB/backend and test accounts. The local MongoDB and backend ports were closed. Cloudflare Turnstile also reported that its challenge could not connect in the inspected login page.
- Admin reports, users, settings/logs, Tourist account settings, Guide settings, and Phase 3 booking/favorite/review flows remain unavailable. The Guide application backend stores a document filename rather than a secure uploaded identity document; this UI does not establish identity verification.
- Full keyboard and screen-reader passes, contrast measurement for every state, and browser-console checks beyond the inspected Home state remain outstanding. Do not treat the UI audit as fully signed off until these checks pass.
