# Phase 7.1C — Admin MFA implementation and QA

**Date:** 2026-12-17 (Asia/Manila)

**Source:** `f8487869827b6b4a6cb59c8e8d46da028cafb506` with pre-existing uncommitted changes preserved.

**Release decision:** **NO-GO**. These results came from the disposable local QA environment and controlled provider mocks, not live Cloudflare or Resend.

## Implemented controls

- General login rejects Admin accounts. Admin password and Turnstile validation starts a five-minute pre-MFA challenge without granting an authenticated Admin user.
- TOTP enrollment uses a random 160-bit secret encrypted with Laravel Rust crypt and `APP_KEY` in MongoDB. Confirmation requires a valid RFC 6238 code.
- Accepted TOTP steps advance atomically to prevent replay. Eight random recovery codes are stored as hashes, consumed once, and can be regenerated after recent MFA. Five failed challenge attempts lock the challenge.
- Admin API middleware requires an MFA session marker and current generation. Password changes and resets rotate the generation; previously authenticated sessions lose Admin access.

## Isolated QA evidence

Before fixture writes, the QA gate confirmed writable PRIMARY `impaexplore-rs` at `127.0.0.1:27028` and database `impaexplore_qa`. The QA API ran on port 8001, Vite on 5184, and controlled local Siteverify and breached-password mocks on 8002. Resend auto delivery was disabled. The user-provided password was not entered or stored.

| ID | Scenario | Observed result | Status |
| --- | --- | --- | --- |
| P71C-MFA-01 | General login with synthetic Admin | 403; no public-login bypass | Pass |
| P71C-MFA-02 | Password accepted, Admin API requested before MFA | Challenge response had no user; protected resources rejected | Pass |
| P71C-MFA-03 | Enrollment with wrong then valid code | 422 then 200; Admin workspace 200 after confirmation | Pass |
| P71C-MFA-04 | TOTP step replay | Old step 422, next valid step 200, replay 422 | Pass |
| P71C-MFA-05 | Recovery-code reuse | First use 200; replay 422 | Pass |
| P71C-MFA-06 | Five wrong challenge codes | Five 422 responses; subsequent challenge and Admin API rejected | Pass |
| P71C-MFA-07 | Headed browser enrollment and confirmation | Setup shown after password; recovery screen then Admin dashboard | Pass; [setup](phase-7-1c-admin-mfa-setup.png), [complete](phase-7-1c-admin-mfa-complete.png) |
| P71C-ROLE-01 | Synthetic Tourist and Guide role boundaries | Own workspaces 200; Admin workspace/API 403 | Pass |
| P71C-REG-01 | Rust suite, check and format; frontend check, tests and build | Rust suite passed; 18 frontend tests, type check and build passed | Pass |
| P71C-REG-02 | Guest and completed MFA session after backend restart | Guest Admin API 401; MFA session Admin workspace 200 | Pass |
| P71C-MFA-08 | Expire one exact synthetic pending QA challenge | Challenge status 403; Admin API 401 | Pass |
| P71C-MFA-09 | Regenerate recovery set, try old, new and replayed codes | Eight changed codes; old 422; new 200; replay 422 | Pass |
| P71C-MFA-10 | Two Admin sessions; change synthetic password in one | Other session Admin API 200 before, 403 after; fixture hash restored | Pass |

The first smoke run found that Laravel Rust stores `_auth.web` as a nested session path; marker lookup was corrected. The first full Rust run found guest Admin endpoints returned 403 rather than the established 401 contract; middleware was corrected and the suite passed.

## Open verification

- The password-reset link route was not dynamically exercised, although the password-change revocation path was. A natural five-minute expiry wait was not tested; expiry was forced in one isolated QA session.
- A pre-existing Admin session was unavailable for migration replay. Live Cloudflare and Resend checks, the independent security audit, deployment/recovery gates, and remaining Phase 7 functional cases remain open.

The [Admin MFA operations](../security/admin-mfa.md) guide covers enrollment and account recovery. No secret, recovery code, cookie, or user-supplied password is included here.
