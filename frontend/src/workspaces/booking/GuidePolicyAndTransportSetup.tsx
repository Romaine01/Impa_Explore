import { useEffect, useState } from 'react'
import { authRequest } from '../../lib/auth'
import { read, type PolicySnapshot } from './shared'

type TransportDraft = {
  mode: '4x4' | 'van' | 'habal_habal' | 'own'
  available: boolean
  fee: string
  capacity: number
  pickup_location_note: string
  meeting_point: string
  pickup_time: string
  instructions: string
  shared_for_joiners: boolean
}

const defaultTransports: TransportDraft[] = [
  { mode: '4x4', available: false, fee: '0', capacity: 6, pickup_location_note: '', meeting_point: '', pickup_time: '', instructions: '', shared_for_joiners: false },
  { mode: 'van', available: false, fee: '0', capacity: 12, pickup_location_note: '', meeting_point: '', pickup_time: '', instructions: '', shared_for_joiners: true },
  { mode: 'habal_habal', available: false, fee: '0', capacity: 2, pickup_location_note: '', meeting_point: '', pickup_time: '', instructions: '', shared_for_joiners: false },
  { mode: 'own', available: true, fee: '0', capacity: 100, pickup_location_note: '', meeting_point: '', pickup_time: '', instructions: 'Meet directly at the designated meeting point.', shared_for_joiners: false },
]

const modeLabels: Record<TransportDraft['mode'], string> = {
  '4x4': '4×4 Off-Road Vehicle',
  van: 'Van',
  habal_habal: 'Habal-Habal (Legitimate Provider)',
  own: 'Own Transportation',
}

