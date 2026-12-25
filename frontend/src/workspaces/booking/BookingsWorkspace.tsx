import { useEffect, useState } from 'react'
import { authRequest } from '../../lib/auth'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import { EmptyState } from '../../components/shared/DesignPrimitives'
import BookingCard from './BookingCard'
import BookingOperationsModal, { type OperationModalState } from './BookingOperationsModal'
import { label, manilaToday, money, read, type Booking, type Departure } from './shared'
import { TOURIST_PATHS } from '../../lib/navigation'

type Pending = { kind: 'booking'; item: Booking; action: string } | { kind: 'departure'; item: Departure; action: string }
const statuses = ['pending', 'accepted_awaiting_payment', 'confirmed', 'completed', 'declined', 'cancelled', 'expired']
const paymentStatuses = ['unpaid', 'awaiting_guide_verification', 'reservation_paid', 'partially_paid', 'fully_paid', 'disputed']

export function BookingsWorkspace({ role }: { role: 'tourist' | 'guide' }) {
  const [items, setItems] = useState<Booking[]>([])
  const [departures, setDepartures] = useState<Departure[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [busy, setBusy] = useState('')
  const [filter, setFilter] = useState('all')
  const [paymentFilter, setPaymentFilter] = useState('all')
  const [search, setSearch] = useState('')
  const [pending, setPending] = useState<Pending | null>(null)
  const [operationModal, setOperationModal] = useState<OperationModalState | null>(null)
  const [dialogError, setDialogError] = useState('')
  const [schedule, setSchedule] = useState({ date: '', time: '', cutoffDate: '', cutoffTime: '08:00' })

  async function refresh() {
    try {
      const bookings = await read<{ data: Booking[] }>(`/api/v1/${role}/bookings`)
      setItems(bookings.data)
      if (role === 'guide') setDepartures((await read<{ data: Departure[] }>('/api/v1/guide/departures')).data)
      setError('')
    } catch (failure) { setError(failure instanceof Error ? failure.message : 'Could not load bookings.') }
    finally { setLoading(false) }
  }
  useEffect(() => { void refresh() }, [role])

  function askBooking(item: Booking, action: string) { setDialogError(''); setPending({ kind: 'booking', item, action }) }
  function askDeparture(item: Departure, action: string) {
    setDialogError('')
    setSchedule({ date: item.date, time: item.time, cutoffDate: item.date, cutoffTime: '08:00' })
    setPending({ kind: 'departure', item, action })
  }
  async function confirm(reason: string) {
    if (!pending) return
    setBusy(pending.item.id); setDialogError('')
    try {
      if (pending.kind === 'booking') await authRequest(`/api/v1/${role}/bookings/${encodeURIComponent(pending.item.id)}/${pending.action}`, { reason })
      else await authRequest(`/api/v1/guide/departures/${pending.item.id}/${pending.action}`, pending.action === 'reschedule' ? { reason, date: schedule.date, time: schedule.time, cutoff_date: schedule.cutoffDate, cutoff_time: schedule.cutoffTime } : { reason, date: null, time: null, cutoff_date: null, cutoff_time: null })
      setNotice(`${label(pending.action)} completed.`)
      setPending(null)
      await refresh()
    } catch (failure) { setDialogError(failure instanceof Error ? failure.message : 'Could not complete this action.') }
    finally { setBusy('') }
  }

  const needsReason = !!pending && (pending.kind === 'departure' ? ['cancel', 'reschedule'].includes(pending.action) : pending.action === 'decline' || (pending.action === 'cancel' && role === 'guide'))
  const danger = !!pending && ['decline', 'cancel'].includes(pending.action)
  const scheduleComplete = !pending || pending.action !== 'reschedule' || (!!schedule.date && !!schedule.time && !!schedule.cutoffDate && !!schedule.cutoffTime)
  const visible = items.filter(item =>
    (filter === 'all' || item.status === filter)
    && (paymentFilter === 'all' || (item.external_payment_status || 'unpaid') === paymentFilter)
    && `${item.experience_title} ${item.guide_name} ${item.tourist_name} ${item.date}`.toLowerCase().includes(search.toLowerCase()),
  )
  const today = manilaToday()

  function describe() {
    if (!pending) return ''
    if (pending.kind === 'departure') return `${label(pending.action)} the ${pending.item.date} departure? Assigned tourists are notified of cancellations and schedule changes, and held seats are released on cancellation.`
    if (pending.action === 'complete') return 'Mark this confirmed tour as completed. The tourist is notified and becomes eligible to submit one verified review. This cannot be undone.'
    if (pending.action === 'decline') return 'The tourist is told the request was declined, with your reason.'
    if (pending.action === 'accept') return 'The tourist is notified. If a reservation fee is required, the booking becomes Accepted — Awaiting Payment and will not confirm until you verify external payment.'
    return 'Confirm this booking action.'
  }

  return (
    <div className="mt-8 space-y-8">
      <div className="surface-card p-5 sm:p-7">
        <div className="flex flex-wrap items-end gap-4">
          <label className="field-label min-w-48 flex-1">Search bookings<input type="search" value={search} onChange={event => setSearch(event.target.value)} className="field-input" placeholder="Experience, guide, date" /></label>
          <label className="field-label">Booking status<select value={filter} onChange={event => setFilter(event.target.value)} className="field-input">
            <option value="all">All booking statuses</option>
            {statuses.map(item => <option key={item} value={item}>{label(item)}</option>)}
          </select></label>
          <label className="field-label">Payment status<select value={paymentFilter} onChange={event => setPaymentFilter(event.target.value)} className="field-input">
            <option value="all">All payment statuses</option>
            {paymentStatuses.map(item => <option key={item} value={item}>{label(item)}</option>)}
          </select></label>
        </div>
        {error && <p role="alert" className="mt-4 text-sm text-red-800">{error}</p>}
        <p role="status" aria-live="polite" className="mt-4 min-h-5 text-sm text-forest">{notice}</p>
      </div>
      {loading && (
        <div role="status" className="surface-card space-y-3 p-6">
          <div className="skeleton-block h-6 w-1/3" />
          <div className="skeleton-block h-28 w-full" />
        </div>
      )}
      {!loading && visible.length === 0 && (
        <EmptyState
          title={items.length ? 'No bookings match this filter' : 'No bookings yet'}
          description={items.length ? 'Adjust your search or status filters to see matching tour records.' : role === 'tourist' ? 'Explore Impasug-ong guided tours and request your first tour with a local guide.' : 'New booking requests from tourists will appear here.'}
          actionLabel={role === 'tourist' ? 'Explore guided tours' : undefined}
          actionTo={role === 'tourist' ? TOURIST_PATHS.tours : undefined}
        />
      )}
      <div className="grid gap-5">{visible.map(item => <BookingCard key={item.id} item={item} role={role} busy={busy === item.id} onQuickAction={askBooking} onOpenOperation={setOperationModal} />)}</div>
      {role === 'guide' && <section aria-labelledby="departures-heading">
        <h2 id="departures-heading" className="text-2xl font-bold text-forest">Scheduled Joiners departures</h2>
        {departures.length ? <div className="mt-4 grid gap-4 sm:grid-cols-2">{departures.map(item => (
          <article key={item.id} className="surface-card p-5">
            <p className="font-bold text-forest">{item.experience_slug} · <span className="tabular-nums">{item.date} {item.time}</span></p>
            <p className="mt-2 text-sm text-slate-700">{label(item.status)} · <span className="tabular-nums">{item.confirmed_seats}</span> confirmed · <span className="tabular-nums">{item.held_seats}</span> held · <span className="tabular-nums">{item.remaining_seats}</span> remaining of <span className="tabular-nums">{item.maximum_participants}</span></p>
            <p className="mt-1 text-sm text-slate-700">Minimum {item.minimum_participants} · <span className="tabular-nums">{money(item.price_per_person_cents)}</span> per person</p>
            <div className="mt-4 flex flex-wrap gap-2">
              {['draft', 'closed', 'rescheduled'].includes(item.status) && <button type="button" disabled={busy === item.id} onClick={() => askDeparture(item, 'open')} className="btn-primary btn-sm">Open</button>}
              {['open', 'full'].includes(item.status) && <button type="button" disabled={busy === item.id} onClick={() => askDeparture(item, 'close')} className="btn-secondary btn-sm">Close</button>}
              {['draft', 'open', 'full', 'closed', 'rescheduled'].includes(item.status) && <>
                <button type="button" disabled={busy === item.id} onClick={() => askDeparture(item, 'reschedule')} className="btn-secondary btn-sm">Reschedule</button>
                <button type="button" disabled={busy === item.id} onClick={() => askDeparture(item, 'cancel')} className="btn-secondary btn-sm border-red-700 text-red-800">Cancel departure</button>
              </>}
              {['open', 'full', 'closed'].includes(item.status) && item.date < today && <button type="button" disabled={busy === item.id} onClick={() => askDeparture(item, 'complete')} className="btn-secondary btn-sm">Mark completed</button>}
            </div>
          </article>))}</div> : <p className="surface-card mt-4 p-6 text-sm text-slate-700">No departures created yet. Set one up in My Profile → Destinations & Services.</p>}
      </section>}
      <ConfirmDialog
        open={!!pending}
        title={pending ? `${label(pending.action)}?` : ''}
        description={describe()}
        confirmLabel={pending ? label(pending.action) : 'Confirm'}
        tone={danger ? 'danger' : 'default'}
        reasonLabel={needsReason ? 'Reason' : undefined}
        busy={!!busy}
        error={dialogError}
        canConfirm={scheduleComplete}
        onConfirm={reason => void confirm(reason)}
        onCancel={() => setPending(null)}
      >
        {pending?.action === 'reschedule' && <div className="grid gap-4 sm:grid-cols-2">
          <label className="field-label">New date<input required type="date" value={schedule.date} onChange={event => setSchedule({ ...schedule, date: event.target.value })} className="field-input" /></label>
          <label className="field-label">New time<input required type="time" value={schedule.time} onChange={event => setSchedule({ ...schedule, time: event.target.value })} className="field-input" /></label>
          <label className="field-label">Booking cutoff date<input required type="date" value={schedule.cutoffDate} onChange={event => setSchedule({ ...schedule, cutoffDate: event.target.value })} className="field-input" /></label>
          <label className="field-label">Booking cutoff time<input required type="time" value={schedule.cutoffTime} onChange={event => setSchedule({ ...schedule, cutoffTime: event.target.value })} className="field-input" /></label>
          <p className="text-xs text-slate-700 sm:col-span-2">Times are Philippine time.</p>
        </div>}
      </ConfirmDialog>
      <BookingOperationsModal
        state={operationModal}
        onClose={() => setOperationModal(null)}
        onCompleted={async msg => {
          setOperationModal(null)
          setNotice(msg)
          await refresh()
        }}
      />
    </div>
  )
}
