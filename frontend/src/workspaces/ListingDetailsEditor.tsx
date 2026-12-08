import { FormEvent, useEffect, useState } from 'react'
import { authRequest } from '../lib/auth'

type Kind = 'destinations' | 'experiences'
type ListingRecord = {
  slug: string
  title: string
  summary: string
  description: string
  destination_slug: string
  location: string
  category: string
  activities: string
  accessibility: string
  transportation: string
  safety_reminders: string
  entrance_information: string
  difficulty: string
  estimated_duration: string
  tour_type: string
}

const fields: { key: keyof Omit<ListingRecord, 'slug'>; label: string }[] = [
  { key: 'location', label: 'Location' },
  { key: 'category', label: 'Category' },
  { key: 'activities', label: 'Activities (comma separated)' },
  { key: 'accessibility', label: 'Accessibility' },
  { key: 'transportation', label: 'Transportation' },
  { key: 'safety_reminders', label: 'Safety reminders' },
  { key: 'entrance_information', label: 'Entrance information' },
  { key: 'difficulty', label: 'Difficulty' },
  { key: 'estimated_duration', label: 'Estimated duration' },
  { key: 'tour_type', label: 'Tour type' },
]

export default function ListingDetailsEditor({ kind }: { kind: Kind }) {
  const [items, setItems] = useState<ListingRecord[]>([])
  const [selected, setSelected] = useState('')
  const [form, setForm] = useState<ListingRecord | null>(null)
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)
  const [destinations, setDestinations] = useState<{ slug: string; title: string }[]>([])

  useEffect(() => {
    fetch(`/api/v1/admin/marketplace/${kind}`, { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(response => (response.ok ? response.json() : Promise.reject(new Error('Could not load listings.'))))
      .then((result: { data: ListingRecord[] }) => setItems(result.data))
      .catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load listings.'))
  }, [kind])

  useEffect(() => {
    if (kind !== 'experiences') return
    fetch('/api/v1/admin/marketplace/destinations', { credentials: 'same-origin' })
      .then(response => (response.ok ? response.json() : Promise.reject(new Error('Could not load destinations.'))))
      .then((result: { data: { slug: string; title: string; published: boolean; archived?: boolean; closed?: boolean }[] }) =>
        setDestinations(result.data.filter(item => item.published && !item.archived && !item.closed)),
      )
      .catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load destinations.'))
  }, [kind])

  function select(slug: string) {
    setSelected(slug)
    const item = items.find(entry => entry.slug === slug)
    setForm(
      item
        ? (Object.fromEntries(
            (['slug', 'title', 'summary', 'description', 'destination_slug', ...fields.map(field => field.key)] as const).map(key => [key, item[key] || '']),
          ) as ListingRecord)
        : null,
    )
  }

  async function save(event: FormEvent) {
    event.preventDefault()
    if (!form) return
    setBusy(true); setError(''); setMessage('')
    try {
      await authRequest(`/api/v1/admin/marketplace/${kind}/${encodeURIComponent(selected)}`, form, 'PUT')
      setMessage('Details saved. Review the listing before publishing.')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not save details.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="surface-card mt-8 max-w-3xl p-6 sm:p-7">
      <h2 className="text-xl font-bold text-forest">Visitor details</h2>
      <p className="mt-2 text-sm text-slate-700">Record only information that has been verified. Leave unknown details empty.</p>

      <label className="field-label mt-5">
        Listing
        <select value={selected} onChange={event => select(event.target.value)} className="field-input">
          <option value="">Select a listing</option>
          {items.map(item => <option key={item.slug} value={item.slug}>{item.title}</option>)}
        </select>
      </label>

      {form && (
        <form onSubmit={save} className="mt-5 grid gap-4 sm:grid-cols-2">
          {kind === 'experiences' && (
            <label className="field-label sm:col-span-2">
              Published destination
              <select required value={form.destination_slug} onChange={event => setForm({ ...form, destination_slug: event.target.value })} className="field-input">
                <option value="">Choose a destination</option>
                {destinations.map(item => <option key={item.slug} value={item.slug}>{item.title}</option>)}
              </select>
            </label>
          )}
          {fields
            .filter(field => kind === 'destinations' || !['accessibility', 'entrance_information', 'safety_reminders'].includes(field.key))
            .map(field => (
              <label key={field.key} className="field-label">
                {field.label}
                <textarea maxLength={500} rows={2} value={form[field.key]} onChange={event => setForm({ ...form, [field.key]: event.target.value })} className="field-input" />
              </label>
            ))}
          <button disabled={busy} className="btn-primary sm:col-span-2">
            {busy ? 'Saving…' : 'Save details'}
          </button>
        </form>
      )}

      {error && <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
      {message && <p role="status" className="mt-4 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">{message}</p>}
    </section>
  )
}
