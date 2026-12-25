import { FormEvent, useEffect, useState } from 'react'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import { EmptyState } from '../../components/shared/DesignPrimitives'
import { authRequest } from '../../lib/auth'

type Listing = {
  slug: string
  title: string
  summary: string
  description: string
  location?: string
  category?: string
  published: boolean
  archived?: boolean
  closed?: boolean
  submitted_by_guide_name?: string
  verification_status?: string
  last_verified_date?: string
}

export function AdminMarketplace({ kind = 'destinations' }: { kind?: 'destinations' }) {
  const [items, setItems] = useState<Listing[]>([])
  const [form, setForm] = useState({ title: '', summary: '', description: '', location: '', category: '' })
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)
  const [loading, setLoading] = useState(true)
  const [editing, setEditing] = useState('')
  const [archiving, setArchiving] = useState<Listing | null>(null)
  const [archiveError, setArchiveError] = useState('')

  async function load() {
    const response = await fetch(`/api/v1/admin/marketplace/${kind}`, { credentials: 'same-origin', headers: { Accept: 'application/json' } })
    if (!response.ok) throw new Error('Could not load records.')
    const data = await response.json() as { data: Listing[] }
    setItems(data.data)
  }

  useEffect(() => {
    setLoading(true)
    load().catch(e => setError(e.message)).finally(() => setLoading(false))
  }, [kind])

  async function save(event: FormEvent) {
    event.preventDefault(); setBusy(true); setError(''); setMessage('')
    try {
      await authRequest(`/api/v1/admin/marketplace/${kind}${editing ? `/${encodeURIComponent(editing)}` : ''}`, form, editing ? 'PUT' : 'POST')
      setForm({ title: '', summary: '', description: '', location: '', category: '' })
      setEditing('')
      setMessage('Draft saved. Publish it when its details are verified.')
      await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not save.')
    } finally {
      setBusy(false)
    }
  }

  async function publication(item: Listing) {
    setBusy(true); setError('')
    try {
      await authRequest(`/api/v1/admin/marketplace/${kind}/${encodeURIComponent(item.slug)}/publication`, { published: !item.published })
      await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not change publication.')
    } finally {
      setBusy(false)
    }
  }

  async function toggleAvailability(item: Listing) {
    setBusy(true); setError('')
    try {
      await authRequest(`/api/v1/admin/destinations/${encodeURIComponent(item.slug)}/availability`, { closed: !item.closed })
      await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not update availability.')
    } finally {
      setBusy(false)
    }
  }

  async function confirmArchive() {
    if (!archiving) return
    setBusy(true); setArchiveError(''); setError('')
    try {
      await authRequest(`/api/v1/admin/marketplace/${kind}/${encodeURIComponent(archiving.slug)}/archive`, {})
      setArchiving(null)
      await load()
    } catch (cause) {
      setArchiveError(cause instanceof Error ? cause.message : 'Could not archive the listing.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="mt-8 grid gap-8 xl:grid-cols-[minmax(0,1fr)_minmax(18rem,1fr)]">
      {error && <p role="alert" className="rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800 xl:col-span-2">{error}</p>}
      {message && <p role="status" className="rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest xl:col-span-2">{message}</p>}

      <section className="surface-card p-6">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-xl font-bold text-forest">{editing ? 'Edit listing' : 'Create a draft'}</h2>
          {editing && (
            <button
              type="button"
              onClick={() => { setEditing(''); setForm({ title: '', summary: '', description: '', location: '', category: '' }) }}
              className="btn-secondary btn-sm"
            >
              Cancel edit
            </button>
          )}
        </div>
        <p className="mt-2 text-sm text-slate-700">Add only verified visitor information. Drafts remain private until published.</p>
        <form onSubmit={save} className="mt-6 space-y-4">
          <label className="field-label">
            Name
            <input required maxLength={120} className="field-input" value={form.title} onChange={e => setForm({ ...form, title: e.target.value })} />
          </label>
          <label className="field-label">
            Short summary
            <input required maxLength={160} className="field-input" value={form.summary} onChange={e => setForm({ ...form, summary: e.target.value })} />
          </label>
          <label className="field-label">
            Description
            <textarea required minLength={20} maxLength={4000} rows={6} className="field-input" value={form.description} onChange={e => setForm({ ...form, description: e.target.value })} />
          </label>
          <div className="grid gap-4 sm:grid-cols-2">
            <label className="field-label">
              Location
              <input maxLength={200} className="field-input" value={form.location} onChange={e => setForm({ ...form, location: e.target.value })} />
            </label>
            <label className="field-label">
              Category
              <input maxLength={120} className="field-input" value={form.category} onChange={e => setForm({ ...form, category: e.target.value })} />
            </label>
          </div>
          <button disabled={busy} className="btn-primary">
            {busy ? 'Saving…' : 'Save draft'}
          </button>
        </form>
      </section>

      <section>
        <h2 className="text-xl font-bold text-forest">Listings</h2>
        {loading ? (
          <div role="status" className="mt-5 space-y-3">
            <div className="skeleton-block h-24 w-full" />
            <div className="skeleton-block h-24 w-full" />
          </div>
        ) : items.length === 0 ? (
          <p className="surface-card mt-5 p-6 text-sm text-slate-700">No listings created yet.</p>
        ) : (
          <ul className="mt-5 space-y-3">
            {items.map(item => {
              const badge = item.archived ? 'Archived' : item.closed ? 'Closed' : item.published ? 'Published' : 'Draft'
              return (
                <li key={item.slug} className="surface-card p-5">
                  <div className="flex flex-wrap items-start justify-between gap-2">
                    <div>
                      <h3 className="font-bold text-slate-900">{item.title}</h3>
                      <p className="mt-0.5 font-mono text-xs text-slate-500">{item.slug}</p>
                      {(item.submitted_by_guide_name || item.verification_status || item.last_verified_date) && (
                        <p className="mt-1 text-xs text-slate-600">
                          {[
                            item.submitted_by_guide_name ? `Submitted by guide: ${item.submitted_by_guide_name}` : '',
                            item.verification_status ? `Verification: ${item.verification_status.replaceAll('_', ' ')}` : '',
                            item.last_verified_date ? `Verified: ${item.last_verified_date}` : '',
                          ].filter(Boolean).join(' · ')}
                        </p>
                      )}
                    </div>
                    <span className={`rounded-full px-2.5 py-1 text-xs font-bold ${
                      item.archived || item.closed ? 'bg-amber-100 text-amber-950' : item.published ? 'bg-forest-soft text-forest' : 'bg-slate-100 text-slate-700'
                    }`}>
                      {badge}
                    </span>
                  </div>
                  {!item.archived && (
                    <div className="mt-4 flex flex-wrap gap-2">
                      <button
                        type="button"
                        onClick={() => {
                          setEditing(item.slug)
                          setForm({ title: item.title, summary: item.summary, description: item.description, location: item.location || '', category: item.category || '' })
                        }}
                        className="btn-secondary btn-sm"
                      >
                        Edit
                      </button>
                      <button type="button" disabled={busy} onClick={() => void publication(item)} className="btn-primary btn-sm">
                        {item.published ? 'Unpublish' : 'Publish'}
                      </button>
                      {kind === 'destinations' && (
                        <button type="button" disabled={busy} onClick={() => void toggleAvailability(item)} className="btn-secondary btn-sm">
                          {item.closed ? 'Reopen' : 'Close'}
                        </button>
                      )}
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => { setArchiveError(''); setArchiving(item) }}
                        className="btn-danger btn-sm"
                      >
                        Archive
                      </button>
                    </div>
                  )}
                </li>
              )
            })}
          </ul>
        )}
      </section>

      <ConfirmDialog
        open={!!archiving}
        title={archiving ? `Archive “${archiving.title}”` : 'Archive listing'}
        description="Archived listings are removed from public directories and cannot be restored from this screen."
        confirmLabel="Archive listing"
        tone="danger"
        busy={busy}
        error={archiveError}
        onConfirm={() => void confirmArchive()}
        onCancel={() => setArchiving(null)}
      />
    </div>
  )
}

