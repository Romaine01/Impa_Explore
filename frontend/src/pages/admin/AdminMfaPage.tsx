import { FormEvent, useEffect, useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import QRCode from 'qrcode'
import AdminAuthLayout from '../../layouts/AdminAuthLayout'
import { authRequest } from '../../lib/auth'
import { ADMIN_PATHS } from '../../lib/adminRoutes'

type Props = { mode: 'setup' | 'challenge' }
type Setup = { secret: string; uri: string }

export default function AdminMfaPage({ mode }: Props) {
  const navigate = useNavigate()
  const [setup, setSetup] = useState<Setup | null>(null)
  const [qr, setQr] = useState('')
  const [code, setCode] = useState('')
  const [recovery, setRecovery] = useState<string[] | null>(null)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    let mounted = true
    fetch('/api/v1/auth/admin-mfa/status', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(async response => {
        if (!response.ok) throw new Error('Your sign-in challenge expired. Sign in again.')
        return response.json() as Promise<{ enrolled: boolean }>
      })
      .then(status => {
        if (!mounted) return
        if (mode === 'setup' && status.enrolled) navigate(ADMIN_PATHS.mfaChallenge, { replace: true })
        if (mode === 'challenge' && !status.enrolled) navigate(ADMIN_PATHS.mfaSetup, { replace: true })
      })
      .catch(cause => { if (mounted) setError(cause instanceof Error ? cause.message : 'Challenge unavailable.') })
    return () => { mounted = false }
  }, [mode, navigate])

  useEffect(() => {
    if (!setup) return
    let mounted = true
    QRCode.toDataURL(setup.uri, { margin: 2, width: 200 }).then(value => { if (mounted) setQr(value) })
      .catch(() => { if (mounted) setError('Could not display the QR code. Use the manual setup key.') })
    return () => { mounted = false }
  }, [setup])

  async function begin() {
    setBusy(true); setError('')
    try { setSetup(await authRequest<Setup>('/api/v1/auth/admin-mfa/setup')) }
    catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not start setup.') }
    finally { setBusy(false) }
  }

  async function submit(event: FormEvent) {
    event.preventDefault()
    setBusy(true); setError('')
    try {
      const result = await authRequest<{ recovery_codes?: string[] }>(
        mode === 'setup' ? '/api/v1/auth/admin-mfa/confirm' : '/api/v1/auth/admin-mfa/verify',
        { code: code.trim() },
      )
      if (result.recovery_codes?.length) setRecovery(result.recovery_codes)
      else navigate(ADMIN_PATHS.dashboard, { replace: true })
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Code could not be verified.') }
    finally { setBusy(false) }
  }

  async function cancel() {
    setBusy(true); setError('')
    try {
      await authRequest('/api/v1/auth/admin-mfa/cancel')
      navigate(ADMIN_PATHS.login, { replace: true })
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not cancel setup.') }
    finally { setBusy(false) }
  }

  return <AdminAuthLayout>
    <section className="surface-card w-full max-w-lg p-6 sm:p-9" aria-labelledby="mfa-title">
      <h1 id="mfa-title" className="display-heading text-3xl">{recovery ? 'Save your recovery codes' : mode === 'setup' ? 'Set up Admin verification' : 'Verify your identity'}</h1>
      {recovery ? <>
        <p className="mt-3 text-sm text-slate-700">Store these codes securely. Each works once, and they will not be shown again.</p>
        <ul className="mt-5 grid grid-cols-2 gap-2 rounded-xl bg-slate-50 p-4 font-mono text-sm">{recovery.map(item => <li key={item}>{item}</li>)}</ul>
        <button className="btn-primary mt-6 w-full" onClick={() => navigate(ADMIN_PATHS.dashboard, { replace: true })}>I saved these codes</button>
      </> : <>
        <p className="mt-3 text-sm text-slate-700">{mode === 'setup' ? 'Add ImpaExplore to your authenticator app, then enter its six-digit code.' : 'Enter your authenticator code or a single-use recovery code.'}</p>
        {mode === 'setup' && !setup && <button className="btn-primary mt-6 w-full" disabled={busy} onClick={begin}>Start authenticator setup</button>}
        {setup && <div className="mt-5 rounded-xl border border-green-900/15 bg-forest-soft p-4">
          {qr && <img src={qr} alt="Authenticator setup QR code" className="mb-4 h-48 w-48 rounded-lg bg-white p-2" />}
          <p className="text-sm font-semibold text-forest">Manual setup key</p>
          <code className="mt-2 block break-all text-sm" aria-label="Authenticator setup key">{setup.secret}</code>
          <p className="mt-3 text-xs text-slate-700">Use this key in an authenticator app. The code changes every 30 seconds.</p>
        </div>}
        {(mode === 'challenge' || setup) && <form onSubmit={submit} className="mt-6">
          <label htmlFor="mfa-code" className="field-label">{mode === 'setup' ? 'Six-digit authenticator code' : 'Authenticator or recovery code'}</label>
          <input id="mfa-code" className="field-input mt-2 w-full" inputMode={mode === 'setup' ? 'numeric' : 'text'} autoComplete="one-time-code" value={code} onChange={event => setCode(event.target.value)} required minLength={6} maxLength={32} aria-invalid={!!error} aria-describedby={error ? 'mfa-error' : undefined} />
          <button className="btn-primary mt-5 w-full" disabled={busy}>{busy ? 'Verifying…' : mode === 'setup' ? 'Confirm setup' : 'Verify and sign in'}</button>
        </form>}
        {error && <p id="mfa-error" role="alert" className="mt-4 text-sm text-red-700">{error}</p>}
        {mode === 'setup' && setup && <button type="button" className="mt-4 block text-sm font-semibold text-forest underline" disabled={busy} onClick={cancel}>Cancel setup</button>}
        <Link to={ADMIN_PATHS.login} className="mt-6 inline-block text-sm font-semibold text-forest underline">Back to Admin sign in</Link>
      </>}
    </section>
  </AdminAuthLayout>
}
