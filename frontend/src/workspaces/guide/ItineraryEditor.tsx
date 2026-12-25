import { FormEvent, useEffect, useState } from 'react'

type Activity = { day: number; time: string; title: string; details: string }
type PublishedDestination = { slug: string; title: string; location: string }
type Itinerary = {
  slug: string
  title: string
  experience_slug: string
  destination_slug?: string
  tour_type: string
  duration_type: string
  meeting_point: string
  instructions: string
  activities: Activity[]
  published: boolean
  version: number
}

function slugifyTour(title: string): string {
  return title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 80)
}

const empty = (): Omit<Itinerary, 'slug' | 'version'> => ({
  title: '',
  experience_slug: '',
  destination_slug: '',
  tour_type: 'exclusive',
  duration_type: 'half_day',
  meeting_point: '',
  instructions: '',
  activities: [{ day: 1, time: '08:00', title: '', details: '' }],
  published: false,
})

export default function ItineraryEditor() {
  const [items, setItems] = useState<Itinerary[]>([])
  const [destinations, setDestinations] = useState<PublishedDestination[]>([])
  const [form, setForm] = useState(empty())
  const [editing, setEditing] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')

  async function load() {
    const [itinerariesRes, destinationsRes] = await Promise.all([
      fetch('/api/v1/guide/itineraries', { credentials: 'same-origin', headers: { Accept: 'application/json' } }),
      fetch('/api/v1/guide/destinations', { credentials: 'same-origin', headers: { Accept: 'application/json' } }),
    ])
    if (!itinerariesRes.ok) throw new Error('Could not load itineraries.')
    setItems((await itinerariesRes.json() as { data: Itinerary[] }).data)
    if (destinationsRes.ok) {
      const destJson = await destinationsRes.json() as { published: PublishedDestination[] }
      setDestinations(destJson.published || [])
    }
  }

  useEffect(() => {
    load().catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load itineraries.'))
  }, [])

  function activity(index: number, change: Partial<Activity>) {
    setForm(previous => ({ ...previous, activities: previous.activities.map((item, i) => (i === index ? { ...item, ...change } : item)) }))
  }

  function move(index: number, direction: number) {
    const next = [...form.activities]
    const target = index + direction
    if (target < 0 || target >= next.length) return
    ;[next[index], next[target]] = [next[target], next[index]]
    setForm({ ...form, activities: next })
  }

  async function save(event: FormEvent) {
    event.preventDefault(); setBusy(true); setError(''); setMessage('')
    try {
      const csrf = await fetch('/api/v1/auth/csrf', { credentials: 'same-origin' })
      if (!csrf.ok) throw new Error('Could not start a secure session.')
      const { token } = await csrf.json() as { token: string }
      const response = await fetch(`/api/v1/guide/itineraries${editing ? `/${encodeURIComponent(editing)}` : ''}`, {
        method: editing ? 'PUT' : 'POST',
        credentials: 'same-origin',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-TOKEN': token },
        body: JSON.stringify(form),
      })
      if (!response.ok) throw new Error('Could not save the itinerary. Check the schedule and try again.')
      await load()
      setMessage(form.published ? 'Published itinerary saved.' : 'Draft itinerary saved.')
      setForm(empty())
      setEditing('')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not save.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="mt-8 grid gap-8 xl:grid-cols-[minmax(0,2fr)_minmax(15rem,1fr)]">
      <section className="surface-card p-6 sm:p-7">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-xl font-bold text-forest">{editing ? 'Edit itinerary' : 'New itinerary'}</h2>
          {editing && (
            <button type="button" onClick={() => { setEditing(''); setForm(empty()) }} className="btn-secondary btn-sm">
              Cancel edit
            </button>
          )}
        </div>
        <p className="mt-2 text-sm text-slate-700">Arrange each activity in chronological order. Published schedules linked to a verified destination become bookable tour listings on your guide profile and the Guided Tours directory.</p>

        {error && <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
        {message && <p role="status" className="mt-4 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">{message}</p>}

        <form onSubmit={save} className="mt-6 space-y-5">
          <div className="grid gap-4 sm:grid-cols-2">
            <label className="field-label">
              Itinerary title
              <input
                required
                maxLength={120}
                className="field-input"
                value={form.title}
                onChange={e => {
                  const title = e.target.value
                  setForm(prev => ({
                    ...prev,
                    title,
                    experience_slug: !editing && (!prev.experience_slug || prev.experience_slug === slugifyTour(prev.title))
                      ? slugifyTour(title)
                      : prev.experience_slug,
                  }))
                }}
              />
            </label>
            <label className="field-label">
              Tour package slug
              <input required maxLength={120} className="field-input" value={form.experience_slug} onChange={e => setForm({ ...form, experience_slug: e.target.value })} placeholder="sunrise-ridge-trek" />
            </label>
          </div>
          <label className="field-label">
            Published Impasug-ong destination <span className="font-normal text-slate-600">(associates this tour with a verified destination)</span>
            <select
              className="field-input"
              value={form.destination_slug || ''}
              onChange={e => setForm({ ...form, destination_slug: e.target.value })}
            >
              <option value="">Choose a verified destination (optional for existing tours)</option>
              {destinations.map(dest => (
                <option key={dest.slug} value={dest.slug}>
                  {dest.title}{dest.location ? ` · ${dest.location.split(',')[0]}` : ''}
                </option>
              ))}
            </select>
          </label>
          <div className="grid gap-4 sm:grid-cols-2">
            <label className="field-label">
              Tour type
              <select className="field-input" value={form.tour_type} onChange={e => setForm({ ...form, tour_type: e.target.value })}>
                <option value="exclusive">Exclusive</option>
                <option value="joiners">Joiners</option>
                <option value="both">Both</option>
              </select>
            </label>
            <label className="field-label">
              Duration
              <select className="field-input" value={form.duration_type} onChange={e => setForm({ ...form, duration_type: e.target.value })}>
                <option value="half_day">Half day</option>
                <option value="full_day">Full day</option>
                <option value="multi_day">Multi day</option>
              </select>
            </label>
          </div>
          <label className="field-label">
            Meeting point
            <input required maxLength={200} className="field-input" value={form.meeting_point} onChange={e => setForm({ ...form, meeting_point: e.target.value })} />
          </label>
          <label className="field-label">
            Visitor instructions <span className="font-normal text-slate-600">(optional)</span>
            <textarea maxLength={1000} rows={3} className="field-input" value={form.instructions} onChange={e => setForm({ ...form, instructions: e.target.value })} />
          </label>

          <div className="space-y-4">
            <h3 className="text-lg font-bold text-forest">Activity schedule</h3>
            {form.activities.map((step, index) => (
              <fieldset key={index} className="rounded-xl border border-slate-200 bg-paper-subtle/60 p-4">
                <legend className="px-1.5 text-sm font-bold text-forest">Activity {index + 1}</legend>
                <div className="grid gap-3 sm:grid-cols-2">
                  <label className="field-label">
                    Day
                    <input type="number" min={1} max={14} required className="field-input" value={step.day} onChange={e => activity(index, { day: Number(e.target.value) })} />
                  </label>
                  <label className="field-label">
                    Time
                    <input type="time" required className="field-input" value={step.time} onChange={e => activity(index, { time: e.target.value })} />
                  </label>
                </div>
                <label className="field-label mt-3">
                  Activity title
                  <input required maxLength={120} className="field-input" value={step.title} onChange={e => activity(index, { title: e.target.value })} />
                </label>
                <label className="field-label mt-3">
                  Details
                  <textarea maxLength={1000} rows={2} className="field-input" value={step.details} onChange={e => activity(index, { details: e.target.value })} />
                </label>
                <div className="mt-3 flex flex-wrap gap-2">
                  <button type="button" onClick={() => move(index, -1)} disabled={index === 0} className="btn-secondary btn-sm">Move up</button>
                  <button type="button" onClick={() => move(index, 1)} disabled={index === form.activities.length - 1} className="btn-secondary btn-sm">Move down</button>
                  <button
                    type="button"
                    disabled={form.activities.length === 1}
                    onClick={() => setForm({ ...form, activities: form.activities.filter((_, i) => i !== index) })}
                    className="btn-secondary btn-sm text-red-800"
                  >
                    Remove
                  </button>
                </div>
              </fieldset>
            ))}
            <button
              type="button"
              disabled={form.activities.length >= 60}
              onClick={() => setForm({ ...form, activities: [...form.activities, { day: 1, time: '08:00', title: '', details: '' }] })}
              className="btn-secondary btn-sm"
            >
              Add activity
            </button>
          </div>

          <label className="flex items-center gap-3 text-sm font-semibold text-forest">
            <input type="checkbox" checked={form.published} onChange={e => setForm({ ...form, published: e.target.checked })} />
            <span>Publish this schedule to visitors</span>
          </label>
          <button disabled={busy} className="btn-primary">
            {busy ? 'Saving…' : 'Save itinerary'}
          </button>
        </form>
      </section>

      <aside>
        <h2 className="text-xl font-bold text-forest">Your itineraries</h2>
        {items.length === 0 ? (
          <p className="surface-card mt-4 p-5 text-sm text-slate-700">No schedules yet. Create your first draft.</p>
        ) : (
          <ul className="mt-4 space-y-3">
            {items.map(item => (
              <li key={item.slug} className="surface-card p-5">
                <div className="flex items-start justify-between gap-2">
                  <p className="font-bold text-slate-900">{item.title}</p>
                  <span className={`rounded-full px-2.5 py-0.5 text-xs font-bold ${item.published ? 'bg-forest-soft text-forest' : 'bg-slate-100 text-slate-700'}`}>
                    {item.published ? 'Published' : 'Draft'}
                  </span>
                </div>
                <p className="mt-1 text-xs text-slate-600 tabular-nums">Version {item.version} · {item.experience_slug}</p>
                <button
                  type="button"
                  className="btn-secondary btn-sm mt-3"
                  onClick={() => {
                    setEditing(item.slug)
                    setForm({
                      title: item.title,
                      experience_slug: item.experience_slug,
                      destination_slug: item.destination_slug || '',
                      tour_type: item.tour_type,
                      duration_type: item.duration_type,
                      meeting_point: item.meeting_point,
                      instructions: item.instructions,
                      activities: item.activities,
                      published: item.published,
                    })
                  }}
                >
                  Edit schedule
                </button>
              </li>
            ))}
          </ul>
        )}
      </aside>
    </div>
  )
}
