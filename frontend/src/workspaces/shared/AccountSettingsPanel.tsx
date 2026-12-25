import { FormEvent, useEffect, useState } from 'react'
import { useNavigate, useOutletContext } from 'react-router-dom'
import { ApiValidationError, authRequest, type Account } from '../../lib/auth'
import { validateField } from '../../lib/validation'
import { ADMIN_PATHS } from '../../lib/adminRoutes'
import PhotoAttachmentEditor from '../../components/shared/PhotoAttachmentEditor'

export default function AccountSettingsPanel() {
  const account = useOutletContext<Account | undefined>()
  const navigate = useNavigate()

  const [name, setName] = useState(account?.name || '')
  const [email, setEmail] = useState(account?.email || '')
  const [profileBusy, setProfileBusy] = useState(false)
  const [profileMessage, setProfileMessage] = useState('')
  const [profileError, setProfileError] = useState('')
  const [profilePhotoUrl, setProfilePhotoUrl] = useState('')
  const [profilePhotoError, setProfilePhotoError] = useState('')

  const [currentPassword, setCurrentPassword] = useState('')
  const [newPassword, setNewPassword] = useState('')
  const [confirmPassword, setConfirmPassword] = useState('')
  const [showPasswords, setShowPasswords] = useState(false)
  const [passwordBusy, setPasswordBusy] = useState(false)
  const [passwordError, setPasswordError] = useState('')
  const [recoveryCodes, setRecoveryCodes] = useState<string[] | null>(null)
  const [recoveryError, setRecoveryError] = useState('')
  const [recoveryBusy, setRecoveryBusy] = useState(false)

  async function regenerateRecoveryCodes() {
    setRecoveryBusy(true); setRecoveryError(''); setRecoveryCodes(null)
    try {
      const result = await authRequest<{ recovery_codes: string[] }>('/api/v1/admin/mfa/recovery-regenerate')
      setRecoveryCodes(result.recovery_codes)
    } catch (cause) { setRecoveryError(cause instanceof Error ? cause.message : 'Could not regenerate codes. Sign in again with MFA.') }
    finally { setRecoveryBusy(false) }
  }

  useEffect(() => {
    if (!account || account.role === 'admin') return
    fetch('/api/v1/profile-photo', {
      credentials: 'same-origin',
      headers: { Accept: 'application/json' },
    })
      .then(response => response.ok
        ? response.json() as Promise<{ url: string | null }>
        : Promise.reject(new Error('Could not load your profile photo.')))
      .then(result => setProfilePhotoUrl(result.url || ''))
      .catch(cause => setProfilePhotoError(cause instanceof Error ? cause.message : 'Could not load your profile photo.'))
  }, [account])

  async function reloadProfilePhoto() {
    const response = await fetch('/api/v1/profile-photo', {
      credentials: 'same-origin',
      headers: { Accept: 'application/json' },
    })
    if (!response.ok) throw new Error('Photo saved, but your profile could not be refreshed.')
    const result = await response.json() as { url: string | null }
    setProfilePhotoUrl(result.url || '')
    setProfilePhotoError('')
  }

  async function saveProfile(event: FormEvent) {
    event.preventDefault()
    setProfileError('')
    setProfileMessage('')
    const nameIssue = validateField('name', name)
    const emailIssue = validateField('email', email)
    if (nameIssue || emailIssue) {
      setProfileError(nameIssue || emailIssue || 'Check your profile details.')
      return
    }
    setProfileBusy(true)
    try {
      const result = await authRequest<{ message: string; user: Account }>(
        '/api/v1/auth/profile',
        { name: name.trim(), email: email.trim().toLowerCase() },
        'PUT',
      )
      setProfileMessage(result.message)
      if (!result.user.email_verified) {
        navigate('/verify-email')
      }
    } catch (cause) {
      if (cause instanceof ApiValidationError) {
        setProfileError(Object.values(cause.fields).flat()[0] || cause.message)
      } else {
        setProfileError(cause instanceof Error ? cause.message : 'Could not update profile.')
      }
    } finally {
      setProfileBusy(false)
    }
  }

  async function savePassword(event: FormEvent) {
    event.preventDefault()
    setPasswordError('')
    const pwIssue = validateField('password', newPassword, { kind: 'new' })
    const confirmIssue = validateField('password_confirmation', confirmPassword, { password: newPassword })
    if (!currentPassword || pwIssue || confirmIssue) {
      setPasswordError(pwIssue || confirmIssue || 'Enter your current password.')
      return
    }
    setPasswordBusy(true)
    try {
      await authRequest<{ message: string }>(
        '/api/v1/auth/password',
        {
          current_password: currentPassword,
          password: newPassword,
          password_confirmation: confirmPassword,
        },
        'PUT',
      )
      navigate(account?.role === 'admin' ? ADMIN_PATHS.login : '/login', { replace: true })
    } catch (cause) {
      if (cause instanceof ApiValidationError) {
        setPasswordError(Object.values(cause.fields).flat()[0] || cause.message)
      } else {
        setPasswordError(cause instanceof Error ? cause.message : 'Could not update password.')
      }
    } finally {
      setPasswordBusy(false)
    }
  }

  return (
    <div className="mt-8 grid gap-6 lg:grid-cols-2">
      <section className="surface-card p-6 sm:p-7" aria-labelledby="account-profile-heading">
        <h2 id="account-profile-heading" className="text-xl font-bold text-forest">Profile & email</h2>
        <p className="mt-2 text-sm text-slate-700">
          Keep your display name and primary email up to date. Saving profile changes sends a verification link to confirm control of the address.
        </p>

        {profileMessage && (
          <p role="status" className="mt-4 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-medium text-forest">
            {profileMessage}
          </p>
        )}
        {profileError && (
          <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">
            {profileError}
          </p>
        )}

        <form onSubmit={saveProfile} className="mt-6 space-y-4">
          <label className="field-label">
            Full name
            <input
              required
              minLength={2}
              maxLength={100}
              autoComplete="name"
              value={name}
              onChange={event => setName(event.target.value)}
              className="field-input"
            />
          </label>
          <label className="field-label">
            Email address
            <input
              required
              type="email"
              maxLength={255}
              autoComplete="email"
              value={email}
              onChange={event => setEmail(event.target.value)}
              className="field-input"
            />
          </label>
          <div className="pt-1">
            <button disabled={profileBusy} className="btn-primary">
              {profileBusy ? 'Saving…' : 'Save profile'}
            </button>
          </div>
        </form>

        {account && account.role !== 'admin' && (
          <div className="mt-7 border-t border-slate-100 pt-6">
            <h3 className="text-base font-bold text-forest">Profile photo</h3>
            <p className="mt-1 text-sm text-slate-700">Use a clear portrait. Images are limited to 5 MB.</p>
            {profilePhotoError && <p role="alert" className="mt-3 text-sm text-red-800">{profilePhotoError}</p>}
            <div className="mt-4">
              <PhotoAttachmentEditor
                title="Your public profile photo"
                uploadUrl="/api/v1/profile-photo"
                currentPhoto={profilePhotoUrl ? { url: profilePhotoUrl, alt: account.name } : null}
                removeUrl="/api/v1/profile-photo"
                showAlt={false}
                embedded
                compact
                onUploaded={reloadProfilePhoto}
                onRemoved={reloadProfilePhoto}
              />
            </div>
          </div>
        )}
      </section>

      <section className="surface-card p-6 sm:p-7" aria-labelledby="account-password-heading">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 id="account-password-heading" className="text-xl font-bold text-forest">Password & security</h2>
          <button
            type="button"
            aria-pressed={showPasswords}
            onClick={() => setShowPasswords(value => !value)}
            className="btn-secondary btn-sm"
          >
            {showPasswords ? 'Hide passwords' : 'Show passwords'}
          </button>
        </div>
        <p className="mt-2 text-sm text-slate-700">
          Use at least 12 characters that have not appeared in known credential breaches. Changing your password signs out active sessions.
        </p>

        {passwordError && (
          <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">
            {passwordError}
          </p>
        )}

        <form onSubmit={savePassword} className="mt-6 space-y-4">
          <label className="field-label">
            Current password
            <input
              required
              type={showPasswords ? 'text' : 'password'}
              autoComplete="current-password"
              value={currentPassword}
              onChange={event => setCurrentPassword(event.target.value)}
              className="field-input"
            />
          </label>
          <label className="field-label">
            New password
            <input
              required
              minLength={12}
              type={showPasswords ? 'text' : 'password'}
              autoComplete="new-password"
              value={newPassword}
              onChange={event => setNewPassword(event.target.value)}
              className="field-input"
            />
          </label>
          <label className="field-label">
            Confirm new password
            <input
              required
              minLength={12}
              type={showPasswords ? 'text' : 'password'}
              autoComplete="new-password"
              value={confirmPassword}
              onChange={event => setConfirmPassword(event.target.value)}
              className="field-input"
            />
          </label>
          <div className="pt-1">
            <button disabled={passwordBusy} className="btn-primary">
              {passwordBusy ? 'Updating…' : 'Update password'}
            </button>
          </div>
        </form>
      </section>
      {account?.role === 'admin' && <section className="surface-card p-6 sm:p-7" aria-labelledby="admin-recovery-heading">
        <h2 id="admin-recovery-heading" className="text-xl font-bold text-forest">Admin recovery codes</h2>
        <p className="mt-2 text-sm text-slate-700">Regeneration replaces every previous recovery code. Sign in with MFA again if your recent verification has expired.</p>
        <button type="button" className="btn-secondary mt-5" disabled={recoveryBusy} onClick={regenerateRecoveryCodes}>{recoveryBusy ? 'Generating…' : 'Regenerate recovery codes'}</button>
        {recoveryError && <p role="alert" className="mt-3 text-sm text-red-700">{recoveryError}</p>}
        {recoveryCodes && <div className="mt-5 rounded-xl bg-forest-soft p-4">
          <p className="text-sm font-semibold text-forest">Save these codes now. They will not be displayed again.</p>
          <ul className="mt-3 grid grid-cols-2 gap-2 font-mono text-sm">{recoveryCodes.map(code => <li key={code}>{code}</li>)}</ul>
          <button type="button" className="mt-4 text-sm font-semibold text-forest underline" onClick={() => setRecoveryCodes(null)}>I saved these codes</button>
        </div>}
      </section>}
    </div>
  )
}
