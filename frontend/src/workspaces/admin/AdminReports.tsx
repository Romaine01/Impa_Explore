import { useEffect, useState } from 'react'
import { authRequest } from '../../lib/auth'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import { label, manilaDateTime, money, read } from '../booking/shared'

type ResolutionEntry = {
  status: string
  moderation_action: string
  notes: string
  created_at?: string
}

type ReportRecord = {
  id: string
  booking_id: string
  target_type: string
  target_id: string
  tourist_name: string
  guide_name: string
  guide_slug: string
  experience_title: string
  category: string
  summary: string
  evidence_notes: string
  evidence_snapshot?: {
    tour_date: string
    booking_status: string
    external_payment_status: string
    total_price_cents: number
    verified_paid_cents: number
  }
  status: string
  moderation_action: string
  admin_notes: string
  resolution_history?: ResolutionEntry[]
}

export default function AdminReports() {
  const [items, setItems] = useState<ReportRecord[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [statusFilter, setStatusFilter] = useState('all')
  const [categoryFilter, setCategoryFilter] = useState('all')
  const [selected, setSelected] = useState<ReportRecord | null>(null)
  const [status, setStatus] = useState('under_review')
  const [action, setAction] = useState('note_recorded')
  const [busy, setBusy] = useState(false)
  const [dialogError, setDialogError] = useState('')

  async function load() {
    try {
      const res = await read<{ data: ReportRecord[] }>('/api/v1/admin/reports')
      setItems(res.data)
      setError('')
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not load reports.')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { void load() }, [])

  async function moderate(adminNotes: string) {
    if (!selected) return
    setBusy(true); setDialogError('')
    try {
      await authRequest(`/api/v1/admin/reports/${encodeURIComponent(selected.id)}/moderate`, {
        status,
        moderation_action: action,
        admin_notes: adminNotes,
      })
      setSelected(null)
      setNotice('Report moderation and resolution history saved.')
      await load()
    } catch (failure) {
      setDialogError(failure instanceof Error ? failure.message : 'Could not moderate report.')
    } finally {
      setBusy(false)
    }
  }

  const categories = Array.from(new Set(items.map(i => i.category))).sort()
  const visible = items.filter(i =>
    (statusFilter === 'all' || i.status === statusFilter)
    && (categoryFilter === 'all' || i.category === categoryFilter),
  )

  return (
    <section className="mt-8 space-y-6">
      <p className="text-sm text-slate-700">
        Review complaints covering misleading guide details, inappropriate reviews or photographs, unsafe tour experiences, guide no-shows, external payment disputes, and cancellation/refund complaints. Administrators moderate listings and content here without general booking oversight.
      </p>

      <div className="flex flex-wrap gap-4 rounded-2xl bg-white p-5">
        <label className="field-label">
          Status
          <select value={statusFilter} onChange={e => setStatusFilter(e.target.value)} className="field-input">
            <option value="all">All statuses</option>
            {['open', 'under_review', 'resolved', 'dismissed'].map(s => <option key={s} value={s}>{label(s)}</option>)}
          </select>
        </label>
        <label className="field-label">
          Category
          <select value={categoryFilter} onChange={e => setCategoryFilter(e.target.value)} className="field-input">
            <option value="all">All categories</option>
            {categories.map(c => <option key={c} value={c}>{label(c)}</option>)}
          </select>
        </label>
      </div>

      {error && <p role="alert" className="text-sm text-red-800">{error}</p>}
      {notice && <p role="status" aria-live="polite" className="text-sm font-semibold text-forest">{notice}</p>}
      {loading && <p role="status" className="rounded-2xl bg-white p-6 text-slate-700">Loading reports…</p>}
      {!loading && visible.length === 0 && <p className="rounded-2xl bg-white p-6 text-slate-700">No matching complaint or content reports.</p>}

      <div className="grid gap-4">
        {visible.map(item => (
          <article key={item.id} className="rounded-2xl border border-green-900/10 bg-white p-6">
            <div className="flex flex-wrap items-start justify-between gap-3">
              <div>
                <h2 className="text-lg font-bold text-forest">{label(item.category)}{item.experience_title ? ` · ${item.experience_title}` : ''}</h2>
                <p className="mt-1 text-sm text-slate-700">
                  Target: {label(item.target_type || 'booking')} · Reporter: {item.tourist_name}{item.guide_name ? ` · Guide: ${item.guide_name}` : ''}
                </p>
              </div>
              <span className="rounded-full bg-green-50 px-3 py-1 text-xs font-bold text-forest">{label(item.status)}</span>
            </div>
            <p className="mt-3 text-sm font-semibold">{item.summary}</p>
            <p className="mt-1 whitespace-pre-line text-sm text-slate-700">{item.evidence_notes}</p>
            {item.evidence_snapshot && (
              <p className="mt-3 rounded-xl bg-slate-50 p-3 text-xs text-slate-700 tabular-nums">
                Restricted booking evidence · Tour date: {item.evidence_snapshot.tour_date} · Booking: {label(item.evidence_snapshot.booking_status)} · Payment: {label(item.evidence_snapshot.external_payment_status)} · Quoted: {money(item.evidence_snapshot.total_price_cents)} · Verified paid: {money(item.evidence_snapshot.verified_paid_cents)}
              </p>
            )}
            {!!item.resolution_history?.length && (
              <details className="mt-3 text-xs text-slate-700">
                <summary className="cursor-pointer font-semibold text-forest">Resolution history ({item.resolution_history.length})</summary>
                <ul className="mt-2 space-y-1">
                  {item.resolution_history.map((entry, idx) => (
                    <li key={idx} className="rounded-lg bg-slate-50 p-2">
                      <strong>{label(entry.status)}</strong> · {label(entry.moderation_action)}{entry.created_at ? ` (${manilaDateTime(entry.created_at)})` : ''}: {entry.notes}
                    </li>
                  ))}
                </ul>
              </details>
            )}
            <div className="mt-4">
              <button
                type="button"
                onClick={() => {
                  setSelected(item)
                  setStatus(item.status === 'open' ? 'under_review' : item.status)
                  setAction(item.target_type === 'review' ? 'review_hidden' : item.target_type === 'photograph' ? 'photo_removed' : item.moderation_action || 'note_recorded')
                  setDialogError('')
                }}
                className="btn-primary btn-sm"
              >
                Moderate report
              </button>
            </div>
          </article>
        ))}
      </div>

      <ConfirmDialog
        open={!!selected}
        title={selected ? `Moderate ${label(selected.category)}` : ''}
        description="Record moderation findings or act on reported reviews, gallery photographs, or guide listings. Booking and seat records cannot be modified here."
        confirmLabel="Save moderation"
        reasonLabel="Moderation notes"
        busy={busy}
        error={dialogError}
        onConfirm={notes => void moderate(notes)}
        onCancel={() => setSelected(null)}
      >
        <div className="grid gap-3 sm:grid-cols-2">
          <label className="field-label">
            Report status
            <select value={status} onChange={e => setStatus(e.target.value)} className="field-input">
              <option value="under_review">Under review</option>
              <option value="resolved">Resolved</option>
              <option value="dismissed">Dismissed</option>
            </select>
          </label>
          <label className="field-label">
            Moderation action
            <select value={action} onChange={e => setAction(e.target.value)} className="field-input">
              <option value="note_recorded">Record moderation note</option>
              <option value="warning_issued">Issue guide warning</option>
              <option value="guide_unpublished">Unpublish guide profile</option>
              {selected?.target_type === 'review' && (
                <>
                  <option value="review_hidden">Hide reported review</option>
                  <option value="review_restored">Restore published review</option>
                </>
              )}
              {selected?.target_type === 'photograph' && (
                <option value="photo_removed">Remove reported photograph</option>
              )}
            </select>
          </label>
        </div>
      </ConfirmDialog>
    </section>
  )
}
