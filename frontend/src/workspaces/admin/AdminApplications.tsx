import { useEffect, useState } from 'react'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import { EmptyState } from '../../components/shared/DesignPrimitives'
import { authRequest } from '../../lib/auth'

type Application = {
  id: string
  user_id: string
  phone: string
  experience: string
  specialties: string[]
  portfolio_url?: string
  document_name: string
  status: string
}

export default function AdminApplications() {
  const [items, setItems] = useState<Application[]>([])
  const [state, setState] = useState<'loading' | 'ready' | 'error'>('loading')
  const [busy, setBusy] = useState(false)
  const [message, setMessage] = useState('')
  const [dialogError, setDialogError] = useState('')
  const [pendingDecision, setPendingDecision] = useState<{ item: Application; status: 'approved' | 'rejected' } | null>(null)

  async function load() {
    const response = await fetch('/api/v1/admin/guide-applications', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
    if (!response.ok) throw new Error('Could not load applications.')
    const result = await response.json() as { data: Application[] }
    setItems(result.data)
    setState('ready')
  }

  useEffect(() => { load().catch(() => setState('error')) }, [])

  async function confirmDecision() {
    if (!pendingDecision) return
    setBusy(true); setMessage(''); setDialogError('')
    try {
      await authRequest(`/api/v1/admin/guide-applications/${encodeURIComponent(pendingDecision.item.id)}/decision`, { status: pendingDecision.status })
      const nextStatus = pendingDecision.status
      setPendingDecision(null)
      await load()
      setMessage(`Application ${nextStatus}.`)
    } catch (cause) {
      setDialogError(cause instanceof Error ? cause.message : 'Could not update the application.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="mt-8" aria-label="Pending guide applications">
      <h2 className="text-xl font-bold text-forest">Pending applications</h2>

      {state === 'loading' && (
        <div role="status" className="surface-card mt-5 space-y-3 p-6">
          <div className="skeleton-block h-6 w-1/3" />
          <div className="skeleton-block h-20 w-full" />
        </div>
      )}
      {state === 'error' && (
        <p role="alert" className="mt-5 rounded-xl border border-red-900/15 bg-red-50 p-4 text-sm text-red-800">
          Could not load applications. Reload to try again.
        </p>
      )}
      {message && (
        <p role="status" className="mt-5 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">
          {message}
        </p>
      )}

      {state === 'ready' && (
        items.length === 0 ? (
          <div className="mt-5">
            <EmptyState
              title="No applications awaiting review"
              description="All submitted guide applications have been processed."
            />
          </div>
        ) : (
          <>
            <p className="mt-3 text-sm text-slate-700">
              Each application records a supporting document filename. Verify external supporting evidence before approving platform participation.
            </p>
            <ul className="mt-5 space-y-5">
              {items.map(item => (
                <li key={item.id} className="surface-card p-6">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <h3 className="text-lg font-bold text-forest">Application from account {item.user_id}</h3>
                    <span className="rounded-full bg-forest-soft px-3 py-1 text-xs font-bold capitalize text-forest">{item.status}</span>
                  </div>
                  <dl className="mt-4 grid gap-4 text-sm sm:grid-cols-2">
                    <div>
                      <dt className="font-semibold text-forest">Mobile</dt>
                      <dd className="mt-0.5 break-words text-slate-800">{item.phone}</dd>
                    </div>
                    <div>
                      <dt className="font-semibold text-forest">Document listed</dt>
                      <dd className="mt-0.5 break-words font-mono text-xs text-slate-700">{item.document_name}</dd>
                    </div>
                    {item.portfolio_url && (
                      <div className="sm:col-span-2">
                        <dt className="font-semibold text-forest">Portfolio URL</dt>
                        <dd className="mt-0.5 break-all text-slate-700">{item.portfolio_url}</dd>
                      </div>
                    )}
                    <div className="sm:col-span-2">
                      <dt className="font-semibold text-forest">Experience</dt>
                      <dd className="mt-1 whitespace-pre-line break-words text-slate-800">{item.experience}</dd>
                    </div>
                    <div className="sm:col-span-2">
                      <dt className="font-semibold text-forest">Specialties</dt>
                      <dd className="mt-1 flex flex-wrap gap-1.5">
                        {item.specialties.map(spec => (
                          <span key={spec} className="rounded-full bg-paper-subtle px-2.5 py-1 text-xs font-medium text-slate-800">{spec}</span>
                        ))}
                      </dd>
                    </div>
                  </dl>
                  <div className="mt-6 flex flex-wrap gap-3 border-t border-slate-100 pt-4">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => { setDialogError(''); setPendingDecision({ item, status: 'approved' }) }}
                      className="btn-primary btn-sm"
                    >
                      Approve application
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => { setDialogError(''); setPendingDecision({ item, status: 'rejected' }) }}
                      className="btn-danger btn-sm"
                    >
                      Reject application
                    </button>
                  </div>
                </li>
              ))}
            </ul>
          </>
        )
      )}

      <ConfirmDialog
        open={!!pendingDecision}
        title={pendingDecision?.status === 'approved' ? 'Approve guide application' : 'Reject guide application'}
        description={
          pendingDecision?.status === 'approved'
            ? `Approve account ${pendingDecision.item.user_id} for Guide Workspace participation? The applicant will receive guide access.`
            : `Reject this guide application from account ${pendingDecision?.item.user_id || ''}? The applicant can submit a revised application later.`
        }
        confirmLabel={pendingDecision?.status === 'approved' ? 'Approve guide' : 'Reject application'}
        tone={pendingDecision?.status === 'rejected' ? 'danger' : 'default'}
        busy={busy}
        error={dialogError}
        onConfirm={() => void confirmDecision()}
        onCancel={() => setPendingDecision(null)}
      />
    </section>
  )
}
