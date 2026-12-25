# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- Tourists discover local destinations and guides, plan activities, and manage their bookings and saved listings.
- Local tour guides publish offerings, manage booking requests, and maintain availability.
- Administrators review guide applications, manage destination listings, moderate reports, and maintain platform settings.

## Product Purpose

ImpaExplore is an independent tourism marketplace connecting tourists with local tour guides in Impasug-ong, Bukidnon.

## Positioning

The marketplace supports direct connections between travelers and independent local guides; it does not collect or hold tour payments.

## Operating Context

Tourists use the marketplace to discover guided tours, destinations, and traveler experiences. Guides use a dedicated workspace to manage bookings and availability. Administrators use an isolated Admin Portal for platform-management tasks.

## Capabilities and Constraints

- Preserve separate Tourist, Guide, and Admin workspaces and their existing route boundaries.
- Guide Workspace primary navigation remains Dashboard, Bookings, and My Profile.
- Admin tools do not include general booking oversight or management of tourist-authored experiences.
- Use authorized platform records for dashboard metrics; do not fabricate figures or change authentication, permissions, or database schemas for dashboard presentation.
- The application is a responsive PWA for mobile, tablet, desktop, and large displays.

## Brand Commitments

- Retain the ImpaExplore identity and its forest-green (`#1B5E20`), warm-gold (`#CA8A04`), and off-white (`#FAFAF8`) palette.
- The dashboard direction is modern, minimal, professional, and nature-inspired.

## Evidence on Hand

- Existing React, Vite, TypeScript, and Tailwind frontend and Laravel Rust APIs are the source of truth for current dashboard behavior and data.
- Dashboard counts and activity must be grounded in authorized platform records; unavailable data must be presented as unavailable rather than replaced with estimates.

## Product Principles

- Keep each workspace focused on the user's role and immediate tasks.
- Make booking, application, report, and availability states clear and actionable.
- Prefer trustworthy, sourced data over decorative analytics.
- Preserve existing workflows and role boundaries while improving presentation.

## Accessibility & Inclusion

Dashboard controls should remain keyboard accessible, clearly labeled, and responsive across the supported viewport sizes. Respect reduced-motion preferences.
