import { FormEvent, useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { Breadcrumbs } from '../components/DesignPrimitives'
import { PublicFooter, PublicHeader } from '../components/PublicChrome'
import TurnstileWidget, { turnstileSiteKey } from '../components/TurnstileWidget'
import { ApiValidationError, authRequest, currentAccount } from '../lib/auth'
import { normalizePhilippineMobile } from '../lib/validation'

type Application = { id: string; status: 'pending' | 'approved' | 'rejected'; created_at: string }

export default function GuideApplicationPage() {
  const [fields, setFields] = useState({ phone: '', experience: '', specialties: '', portfolio_url: '', document_name: '' })
  const [token, setToken] = useState('')
  const [resetSignal, setResetSignal] = useState(0)
  const [status, setStatus] = useState<'loading' | 'guest' | 'restricted' | 'ready' | 'error'>('loading')
  const [applications, setApplications] = useState<Application[]>([])
  const [canApply, setCanApply] = useState(false)
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    const controller = new AbortController()
    currentAccount()
      .then(user => {
        if (controller.signal.aborted) return null
        if (!user) { setStatus('guest'); return null }
        if (user.role === 'admin') { setStatus('restricted'); return null }
        setCanApply(user.role === 'tourist')
        return fetch('/api/v1/guide-applications/mine', {
          credentials: 'same-origin',
          signal: controller.signal,
          headers: { Accept: 'application/json' },
        }).then(response => {
          if (!response.ok) throw new Error('Could not load your application status.')
          return response.json() as Promise<{ data: Application[] }>
        })
      })
      .then(result => {
        if (controller.signal.aborted || !result) return
        setApplications(result.data)
        setStatus('ready')
      })
      .catch(() => { if (!controller.signal.aborted) setStatus('error') })
    return () => controller.abort()
  }, [])

  async function submit(event: FormEvent) {
    event.preventDefault(); setError(''); setMessage('')
    const phone = normalizePhilippineMobile(fields.phone)
    if (!phone || fields.experience.trim().length < 20 || !fields.specialties.trim() || !fields.document_name.trim()) {
      setError('Complete the required fields with valid information.')
      return
    }
    if (!token) { setError('Complete the security check.'); return }
    setBusy(true)
    try {
      const result = await authRequest<{ message: string }>('/api/v1/guide-applications', { ...fields, phone, turnstile_token: token })
      setMessage(result.message)
      setApplications(previous => [{ id: 'submitted', status: 'pending', created_at: new Date().toISOString() }, ...previous])
    } catch (cause) {
      setError(cause instanceof ApiValidationError ? Object.values(cause.fields).flat()[0] || 'Check the form.' : cause instanceof Error ? cause.message : 'Please try again.')
      setResetSignal(value => value + 1)
    } finally { setBusy(false) }
  }

  const latest = [...applications].sort((a, b) => b.created_at.localeCompare(a.created_at))[0]
  const active = latest?.status === 'pending' || latest?.status === 'approved'

  return (
    <div className="flex min-h-screen flex-col bg-paper text-slate-900">
      <PublicHeader />
      <main className="mx-auto w-full max-w-3xl flex-1 px-4 py-10 sm:px-6 sm:py-16">
        <Breadcrumbs items={[{ label: 'Home', to: '/' }, { label: 'Apply as a Local Guide' }]} />
        <section className="surface-card mt-6 p-6 sm:p-10">
          <h1 className="display-heading text-3xl sm:text-4xl">Apply as a local guide</h1>
          <p className="mt-3 max-w-2xl text-sm leading-relaxed text-slate-700 sm:text-base">
            Share your guiding background and supporting document reference for ImpaExplore platform participation review. Approval grants access to the Guide Workspace and does not represent government or DOT accreditation.
          </p>

          {status === 'loading' && (
            <p role="status" className="mt-6 rounded-xl bg-paper-subtle p-4 text-sm text-slate-700">
              Checking your application status…
            </p>
          )}
          {status === 'guest' && (
            <div className="mt-6 rounded-xl border border-green-900/15 bg-forest-soft p-5 text-sm text-slate-800">
              <p className="font-semibold text-forest">Tourist account required</p>
              <p className="mt-1">Sign in with your Tourist account first so we can link your guide application to your verified email.</p>
              <div className="mt-4 flex flex-wrap gap-3">
                <Link to="/login?next=%2Fapply-as-guide" className="btn-primary btn-sm">Sign in</Link>
                <Link to="/register?next=%2Fapply-as-guide" className="btn-secondary btn-sm">Create account</Link>
              </div>
            </div>
          )}
          {status === 'restricted' && (
            <div className="mt-6 rounded-xl border border-green-900/15 bg-forest-soft p-5 text-sm text-slate-800">
              <p>Guide applications are submitted from Tourist accounts.</p>
              <Link to="/admin/dashboard" className="btn-secondary btn-sm mt-3">Back to Admin Portal</Link>
            </div>
          )}
          {status === 'error' && (
            <p role="alert" className="mt-6 rounded-xl border border-red-900/15 bg-red-50 p-4 text-sm text-red-800">
              Could not load your application status. Reload this page to try again.
            </p>
          )}

          {latest && (
            <div role="status" className="mt-6 rounded-xl border border-green-900/15 bg-forest-soft p-4 text-sm text-forest">
              <p>
                Latest application status: <strong className="capitalize">{latest.status}</strong>.{' '}
                {latest.status === 'rejected'
                  ? 'You may submit a revised application below.'
                  : latest.status === 'pending'
                    ? 'Platform administrators are reviewing your submission.'
                    : 'Your Guide Workspace is ready.'}
              </p>
            </div>
          )}

          {error && <p role="alert" className="mt-5 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
          {message && <p role="status" className="mt-5 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-medium text-forest">{message}</p>}

          {status === 'ready' && !active && canApply && (
            <form onSubmit={submit} className="mt-8 grid gap-5 sm:grid-cols-2">
              <label className="field-label">
                Philippine mobile
                <input
                  type="tel"
                  autoComplete="tel"
                  required
                  value={fields.phone}
                  onChange={e => setFields({ ...fields, phone: e.target.value })}
                  className="field-input"
                  placeholder="09171234567"
                />
              </label>
              <label className="field-label">
                Supporting document filename
                <input
                  required
                  value={fields.document_name}
                  onChange={e => setFields({ ...fields, document_name: e.target.value })}
                  className="field-input"
                  placeholder="valid-id.pdf"
                />
              </label>
              <label className="field-label sm:col-span-2">
                Relevant guiding experience (minimum 20 characters)
                <textarea
                  required
                  minLength={20}
                  value={fields.experience}
                  onChange={e => setFields({ ...fields, experience: e.target.value })}
                  className="field-input min-h-32"
                  placeholder="Describe trails led, local familiarity in Impasug-ong, and safety training."
                />
              </label>
              <label className="field-label">
                Specialties
                <textarea
                  required
                  value={fields.specialties}
                  onChange={e => setFields({ ...fields, specialties: e.target.value })}
                  className="field-input min-h-24"
                  placeholder="Ridge trekking, birdwatching, cultural visits"
                />
              </label>
              <label className="field-label">
                Portfolio or social URL <span className="font-normal text-slate-600">(optional)</span>
                <input
                  type="url"
                  value={fields.portfolio_url}
                  onChange={e => setFields({ ...fields, portfolio_url: e.target.value })}
                  className="field-input"
                  placeholder="https://"
                />
              </label>
              <div className="sm:col-span-2">
                <TurnstileWidget action="guide_application" onToken={setToken} resetSignal={resetSignal} />
              </div>
              <button disabled={busy || !turnstileSiteKey} className="btn-primary sm:col-span-2">
                {busy ? 'Submitting…' : 'Submit application'}
              </button>
            </form>
          )}

          {status === 'ready' && (
            <div className="mt-7 border-t border-slate-100 pt-5">
              <Link to={latest?.status === 'approved' ? '/guide/dashboard' : '/tourist/dashboard'} className="btn-secondary btn-sm">
                Back to workspace
              </Link>
            </div>
          )}
        </section>
      </main>
      <PublicFooter />
    </div>
  )
}
