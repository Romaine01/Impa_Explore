import { FormEvent, useEffect, useState } from 'react'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import PhotoAttachmentEditor from '../../components/shared/PhotoAttachmentEditor'
import { ApiValidationError, authRequest } from '../../lib/auth'

type PublishedDestination = {
  slug: string
  title: string
  location: string
  category: string
}

type DestinationSubmission = {
  slug: string
  title: string
  summary: string
  description: string
  location: string
  category: string
  activities: string
  accessibility: string
  cover_image?: string | null
  cover_alt?: string | null
  published: boolean
  verification_status: string
  updated_at: string
}

const emptyForm = () => ({
  title: '',
  location: '',
  category: '',
  summary: '',
  description: '',
  activities: '',
  accessibility: '',
})

export default function GuideDestinationsManager() {
  const [published, setPublished] = useState<PublishedDestination[]>([])
  const [submissions, setSubmissions] = useState<DestinationSubmission[]>([])
  const [form, setForm] = useState(emptyForm())
  const [editingSlug, setEditingSlug] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [withdrawing, setWithdrawing] = useState<DestinationSubmission | null>(null)

  async function load() {
    const res = await fetch('/api/v1/guide/destinations', {
      credentials: 'same-origin',
      headers: { Accept: 'application/json' },
    })
    if (!res.ok) throw new Error('Could not load destinations.')
    const json = (await res.json()) as { published: PublishedDestination[]; submissions: DestinationSubmission[] }
    setPublished(json.published || [])
    setSubmissions(json.submissions || [])
  }

  useEffect(() => {
    load().catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load Impasug-ong destinations.'))
  }, [])

  async function submit(event: FormEvent) {
    event.preventDefault()
    setError(''); setNotice('')
    setBusy(true)
    try {
      const endpoint = editingSlug
        ? `/api/v1/guide/destinations/${encodeURIComponent(editingSlug)}`
        : '/api/v1/guide/destinations'
      const result = await authRequest<{ data: DestinationSubmission; message: string }>(
        endpoint,
        form,
        editingSlug ? 'PUT' : 'POST',
      )
      setForm(emptyForm())
      setEditingSlug('')
      setNotice(result.message)
      await load()
    } catch (cause) {
      if (cause instanceof ApiValidationError) {
        setError(Object.values(cause.fields).flat()[0] || cause.message)
      } else {
        setError(cause instanceof Error ? cause.message : 'Could not save destination submission.')
      }
    } finally {
      setBusy(false)
    }
  }

  async function confirmWithdraw() {
    if (!withdrawing) return
    setBusy(true); setError('')
    try {
      await authRequest(`/api/v1/guide/destinations/${encodeURIComponent(withdrawing.slug)}`, {}, 'DELETE')
      setWithdrawing(null)
      setNotice('Pending destination submission withdrawn.')
      await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not withdraw destination submission.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="mt-8 space-y-6" aria-labelledby="guide-destinations-heading">
      <div className="surface-card p-6 sm:p-7">
        <h2 id="guide-destinations-heading" className="text-xl font-bold text-forest">
          Verified Impasug-ong destinations ({published.length})
        </h2>
        <p className="mt-2 text-sm text-slate-700">
          Associate these verified Impasug-ong destinations with your offered services above and your published tour itineraries.
        </p>
        {published.length > 0 && (
          <div className="mt-4 flex flex-wrap gap-2">
            {published.map(dest => (
              <span
                key={dest.slug}
                className="rounded-full border border-green-950/15 bg-paper-subtle px-3 py-1.5 text-xs font-semibold text-forest"
                title={dest.location}
              >
                {dest.title}{dest.location ? ` · ${dest.location.split(',')[0]}` : ''}
              </span>
            ))}
          </div>
        )}
      </div>

      <div className="grid gap-6 xl:grid-cols-[minmax(0,1.35fr)_minmax(18rem,1fr)]">
        <div className="surface-card p-6 sm:p-7">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h3 className="text-xl font-bold text-forest">
              {editingSlug ? 'Edit pending destination submission' : 'Submit a new Impasug-ong destination'}
            </h3>
            {editingSlug && (
              <button
                type="button"
                onClick={() => { setEditingSlug(''); setForm(emptyForm()) }}
                className="btn-secondary btn-sm"
              >
                Cancel edit
              </button>
            )}
          </div>
          <p className="mt-2 text-sm text-slate-700">
            Propose an Impasug-ong destination not yet listed above. Submissions undergo platform verification before appearing publicly. ImpaExplore review is independent and does not represent LGU or Tourism Office accreditation.
          </p>

          {error && <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
          {notice && <p role="status" className="mt-4 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">{notice}</p>}

          <form onSubmit={submit} className="mt-6 space-y-4">
            <div className="grid gap-4 sm:grid-cols-2">
              <label className="field-label">
                Destination name
                <input
                  required
                  minLength={3}
                  maxLength={120}
                  value={form.title}
                  onChange={e => setForm({ ...form, title: e.target.value })}
                  placeholder="e.g. Gantungan View Deck"
                  className="field-input"
                />
              </label>
              <label className="field-label">
                Barangay / location in Impasug-ong
                <input
                  required
                  minLength={3}
                  maxLength={200}
                  value={form.location}
                  onChange={e => setForm({ ...form, location: e.target.value })}
                  placeholder="e.g. Barangay Impalutao, Impasug-ong"
                  className="field-input"
                />
              </label>
            </div>

            <div className="grid gap-4 sm:grid-cols-2">
              <label className="field-label">
                Category
                <input
                  required
                  minLength={2}
                  maxLength={120}
                  value={form.category}
                  onChange={e => setForm({ ...form, category: e.target.value })}
                  placeholder="e.g. Ridge Trail, Waterfall, Cultural Site"
                  className="field-input"
                />
              </label>
              <label className="field-label">
                Short summary <span className="font-normal text-slate-600">(optional, up to 160 chars)</span>
                <input
                  maxLength={160}
                  value={form.summary}
                  onChange={e => setForm({ ...form, summary: e.target.value })}
                  className="field-input"
                />
              </label>
            </div>

            <label className="field-label">
              Description (20 to 4,000 characters)
              <textarea
                required
                minLength={20}
                maxLength={4000}
                rows={4}
                value={form.description}
                onChange={e => setForm({ ...form, description: e.target.value })}
                placeholder="Share factual landscape, cultural context, and visitor expectations without unverified fees or claims."
                className="field-input"
              />
            </label>

            <div className="grid gap-4 sm:grid-cols-2">
              <label className="field-label">
                Activities <span className="font-normal text-slate-600">(optional)</span>
                <input
                  maxLength={500}
                  value={form.activities}
                  onChange={e => setForm({ ...form, activities: e.target.value })}
                  placeholder="Ridge hiking, birdwatching"
                  className="field-input"
                />
              </label>
              <label className="field-label">
                Access information <span className="font-normal text-slate-600">(optional)</span>
                <input
                  maxLength={500}
                  value={form.accessibility}
                  onChange={e => setForm({ ...form, accessibility: e.target.value })}
                  placeholder="Trail jump-off, road condition, 4x4/habal-habal access"
                  className="field-input"
                />
              </label>
            </div>

            <button disabled={busy} className="btn-primary">
              {busy ? 'Saving…' : editingSlug ? 'Save pending submission' : 'Submit destination for verification'}
            </button>
          </form>
        </div>

        <aside className="space-y-4">
          <h3 className="text-xl font-bold text-forest">Your destination submissions</h3>
          {submissions.length === 0 ? (
            <p className="surface-card p-5 text-sm text-slate-700">
              You have not submitted any custom destinations yet.
            </p>
          ) : (
            <ul className="space-y-3">
              {submissions.map(sub => (
                <li key={sub.slug} className="surface-card p-5">
                  <div className="flex flex-wrap items-start justify-between gap-2">
                    <div>
                      <p className="font-bold text-slate-900">{sub.title}</p>
                      <p className="mt-0.5 text-xs text-slate-600">{sub.location}</p>
                    </div>
                    <span className={`rounded-full px-2.5 py-1 text-xs font-bold ${
                      sub.published ? 'bg-forest-soft text-forest' : 'bg-amber-100 text-amber-950'
                    }`}>
                      {sub.published ? 'Verified & published' : 'Pending verification'}
                    </span>
                  </div>
                  <p className="mt-2 line-clamp-2 text-xs text-slate-700">{sub.summary || sub.description}</p>
                  {!sub.published && (
                    <>
                      <div className="mt-4">
                        <PhotoAttachmentEditor
                          title="Destination photograph"
                          currentPhoto={sub.cover_image ? { url: sub.cover_image, alt: sub.cover_alt } : null}
                          uploadUrl={`/api/v1/guide/destinations/${encodeURIComponent(sub.slug)}/photos`}
                          removeUrl={`/api/v1/guide/destinations/${encodeURIComponent(sub.slug)}/photos`}
                          compact
                          embedded
                          disabled={busy}
                          onUploaded={load}
                          onRemoved={load}
                        />
                      </div>
                      <div className="mt-4 flex flex-wrap gap-2 border-t border-slate-100 pt-3">
                        <button
                          type="button"
                          onClick={() => {
                            setEditingSlug(sub.slug)
                            setForm({
                              title: sub.title,
                              location: sub.location,
                              category: sub.category,
                              summary: sub.summary,
                              description: sub.description,
                              activities: sub.activities,
                              accessibility: sub.accessibility,
                            })
                          }}
                          className="btn-secondary btn-sm"
                        >
                          Edit
                        </button>
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => setWithdrawing(sub)}
                          className="btn-danger btn-sm"
                        >
                          Withdraw
                        </button>
                      </div>
                    </>
                  )}
                </li>
              ))}
            </ul>
          )}
        </aside>
      </div>

      <ConfirmDialog
        open={!!withdrawing}
        title={withdrawing ? `Withdraw “${withdrawing.title}”` : 'Withdraw submission'}
        description="Remove this pending destination submission before verification?"
        confirmLabel="Withdraw submission"
        tone="danger"
        busy={busy}
        onConfirm={() => void confirmWithdraw()}
        onCancel={() => setWithdrawing(null)}
      />
    </section>
  )
}
