import { FormEvent, useRef, useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router-dom'
import { ApiValidationError, authRequest, homeFor, type Account } from '../lib/auth'
import { PublicFooter, PublicHeader } from '../components/PublicChrome'
import TurnstileWidget, { turnstileSiteKey } from '../components/TurnstileWidget'
import { validateField } from '../lib/validation'
import { safeReturnPath } from '../lib/navigation'

type Mode = 'login' | 'admin-login' | 'register' | 'forgot' | 'reset'
type FieldName = 'name' | 'email' | 'password' | 'password_confirmation'
type Fields = Record<FieldName, string>
const actions: Record<Mode, string> = {
  login: 'login', 'admin-login': 'admin_login', register: 'register', forgot: 'forgot_password', reset: 'reset_password',
}

function TextField({ name, label, value, onChange, onBlur, error, type = 'text', autoComplete }: {
  name: FieldName; label: string; value: string; onChange: (value: string) => void; onBlur: () => void;
  error?: string; type?: string; autoComplete: string
}) {
  const [visible, setVisible] = useState(false)
  const inputType = type === 'password' && visible ? 'text' : type
  return (
    <div>
      <label htmlFor={name} className="field-label">{label}</label>
      <div className="relative mt-2">
        <input
          id={name}
          name={name}
          type={inputType}
          required
          autoComplete={autoComplete}
          value={value}
          onChange={event => onChange(event.target.value)}
          onBlur={onBlur}
          aria-invalid={Boolean(error)}
          aria-describedby={error ? `${name}-error` : undefined}
          className={`field-input mt-0 ${type === 'password' ? 'pr-20' : ''}`}
        />
        {type === 'password' && (
          <button
            type="button"
            aria-pressed={visible}
            onClick={() => setVisible(!visible)}
            className="absolute inset-y-0 right-1 my-auto flex min-h-11 min-w-11 items-center justify-center rounded-lg px-3 text-xs font-bold text-forest hover:bg-forest-soft"
          >
            {visible ? 'Hide' : 'Show'}
          </button>
        )}
      </div>
      {error && <p id={`${name}-error`} role="alert" className="mt-2 text-sm text-red-800">{error}</p>}
    </div>
  )
}

export default function AuthPage({ mode }: { mode: Mode }) {
  const navigate = useNavigate()
  const { token } = useParams()
  const [search] = useSearchParams()
  const [busy, setBusy] = useState(false)
  const submitting = useRef(false)
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')
  const [fields, setFields] = useState<Fields>({ name: '', email: search.get('email') || '', password: '', password_confirmation: '' })
  const [touched, setTouched] = useState<Partial<Record<FieldName, boolean>>>({})
  const [serverErrors, setServerErrors] = useState<Record<string, string>>({})
  const [turnstileToken, setTurnstileToken] = useState('')
  const [resetSignal, setResetSignal] = useState(0)

  const titles: Record<Mode, string> = {
    login: 'Welcome back',
    'admin-login': 'Admin sign in',
    register: 'Create your account',
    forgot: 'Reset your password',
    reset: 'Choose a new password',
  }
  const subtitles: Record<Mode, string> = {
    login: 'Sign in to manage bookings, saved listings, and guide messages.',
    'admin-login': 'Authorized platform administrators only.',
    register: 'Create a Tourist account to book local guides across Impasug-ong.',
    forgot: 'Enter your registered email address and we will send a secure reset link.',
    reset: 'Set a strong new password to regain access to your account.',
  }
  const active: FieldName[] = mode === 'register'
    ? ['name', 'email', 'password', 'password_confirmation']
    : mode === 'reset'
      ? ['email', 'password', 'password_confirmation']
      : mode === 'forgot'
        ? ['email']
        : ['email', 'password']

  function fieldError(name: FieldName) {
    if (serverErrors[name]) return serverErrors[name]
    if (!touched[name]) return undefined
    return validateField(name, fields[name], { password: fields.password, kind: mode === 'login' || mode === 'admin-login' ? 'login' : 'new' })
  }

  function change(name: FieldName, value: string) {
    setFields(previous => ({ ...previous, [name]: value }))
    setServerErrors(previous => ({ ...previous, [name]: '' }))
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (submitting.current) return
    setTouched(Object.fromEntries(active.map(name => [name, true])) as Partial<Record<FieldName, boolean>>)
    const invalid = active.some(name => validateField(name, fields[name], { password: fields.password, kind: mode === 'login' || mode === 'admin-login' ? 'login' : 'new' }))
    if (invalid) { setError('Check the highlighted fields.'); return }
    if (!turnstileToken) { setServerErrors(previous => ({ ...previous, turnstile_token: 'Complete the security check.' })); return }
    submitting.current = true
    setBusy(true); setError(''); setMessage(''); setServerErrors({})
    try {
      if (mode === 'forgot') {
        const result = await authRequest<{ message: string }>('/api/v1/auth/forgot-password', { email: fields.email.trim().toLowerCase(), turnstile_token: turnstileToken })
        setMessage(result.message)
        setResetSignal(value => value + 1)
      } else if (mode === 'reset') {
        await authRequest('/api/v1/auth/reset-password', { ...fields, email: fields.email.trim().toLowerCase(), token: token || '', turnstile_token: turnstileToken })
        navigate('/login', { replace: true })
      } else {
        const path = mode === 'register' ? 'register' : mode === 'admin-login' ? 'admin-login' : 'login'
        const result = await authRequest<{ user: Account; redirect: string }>(`/api/v1/auth/${path}`, { ...fields, email: fields.email.trim().toLowerCase(), turnstile_token: turnstileToken })
        navigate((result.user.email_verified ? safeReturnPath(search.get('next'), result.user.role) : null) || result.redirect || homeFor(result.user.role), { replace: true })
      }
    } catch (cause) {
      if (cause instanceof ApiValidationError) setServerErrors(Object.fromEntries(Object.entries(cause.fields).map(([key, values]) => [key, values[0]])))
      else setError(cause instanceof Error ? cause.message : 'Please try again.')
      setResetSignal(value => value + 1)
    } finally { submitting.current = false; setBusy(false) }
  }

  const nextParam = search.get('next')
  const withNext = (path: string) => (nextParam ? `${path}?next=${encodeURIComponent(nextParam)}` : path)

  return (
    <div className="flex min-h-screen flex-col bg-paper text-slate-900">
      <PublicHeader />
      <main className="flex flex-1 items-center justify-center px-4 py-12 sm:py-16">
        <div className="surface-card w-full max-w-md p-6 sm:p-9">
          <h1 className="display-heading text-3xl">{titles[mode]}</h1>
          <p className="mt-2 text-sm leading-relaxed text-slate-700">{subtitles[mode]}</p>

          {mode === 'login' && search.get('verified') === '1' && (
            <p role="status" className="mt-5 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-medium text-forest">
              Email verified. Sign in to continue.
            </p>
          )}
          {error && <p role="alert" className="mt-5 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
          {message && <p role="status" className="mt-5 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-medium text-forest">{message}</p>}

          <form onSubmit={submit} noValidate className="mt-7 space-y-5">
            {active.map(name => (
              <TextField
                key={name}
                name={name}
                label={{ name: 'Full name', email: 'Email address', password: mode === 'reset' ? 'New password' : 'Password', password_confirmation: 'Confirm password' }[name]}
                type={name === 'email' ? 'email' : name.includes('password') ? 'password' : 'text'}
                autoComplete={name === 'name' ? 'name' : name === 'email' ? 'email' : name === 'password' && (mode === 'login' || mode === 'admin-login') ? 'current-password' : 'new-password'}
                value={fields[name]}
                onChange={value => change(name, value)}
                onBlur={() => setTouched(previous => ({ ...previous, [name]: true }))}
                error={fieldError(name)}
              />
            ))}
            <TurnstileWidget action={actions[mode]} onToken={setTurnstileToken} resetSignal={resetSignal} error={serverErrors.turnstile_token} />
            <button disabled={busy || !turnstileSiteKey} className="btn-primary w-full">
              {busy ? 'Please wait…' : mode === 'forgot' ? 'Send reset link' : mode === 'reset' ? 'Reset password' : mode === 'register' ? 'Create account' : 'Sign in'}
            </button>
          </form>

          <div className="mt-6 flex flex-wrap gap-x-5 gap-y-2 border-t border-slate-100 pt-5 text-sm font-semibold text-forest">
            {(mode === 'login' || mode === 'admin-login') && <Link to={withNext('/forgot-password')} className="hover:underline">Forgot password?</Link>}
            {mode === 'login' && <Link to={withNext('/register')} className="hover:underline">Create an account</Link>}
            {mode === 'register' && <Link to={withNext('/login')} className="hover:underline">Already have an account? Sign in</Link>}
            {mode !== 'login' && mode !== 'register' && (
              <Link to={mode === 'admin-login' ? '/' : withNext('/login')} className="hover:underline">
                {mode === 'admin-login' ? 'Back to site' : 'Back to sign in'}
              </Link>
            )}
          </div>
        </div>
      </main>
      <PublicFooter />
    </div>
  )
}