export default function GuidePolicyAndTransportSetup() {
  const [policy, setPolicy] = useState({
    reservation_fee_required: true,
    default_reservation_fee: '500',
    accepted_payment_methods: 'GCash, Bank Transfer, or Cash on tour date',
    payment_deadline_hours: 48,
    balance_settlement_terms: 'Remaining balance payable on or before the tour date directly to the guide.',
    cancellation_deadline_hours: 24,
    cancellation_policy: 'Cancellations before the cutoff window follow the disclosed refund terms; late cancellations follow agreed direct terms.',
    refund_conditions: 'External payments are refunded directly by the guide according to disclosed terms.',
    rescheduling_conditions: 'Subject to guide availability and mutual agreement.',
    participant_transfer_allowed: true,
    participant_transfer_policy: 'Reservation may be transferred to another participant with guide approval.',
    no_show_policy: 'Guide-reported no-shows follow the accepted booking policy and may be disputed by the tourist.',
    additional_instructions: '',
    payment_instructions: '',
    messenger_url: '',
  })
  const [version, setVersion] = useState<number | null>(null)
  const [transports, setTransports] = useState<TransportDraft[]>(defaultTransports)
  const [message, setMessage] = useState('')
  const [failed, setFailed] = useState(false)
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    void (async () => {
      try {
        const policyRes = await read<{ data: PolicySnapshot | null }>('/api/v1/guide/booking-policy')
        if (policyRes.data) {
          const p = policyRes.data
          setVersion(p.version)
          setPolicy({
            reservation_fee_required: p.reservation_fee_required,
            default_reservation_fee: ((p.default_reservation_fee_cents || 0) / 100).toFixed(2),
            accepted_payment_methods: p.accepted_payment_methods,
            payment_deadline_hours: p.payment_deadline_hours,
            balance_settlement_terms: p.balance_settlement_terms,
            cancellation_deadline_hours: p.cancellation_deadline_hours,
            cancellation_policy: p.cancellation_policy,
            refund_conditions: p.refund_conditions,
            rescheduling_conditions: p.rescheduling_conditions,
            participant_transfer_allowed: p.participant_transfer_allowed,
            participant_transfer_policy: p.participant_transfer_policy,
            no_show_policy: p.no_show_policy,
            additional_instructions: p.additional_instructions,
            payment_instructions: p.payment_instructions || '',
            messenger_url: p.messenger_url || '',
          })
        }
        const transportRes = await read<{ data: Array<{ mode: TransportDraft['mode']; available: boolean; fee_cents: number; capacity: number; pickup_location_note: string; meeting_point: string; pickup_time: string; instructions: string; shared_for_joiners: boolean }> }>('/api/v1/guide/transportation')
        if (transportRes.data.length) {
          setTransports(defaultTransports.map(def => {
            const found = transportRes.data.find(item => item.mode === def.mode)
            return found ? {
              mode: found.mode,
              available: found.available,
              fee: (found.fee_cents / 100).toFixed(2),
              capacity: found.capacity,
              pickup_location_note: found.pickup_location_note,
              meeting_point: found.meeting_point,
              pickup_time: found.pickup_time,
              instructions: found.instructions,
              shared_for_joiners: found.shared_for_joiners,
            } : def
          }))
        }
      } catch {
        // Optional initial state before guide saves policies
      }
    })()
  }, [])

  async function savePolicy(event: React.FormEvent) {
    event.preventDefault()
    setBusy(true); setMessage(''); setFailed(false)
    try {
      const res = await authRequest<{ data: PolicySnapshot }>('/api/v1/guide/booking-policy', policy, 'PUT')
      setVersion(res.data.version)
      setMessage(`Booking & payment policy saved (Version ${res.data.version}). Existing bookings keep their previously accepted terms.`)
    } catch (error) {
      setFailed(true)
      setMessage(error instanceof Error ? error.message : 'Could not save booking policy.')
    } finally {
      setBusy(false)
    }
  }

  async function saveTransport(event: React.FormEvent) {
    event.preventDefault()
    setBusy(true); setMessage(''); setFailed(false)
    try {
      await authRequest('/api/v1/guide/transportation', { options: transports }, 'PUT')
      setMessage('Transportation options saved.')
    } catch (error) {
      setFailed(true)
      setMessage(error instanceof Error ? error.message : 'Could not save transportation options.')
    } finally {
      setBusy(false)
    }
  }

  function patchTransport(index: number, patch: Partial<TransportDraft>) {
    setTransports(current => current.map((item, idx) => idx === index ? { ...item, ...patch } : item))
  }

  return (
    <div className="space-y-8">
      {message && <p role={failed ? 'alert' : 'status'} aria-live="polite" className={`rounded-xl bg-white p-4 text-sm font-semibold ${failed ? 'text-red-800' : 'text-forest'}`}>{message}</p>}

      <div className="rounded-2xl bg-white p-6">
        <div className="flex flex-wrap items-baseline justify-between gap-3">
          <h2 className="text-2xl font-bold text-forest">Booking & external payment policies</h2>
          {version !== null && <span className="rounded-full bg-green-50 px-3 py-1 text-xs font-bold text-forest">Active version {version}</span>}
        </div>
        <p className="mt-2 text-sm text-slate-700">Define your own reservation fee, payment instructions, Messenger link, and cancellation/refund/transfer policies. Payment instructions remain private until you accept a booking.</p>

        <form onSubmit={savePolicy} className="mt-6 grid gap-4 sm:grid-cols-2">
          <label className="flex min-h-11 items-center gap-3 rounded-xl border border-slate-200 px-4 py-3 text-sm font-semibold text-forest">
            <input type="checkbox" checked={policy.reservation_fee_required} onChange={e => setPolicy({ ...policy, reservation_fee_required: e.target.checked })} />
            Require advance reservation fee
          </label>
          <label className="field-label">
            Default reservation fee (PHP)
            <input required type="number" min="0" step="0.01" disabled={!policy.reservation_fee_required} value={policy.reservation_fee_required ? policy.default_reservation_fee : '0'} onChange={e => setPolicy({ ...policy, default_reservation_fee: e.target.value })} className="field-input" />
          </label>
          <label className="field-label">
            Accepted external payment methods
            <input required maxLength={300} value={policy.accepted_payment_methods} onChange={e => setPolicy({ ...policy, accepted_payment_methods: e.target.value })} className="field-input" />
          </label>
          <label className="field-label">
            Payment deadline after acceptance (hours)
            <input required type="number" min={1} max={168} value={policy.payment_deadline_hours} onChange={e => setPolicy({ ...policy, payment_deadline_hours: Number(e.target.value) })} className="field-input" />
          </label>
          <label className="field-label sm:col-span-2">
            Balance settlement conditions
            <textarea required minLength={5} maxLength={1000} rows={2} value={policy.balance_settlement_terms} onChange={e => setPolicy({ ...policy, balance_settlement_terms: e.target.value })} className="field-input" />
          </label>
          <label className="field-label">
            Cancellation deadline (hours before tour)
            <input required type="number" min={0} max={168} value={policy.cancellation_deadline_hours} onChange={e => setPolicy({ ...policy, cancellation_deadline_hours: Number(e.target.value) })} className="field-input" />
          </label>
          <label className="flex min-h-11 items-center gap-3 rounded-xl border border-slate-200 px-4 py-3 text-sm font-semibold text-forest">
            <input type="checkbox" checked={policy.participant_transfer_allowed} onChange={e => setPolicy({ ...policy, participant_transfer_allowed: e.target.checked })} />
            Allow participant transfers with approval
          </label>
          <label className="field-label sm:col-span-2">
            Cancellation policy
            <textarea required minLength={20} maxLength={2000} rows={3} value={policy.cancellation_policy} onChange={e => setPolicy({ ...policy, cancellation_policy: e.target.value })} className="field-input" />
          </label>
          <label className="field-label sm:col-span-2">
            Refund conditions
            <textarea required minLength={5} maxLength={2000} rows={2} value={policy.refund_conditions} onChange={e => setPolicy({ ...policy, refund_conditions: e.target.value })} className="field-input" />
          </label>
          <label className="field-label sm:col-span-2">
            Rescheduling conditions
            <textarea required minLength={5} maxLength={2000} rows={2} value={policy.rescheduling_conditions} onChange={e => setPolicy({ ...policy, rescheduling_conditions: e.target.value })} className="field-input" />
          </label>
          <label className="field-label">
            Participant-transfer terms
            <textarea maxLength={1000} rows={2} value={policy.participant_transfer_policy} onChange={e => setPolicy({ ...policy, participant_transfer_policy: e.target.value })} className="field-input" />
          </label>
          <label className="field-label">
            No-show policy
            <textarea required minLength={5} maxLength={1000} rows={2} value={policy.no_show_policy} onChange={e => setPolicy({ ...policy, no_show_policy: e.target.value })} className="field-input" />
          </label>
          <label className="field-label sm:col-span-2">
            Additional booking instructions (shown before booking)
            <textarea maxLength={1000} rows={2} value={policy.additional_instructions} onChange={e => setPolicy({ ...policy, additional_instructions: e.target.value })} className="field-input" />
          </label>
          <label className="field-label sm:col-span-2">
            Private payment instructions (shown only to tourists with accepted bookings)
            <textarea maxLength={2000} rows={3} placeholder="Account name, external instructions, and how to send deposit confirmation via Messenger." value={policy.payment_instructions} onChange={e => setPolicy({ ...policy, payment_instructions: e.target.value })} className="field-input" />
          </label>
          <label className="field-label sm:col-span-2">
            Messenger link for receipt confirmation (https://m.me/... or https://messenger.com/...)
            <input type="url" placeholder="https://m.me/yourpage" value={policy.messenger_url} onChange={e => setPolicy({ ...policy, messenger_url: e.target.value })} className="field-input" />
          </label>
          <button disabled={busy} className="btn-primary sm:col-span-2">{busy ? 'Saving policy…' : 'Save booking & payment policy'}</button>
        </form>
      </div>

      <div className="rounded-2xl bg-white p-6">
        <h2 className="text-2xl font-bold text-forest">Transportation services</h2>
        <p className="mt-2 text-sm text-slate-700">Configure which transportation options you provide or arrange, including fees, passenger capacities, pickup notes, and shared Joiners arrangements.</p>

        <form onSubmit={saveTransport} className="mt-6 space-y-5">
          {transports.map((item, idx) => (
            <fieldset key={item.mode} className="rounded-xl border border-slate-200 p-4">
              <legend className="px-2 text-sm font-bold text-forest">{modeLabels[item.mode]}</legend>
              <div className="grid gap-4 sm:grid-cols-3">
                <label className="flex min-h-11 items-center gap-2 text-sm font-semibold text-slate-800">
                  <input type="checkbox" disabled={item.mode === 'own'} checked={item.mode === 'own' ? true : item.available} onChange={e => patchTransport(idx, { available: e.target.checked })} />
                  {item.mode === 'own' ? 'Always available' : 'Available to request'}
                </label>
                {item.mode !== 'own' && (
                  <>
                    <label className="field-label">
                      Fee (PHP)
                      <input type="number" min="0" step="0.01" value={item.fee} onChange={e => patchTransport(idx, { fee: e.target.value })} className="field-input" />
                    </label>
                    <label className="field-label">
                      Passenger capacity
                      <input type="number" min={1} max={100} value={item.capacity} onChange={e => patchTransport(idx, { capacity: Number(e.target.value) })} className="field-input" />
                    </label>
                    <label className="field-label">
                      Pickup area note
                      <input maxLength={200} value={item.pickup_location_note} onChange={e => patchTransport(idx, { pickup_location_note: e.target.value })} className="field-input" />
                    </label>
                    <label className="field-label">
                      Designated meeting point
                      <input maxLength={200} value={item.meeting_point} onChange={e => patchTransport(idx, { meeting_point: e.target.value })} className="field-input" />
                    </label>
                    <label className="field-label">
                      Default pickup/meeting time
                      <input type="time" value={item.pickup_time} onChange={e => patchTransport(idx, { pickup_time: e.target.value })} className="field-input" />
                    </label>
                    <label className="flex min-h-11 items-center gap-2 text-sm font-semibold text-slate-800 sm:col-span-3">
                      <input type="checkbox" checked={item.shared_for_joiners} onChange={e => patchTransport(idx, { shared_for_joiners: e.target.checked })} />
                      Shared per-person arrangement on Joiners tours
                    </label>
                  </>
                )}
                <label className="field-label sm:col-span-3">
                  Additional transportation instructions
                  <input maxLength={500} value={item.instructions} onChange={e => patchTransport(idx, { instructions: e.target.value })} className="field-input" />
                </label>
              </div>
            </fieldset>
          ))}
          <button disabled={busy} className="btn-primary w-full">{busy ? 'Saving transportation…' : 'Save transportation options'}</button>
        </form>
      </div>
    </div>
  )
}
