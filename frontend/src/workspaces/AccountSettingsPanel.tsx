import { FormEvent, useState } from 'react'
import { useNavigate, useOutletContext } from 'react-router-dom'
import { ApiValidationError, authRequest, type Account } from '../lib/auth'
import { validateField } from '../lib/validation'

export default function AccountSettingsPanel() {
  const account = useOutletContext<Account | undefined>()
  const navigate = useNavigate()

  const [name, setName] = useState(account?.name || '')
  const [email, setEmail] = useState(account?.email || '')
  const [profileBusy, setProfileBusy] = useState(false)
  const [profileMessage, setProfileMessage] = useState('')
  const [profileError, setProfileError] = useState('')

  const [currentPassword, setCurrentPassword] = useState('')
  const [newPassword, setNewPassword] = useState('')
  const [confirmPassword, setConfirmPassword] = useState('')
  const [showPasswords, setShowPasswords] = useState(false)
  const [passwordBusy, setPasswordBusy] = useState(false)
  const [passwordError, setPasswordError] = useState('')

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
      navigate(account?.role === 'admin' ? '/admin/login' : '/login', { replace: true })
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
    </div>
  )
}
