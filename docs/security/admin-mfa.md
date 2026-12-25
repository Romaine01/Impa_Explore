# Admin MFA operations

Admin access requires a verified active account, password, Turnstile, and an RFC 6238 TOTP code or unused recovery code. The password step starts a five-minute restricted challenge. It does not create an authenticated session. The Admin session is issued only after MFA succeeds and is rotated by Laravel Rust's session guard.

## Initial enrollment

1. Create or promote a verified active Admin account using the existing controlled Admin account procedure. Do not grant the Admin role to an unverified account.
2. Configure a persistent, secret `APP_KEY` for the backend. The framework encrypts TOTP seeds with this key. Back up and rotate the key through the application's approved secret-management process; losing it makes existing authenticator seeds unreadable.
3. Open `/admin/login`, enter the account password, and complete Turnstile. The application routes an unenrolled Admin to `/admin/mfa/setup` without granting Admin API access.
4. Start setup, scan the QR code with an authenticator app (or enter the manual key), then enter a current six-digit code. Setup expires after ten minutes; the sign-in challenge expires after five minutes.
5. Save the eight recovery codes offline when they are displayed. They are shown once. Each code is random, stored only as a SHA-256 hash, and accepted once.

Existing Admin sessions created before MFA do not carry the MFA marker and are denied by the API gate. The Admin must sign in and enroll. This is intentional and must be communicated during rollout.

## Recovery and revocation

- Use one saved recovery code on the MFA challenge screen. The backend consumes it atomically.
- A signed-in Admin can regenerate all recovery codes from System Settings within five minutes of MFA verification. Regeneration invalidates every previous code.
- Password changes and password resets rotate the MFA session generation and invalidate existing Admin sessions. Password reset does not remove TOTP or recovery requirements.
- If all recovery codes and the authenticator are lost, use a controlled, separately authorized account-recovery procedure with identity verification and an auditable security change. There is no email-only MFA bypass or runtime bypass flag. The application does not provide a self-service secret reset.
- Review `admin_mfa_audit` for enrollment, confirmation, recovery use, and session revocation events. Audit entries contain account IDs and event names, never seeds or codes.

The MFA record is in MongoDB's `admin_mfa` collection. TOTP seeds are encrypted with Laravel Rust crypt using `APP_KEY`; recovery codes are hashed. Do not log or export the setup response, recovery response, session cookies, or unencrypted QR payload.
