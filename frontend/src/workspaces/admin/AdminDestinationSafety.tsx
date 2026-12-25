import { useEffect, useState } from 'react'
import { authRequest } from '../../lib/auth'
import { label, read } from '../booking/shared'

type RestrictionItem = {
  id: string
  destination_slug: string
  severity: 'advisory' | 'restriction' | 'closure'
  title: string
  details: string
  access_requirements: string
  emergency_contact: string
  active: boolean
}

export default function AdminDestinationSafety() {
  const [destinations, setDestinations] = useState<{ slug: string; title: string }[]>([])
  const [items, setItems] = useState<RestrictionItem[]>([])
  const [form, setForm] = useState({
    destination_slug: '',
    severity: 'advisory',
    title: '',
    details: '',
    access_requirements: '',
    emergency_contact: '',
    active: true,
  })
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')

  async function load() {
    try {
      const dests = await read<{ data: { slug: string; title: string; archived?: boolean }[] }>('/api/v1/admin/marketplace/destinations')
      setDestinations(dests.data.filter(d => !d.archived))
      const list = await read<{ data: RestrictionItem[] }>('/api/v1/admin/destination-restrictions')
      setItems(list.data)
      setError('')
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not load safety restrictions.')
    }
  }

  useEffect(() => { void load() }, [])

  async function save(event: React.FormEvent) {
    event.preventDefault()
    setBusy(true); setError(''); setNotice('')
    try {
      await authRequest('/api/v1/admin/destination-restrictions', form)
      setForm({ destination_slug: form.destination_slug, severity: 'advisory', title: '', details: '', access_requirements: '', emergency_contact: '', active: true })
      setNotice('Verified safety update published. Tourists and guides with affected bookings have been notified.')
      await load()
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not publish safety restriction.')
    } finally {
      setBusy(false)
    }
  }

  async function toggle(item: RestrictionItem) {
    setBusy(true); setError('')
    try {
      await authRequest(`/api/v1/admin/destination-restrictions/${encodeURIComponent(item.id)}/toggle`, { active: !item.active })
      await load()
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not update restriction state.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="mt-8 rounded-2xl bg-white p-6">
      <h2 className="text-xl font-bold text-forest">Destination safety, closures & operational restrictions</h2>
      <p className="mt-2 text-sm text-slate-700">Publish only verified closures, activity restrictions, access requirements, and verified emergency contact numbers. Active restrictions and closures automatically notify tourists and guides with upcoming bookings.</p>

      {error && <p role="alert" className="mt-4 text-sm text-red-800">{error}</p>}
      {notice && <p role="status" aria-live="polite" className="mt-4 text-sm font-semibold text-forest">{notice}</p>}

      <form onSubmit={save} className="mt-6 grid gap-4 sm:grid-cols-2">
        <label className="field-label">
          Destination
          <select required value={form.destination_slug} onChange={e => setForm({ ...form, destination_slug: e.target.value })} className="field-input">
            <option value="">Choose destination</option>
            {destinations.map(d => <option key={d.slug} value={d.slug}>{d.title} ({d.slug})</option>)}
          </select>
        </label>
        <label className="field-label">
          Severity
          <select value={form.severity} onChange={e => setForm({ ...form, severity: e.target.value })} className="field-input">
            <option value="advisory">Safety Advisory</option>
            <option value="restriction">Activity / Access Restriction (notifies bookings)</option>
            <option value="closure">Temporary Destination Closure (closes listing & notifies bookings)</option>
          </select>
        </label>
        <label className="field-label sm:col-span-2">
          Notice title (5 to 160 characters)
          <input required minLength={5} maxLength={160} value={form.title} onChange={e => setForm({ ...form, title: e.target.value })} className="field-input" />
        </label>
        <label className="field-label sm:col-span-2">
          Verified safety details (10 to 1,500 characters)
          <textarea required minLength={10} maxLength={1500} rows={3} value={form.details} onChange={e => setForm({ ...form, details: e.target.value })} className="field-input" />
        </label>
        <label className="field-label">
          Access or gear requirements (optional)
          <input maxLength={500} value={form.access_requirements} onChange={e => setForm({ ...form, access_requirements: e.target.value })} className="field-input" />
        </label>
        <label className="field-label">
          Verified local emergency contact (optional)
          <input maxLength={300} value={form.emergency_contact} onChange={e => setForm({ ...form, emergency_contact: e.target.value })} className="field-input" />
        </label>
        <button disabled={busy} className="btn-primary sm:col-span-2">{busy ? 'Publishing…' : 'Publish safety notice'}</button>
      </form>

      {items.length > 0 && (
        <ul className="mt-6 space-y-3">
          {items.map(item => (
            <li key={item.id} className="flex flex-wrap items-start justify-between gap-3 rounded-xl border border-slate-200 p-4 text-sm">
              <div>
                <p className="font-bold text-forest">{label(item.severity)} · {item.destination_slug} · {item.title}</p>
                <p className="mt-1 text-slate-700">{item.details}</p>
                {item.access_requirements && <p className="mt-1 text-xs text-slate-600">Access: {item.access_requirements}</p>}
                {item.emergency_contact && <p className="mt-1 text-xs text-slate-600">Verified emergency contact: {item.emergency_contact}</p>}
              </div>
              <button type="button" disabled={busy} onClick={() => void toggle(item)} className="btn-secondary btn-sm">
                {item.active ? 'Deactivate' : 'Reactivate'}
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  )
}