export function GuideProfileEditor({ section = 'Public Profile' }: { section?: string }) {
  const [form, setForm] = useState({
    name: '', biography: '', messenger_url: '', instagram_url: '', facebook_url: '', tiktok_url: '', youtube_url: '',
    specialties: '', destinations: '', services: '', transportation: '', inclusions: '', exclusions: '', starting_price: '',
  })
  const [busy, setBusy] = useState(false)
  const [message, setMessage] = useState('')
  const [error, setError] = useState('')

  useEffect(() => {
    fetch('/api/v1/guide/profile', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(r => { if (!r.ok) throw new Error('Could not load your profile.'); return r.json() })
      .then((r: { data: Partial<typeof form> | null }) => {
        if (r.data) {
          setForm(previous => Object.fromEntries(Object.keys(previous).map(key => [key, r.data?.[key as keyof typeof form] || ''])) as typeof form)
        }
      })
      .catch(e => setError(e.message))
  }, [])

  async function save(event: FormEvent) {
    event.preventDefault(); setBusy(true); setError(''); setMessage('')
    try {
      const result = await authRequest<{ message: string }>('/api/v1/guide/profile', form, 'PUT')
      setMessage(result.message)
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not save your profile.')
    } finally {
      setBusy(false)
    }
  }

  const fields = section === 'Social Media'
    ? (['messenger_url', 'instagram_url', 'facebook_url', 'tiktok_url', 'youtube_url'] as const)
    : section === 'Destinations & Services'
      ? (['destinations', 'services', 'transportation', 'inclusions', 'exclusions', 'starting_price'] as const)
      : (['name', 'biography', 'specialties'] as const)

  return (
    <div className="surface-card mt-8 max-w-2xl p-6 sm:p-7">
      <h2 className="text-xl font-bold text-forest">{section}</h2>
      <p className="mt-2 text-sm text-slate-700">Saving profile edits returns your public profile to private review until approved by an administrator.</p>
      {error && <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
      {message && <p role="status" className="mt-4 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">{message}</p>}
      <form onSubmit={save} className="mt-6 space-y-5">
        {fields.map(key => (
          <label key={key} className="field-label">
            {key.replaceAll('_', ' ').replace(/^./, c => c.toUpperCase())}
            {key === 'biography' || key === 'services' || key === 'inclusions' || key === 'exclusions' ? (
              <textarea
                required={key === 'biography'}
                minLength={key === 'biography' ? 20 : undefined}
                maxLength={key === 'biography' ? 4000 : 1000}
                rows={key === 'biography' ? 6 : 3}
                className="field-input"
                value={form[key]}
                onChange={e => setForm({ ...form, [key]: e.target.value })}
              />
            ) : (
              <input
                required={key === 'name'}
                type={key.endsWith('_url') ? 'url' : 'text'}
                className="field-input"
                value={form[key]}
                onChange={e => setForm({ ...form, [key]: e.target.value })}
              />
            )}
          </label>
        ))}
        <button disabled={busy} className="btn-primary">
          {busy ? 'Saving…' : 'Save changes'}
        </button>
      </form>
    </div>
  )
}

export function AdminGuideProfiles() {
  const [items, setItems] = useState<{ slug: string; name: string; biography: string; published: boolean }[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [loading, setLoading] = useState(true)

  async function load() {
    const response = await fetch('/api/v1/admin/guide-profiles', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
    if (!response.ok) throw new Error('Could not load guide profiles.')
    setItems((await response.json() as { data: typeof items }).data)
  }

  useEffect(() => {
    load().catch(e => setError(e.message)).finally(() => setLoading(false))
  }, [])

  async function setPublished(slug: string, published: boolean) {
    setBusy(true); setError('')
    try {
      await authRequest(`/api/v1/admin/guide-profiles/${encodeURIComponent(slug)}/publication`, { published })
      await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not update this guide.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="mt-8">
      <p className="text-sm text-slate-700">Review guide profile details before publishing them to the public directory.</p>
      {error && <p role="alert" className="mt-5 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
      {loading && (
        <div className="mt-6 grid gap-5 lg:grid-cols-2">
          <div className="skeleton-block h-44 w-full" />
          <div className="skeleton-block h-44 w-full" />
        </div>
      )}
      {!loading && items.length === 0 && !error && (
        <div className="mt-6">
          <EmptyState title="No guide profiles yet" description="Approved guide applicants will appear here once they create or update their profiles." />
        </div>
      )}
      {!loading && items.length > 0 && (
        <ul className="mt-7 grid gap-5 lg:grid-cols-2">
          {items.map(item => (
            <li key={item.slug} className="surface-card flex flex-col justify-between p-6">
              <div>
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <h2 className="text-xl font-bold text-forest">{item.name}</h2>
                  <span className={`rounded-full px-3 py-1 text-xs font-bold ${item.published ? 'bg-forest-soft text-forest' : 'bg-slate-100 text-slate-700'}`}>
                    {item.published ? 'Published' : 'Private draft'}
                  </span>
                </div>
                <p className="mt-3 text-sm leading-relaxed text-slate-700">{item.biography || 'No biography written yet.'}</p>
              </div>
              <div className="mt-5 flex flex-wrap gap-3 border-t border-slate-100 pt-4">
                <button
                  disabled={busy}
                  onClick={() => void setPublished(item.slug, !item.published)}
                  className={item.published ? 'btn-secondary btn-sm' : 'btn-primary btn-sm'}
                >
                  {item.published ? 'Unpublish' : 'Approve & publish'}
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  )
}
