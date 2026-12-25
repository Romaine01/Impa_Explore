import { useEffect, useState } from 'react'
import { authRequest } from '../../lib/auth'
import GuidePolicyAndTransportSetup from './GuidePolicyAndTransportSetup'
import { read, type Itinerary, type Offer } from './shared'

function Field({ title, wide, children }: { title: string; wide?: boolean; children: React.ReactNode }) {
  return <label className={`field-label ${wide ? 'sm:col-span-2' : ''}`}>{title}{children}</label>
}

export function GuideTourSetup() {
  const [itineraries, setItineraries] = useState<Itinerary[]>([])
  const [offers, setOffers] = useState<Offer[]>([])
  const [message, setMessage] = useState('')
  const [failed, setFailed] = useState(false)
  const [busy, setBusy] = useState(false)
  const [offer, setOffer] = useState({ itinerarySlug: '', price: '', maximum: 8, fee: '0', policy: '', cutoffHours: 24, inclusions: '', exclusions: '' })
  const [departure, setDeparture] = useState({ offerId: '', date: '', time: '08:00', cutoffDate: '', cutoffTime: '18:00', minimum: 1, capacity: 8, price: '' })

  async function refresh() {
    try {
      setItineraries((await read<{ data: Itinerary[] }>('/api/v1/guide/itineraries')).data.filter(item => item.published))
      setOffers((await read<{ data: Offer[] }>('/api/v1/guide/offers')).data)
    } catch { setFailed(true); setMessage('Could not load tour setup.') }
  }
  useEffect(() => { void refresh() }, [])

  async function run(task: () => Promise<void>, fallback: string) {
    setBusy(true); setMessage(''); setFailed(false)
    try { await task() } catch (error) { setFailed(true); setMessage(error instanceof Error ? error.message : fallback) } finally { setBusy(false) }
  }
  function saveOffer(event: React.FormEvent) {
    event.preventDefault()
    const itinerary = itineraries.find(item => item.slug === offer.itinerarySlug)
    if (!itinerary) return
    void run(async () => {
      await authRequest('/api/v1/guide/offers', { experience_slug: itinerary.experience_slug, itinerary_slug: offer.itinerarySlug, exclusive_price: offer.price, maximum_participants: offer.maximum, reservation_fee: offer.fee, cancellation_policy: offer.policy, cancellation_cutoff_hours: offer.cutoffHours, inclusions: offer.inclusions, exclusions: offer.exclusions })
      setMessage('Tour offer saved.'); await refresh()
    }, 'Could not save offer.')
  }
  function saveDeparture(event: React.FormEvent) {
    event.preventDefault()
    void run(async () => {
      await authRequest('/api/v1/guide/departures', { offer_id: departure.offerId, date: departure.date, time: departure.time, cutoff_date: departure.cutoffDate, cutoff_time: departure.cutoffTime, minimum_participants: departure.minimum, maximum_participants: departure.capacity, price_per_person: departure.price, open: true })
      setMessage('Joiners departure opened.'); setDeparture({ ...departure, date: '', cutoffDate: '' })
    }, 'Could not create departure.')
  }

  return (
    <section className="mt-8 space-y-8">
      <GuidePolicyAndTransportSetup />
      <p role={failed ? 'alert' : 'status'} aria-live="polite" className={`min-h-5 text-sm ${failed ? 'text-red-800' : 'text-forest'}`}>{message}</p>
      <div className="rounded-2xl bg-white p-6">
        <h2 className="text-2xl font-bold text-forest">Bookable tours</h2>
        <p className="mt-2 text-sm text-slate-700">Connect a published itinerary to a guide-supplied price and cancellation policy.</p>
        {!itineraries.length && <p className="mt-4 text-sm text-slate-700">Publish an itinerary for a verified destination to create a bookable tour offer.</p>}
        <form onSubmit={saveOffer} className="mt-6 grid gap-4 sm:grid-cols-2">
          <Field title="Published itinerary"><select required value={offer.itinerarySlug} onChange={e => setOffer({ ...offer, itinerarySlug: e.target.value })} className="field-input"><option value="">Choose itinerary</option>{itineraries.map(item => <option key={item.slug} value={item.slug}>{item.title} · {item.experience_slug}</option>)}</select></Field>
          <Field title="Exclusive package price (PHP)"><input required type="number" min="0" step="0.01" value={offer.price} onChange={e => setOffer({ ...offer, price: e.target.value })} className="field-input" /></Field>
          <Field title="Maximum participants"><input required type="number" min="1" max="100" value={offer.maximum} onChange={e => setOffer({ ...offer, maximum: Number(e.target.value) })} className="field-input" /></Field>
          <Field title="Reservation fee (PHP)"><input required type="number" min="0" step="0.01" value={offer.fee} onChange={e => setOffer({ ...offer, fee: e.target.value })} className="field-input" /></Field>
          <Field title="Cancellation policy" wide><textarea required minLength={20} maxLength={1000} rows={3} value={offer.policy} onChange={e => setOffer({ ...offer, policy: e.target.value })} className="field-input" /></Field>
          <Field title="Cancellation cutoff (hours before tour)"><input required type="number" min="0" max="168" value={offer.cutoffHours} onChange={e => setOffer({ ...offer, cutoffHours: Number(e.target.value) })} className="field-input" /></Field>
          <Field title="Inclusions"><textarea maxLength={1000} value={offer.inclusions} onChange={e => setOffer({ ...offer, inclusions: e.target.value })} className="field-input" /></Field>
          <Field title="Exclusions"><textarea maxLength={1000} value={offer.exclusions} onChange={e => setOffer({ ...offer, exclusions: e.target.value })} className="field-input" /></Field>
          <button disabled={busy || !itineraries.length} className="btn-primary sm:col-span-2">{busy ? 'Saving…' : 'Save tour offer'}</button>
        </form>
      </div>
      <div className="rounded-2xl bg-white p-6">
        <h2 className="text-2xl font-bold text-forest">Scheduled Joiners tour</h2>
        <p className="mt-2 text-sm text-slate-700">Opening a departure reserves your calendar for every itinerary day. Times are Philippine time.</p>
        <form onSubmit={saveDeparture} className="mt-6 grid gap-4 sm:grid-cols-2">
          <Field title="Tour offer" wide><select required value={departure.offerId} onChange={e => setDeparture({ ...departure, offerId: e.target.value })} className="field-input"><option value="">Choose offer</option>{offers.map(item => <option key={item.id} value={item.id}>{item.experience_slug} · {item.itinerary_slug}</option>)}</select></Field>
          <Field title="Departure date"><input required type="date" value={departure.date} onChange={e => setDeparture({ ...departure, date: e.target.value })} className="field-input" /></Field>
          <Field title="Departure time"><input required type="time" value={departure.time} onChange={e => setDeparture({ ...departure, time: e.target.value })} className="field-input" /></Field>
          <Field title="Booking cutoff date"><input required type="date" value={departure.cutoffDate} onChange={e => setDeparture({ ...departure, cutoffDate: e.target.value })} className="field-input" /></Field>
          <Field title="Booking cutoff time"><input required type="time" value={departure.cutoffTime} onChange={e => setDeparture({ ...departure, cutoffTime: e.target.value })} className="field-input" /></Field>
          <Field title="Minimum participants"><input required type="number" min="1" max="100" value={departure.minimum} onChange={e => setDeparture({ ...departure, minimum: Number(e.target.value) })} className="field-input" /></Field>
          <Field title="Maximum participants"><input required type="number" min={departure.minimum} max="100" value={departure.capacity} onChange={e => setDeparture({ ...departure, capacity: Number(e.target.value) })} className="field-input" /></Field>
          <Field title="Price per person (PHP)" wide><input required type="number" min="0.01" step="0.01" value={departure.price} onChange={e => setDeparture({ ...departure, price: e.target.value })} className="field-input" /></Field>
          <button disabled={busy || !offers.length} className="btn-primary sm:col-span-2">{busy ? 'Opening…' : 'Open departure'}</button>
        </form>
      </div>
    </section>
  )
}
