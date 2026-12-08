import { useEffect, useId, useRef, useState } from 'react'
import { authRequest } from '../../lib/auth'
import { label, manilaToday, money, type Booking, type ExternalPaymentRecord } from './shared'

export type OperationModalState =
  | { kind: 'report-payment'; booking: Booking }
  | { kind: 'guide-payment'; booking: Booking; existing?: ExternalPaymentRecord }
  | { kind: 'confirm-transport'; booking: Booking }
  | { kind: 'cancel-detailed'; booking: Booking; role: 'tourist' | 'guide' }
  | { kind: 'guide-refund'; booking: Booking }
  | { kind: 'tourist-refund'; booking: Booking; decision: 'acknowledge' | 'dispute' }
  | { kind: 'propose-reschedule'; booking: Booking }
  | { kind: 'respond-reschedule'; booking: Booking; decision: 'accept' | 'reject' }
  | { kind: 'request-transfer'; booking: Booking }
  | { kind: 'decide-transfer'; booking: Booking; decision: 'approve' | 'reject' }
  | { kind: 'report-no-show'; booking: Booking }
  | { kind: 'dispute-no-show'; booking: Booking }
  | { kind: 'submit-report'; booking: Booking }
  | { kind: 'operational-issue'; booking: Booking }

type Props = {
  state: OperationModalState | null
  onClose: () => void
  onCompleted: (notice: string) => Promise<void>
}

export default function BookingOperationsModal({ state, onClose, onCompleted }: Props) {
  const ref = useRef<HTMLDialogElement>(null)
  const titleId = useId()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  const today = manilaToday()
  const [amount, setAmount] = useState('')
  const [payDate, setPayDate] = useState(today)
  const [payMethod, setPayMethod] = useState('GCash')
  const [payReference, setPayReference] = useState('')
  const [payType, setPayType] = useState<'reservation_fee' | 'balance'>('reservation_fee')
  const [verificationStatus, setVerificationStatus] = useState<'verified' | 'declined' | 'disputed'>('verified')
  const [remarks, setRemarks] = useState('')

  const [transportConfirmed, setTransportConfirmed] = useState(true)
  const [pickupLocation, setPickupLocation] = useState('')
  const [meetingPoint, setMeetingPoint] = useState('')
  const [pickupTime, setPickupTime] = useState('')
  const [transportInstructions, setTransportInstructions] = useState('')
  const [extraCharges, setExtraCharges] = useState('')
  const [extraNote, setExtraNote] = useState('')

  const [cancelCategory, setCancelCategory] = useState('tourist_request')
  const [refundStatus, setRefundStatus] = useState('refund_pending')
  const [proposedDate, setProposedDate] = useState('')
  const [proposedTime, setProposedTime] = useState('08:00')
  const [itineraryNote, setItineraryNote] = useState('')

  const [repName, setRepName] = useState('')
  const [repEmail, setRepEmail] = useState('')
  const [repPhone, setRepPhone] = useState('')

  const [noShowDate, setNoShowDate] = useState(today)
  const [participantSummary, setParticipantSummary] = useState('')

  const [reportCategory, setReportCategory] = useState('unverified_payment')
  const [reportSummary, setReportSummary] = useState('')
  const [issueType, setIssueType] = useState('trail_hazard')
  const [notifyTourist, setNotifyTourist] = useState(true)

  useEffect(() => {
    const dialog = ref.current
    if (!dialog) return
    if (state) {
      setError('')
      const b = state.booking
      if (state.kind === 'report-payment') {
        const defaultCents = (b.verified_paid_cents || 0) === 0 && b.reservation_fee_cents > 0 ? b.reservation_fee_cents : (b.remaining_balance_cents ?? b.price_cents)
        setAmount((defaultCents / 100).toFixed(2))
        setPayDate(today)
        setPayType((b.verified_paid_cents || 0) === 0 && b.reservation_fee_cents > 0 ? 'reservation_fee' : 'balance')
        setRemarks('')
        setPayReference('')
      } else if (state.kind === 'guide-payment') {
        if (state.existing) {
          setAmount((state.existing.amount_cents / 100).toFixed(2))
          setPayDate(state.existing.payment_date)
          setPayMethod(state.existing.payment_method)
          setPayReference(state.existing.payment_reference)
          setPayType(state.existing.payment_type === 'balance' ? 'balance' : 'reservation_fee')
        } else {
          const defaultCents = (b.verified_paid_cents || 0) === 0 && b.reservation_fee_cents > 0 ? b.reservation_fee_cents : (b.remaining_balance_cents ?? b.price_cents)
          setAmount((defaultCents / 100).toFixed(2))
          setPayDate(today)
          setPayReference('')
        }
        setVerificationStatus('verified')
        setRemarks('')
      } else if (state.kind === 'confirm-transport') {
        const arr = b.transportation_arrangement
        setTransportConfirmed(b.transportation !== 'own')
        setPickupLocation(arr?.requested_pickup_location || b.pickup_location || '')
        setMeetingPoint(arr?.designated_meeting_point || b.itinerary?.meeting_point || '')
        setPickupTime(arr?.pickup_time || b.time || '')
        setTransportInstructions(arr?.instructions || '')
        setExtraCharges(b.additional_charges_cents ? (b.additional_charges_cents / 100).toFixed(2) : '')
        setExtraNote(b.additional_charges_note || '')
      } else if (state.kind === 'cancel-detailed') {
        setCancelCategory(state.role === 'tourist' ? 'tourist_request' : 'weather')
        setRemarks('')
      } else if (state.kind === 'guide-refund') {
        const r = b.refund_resolution
        setRefundStatus(r?.status === 'refund_reported_completed' ? 'refund_reported_completed' : 'refund_pending')
        setAmount(((r?.reported_amount_cents || b.verified_paid_cents || 0) / 100).toFixed(2))
        setPayDate(r?.reported_date || today)
        setRemarks(r?.notes || '')
      } else if (state.kind === 'propose-reschedule') {
        setProposedDate('')
        setProposedTime(b.time || '08:00')
        setMeetingPoint(b.transportation_arrangement?.designated_meeting_point || b.itinerary?.meeting_point || '')
        setTransportInstructions('')
        setItineraryNote('')
        setRemarks('')
      } else if (state.kind === 'request-transfer') {
        setRepName(''); setRepEmail(''); setRepPhone(''); setRemarks('')
      } else if (state.kind === 'report-no-show') {
        setNoShowDate(today)
        setParticipantSummary(`${b.tourist_name} (${b.participants} pax)`)
        setRemarks('')
      } else if (state.kind === 'operational-issue') {
        setIssueType('trail_hazard'); setReportSummary(''); setRemarks(''); setNotifyTourist(true)
      } else if (state.kind === 'submit-report') {
        setReportCategory('unverified_payment')
        setReportSummary('')
        setRemarks('')
      } else {
        setRemarks('')
      }
      if (!dialog.open) dialog.showModal()
    } else if (dialog.open) {
      dialog.close()
    }
  }, [state, today])

  if (!state) return <dialog ref={ref} className="dialog-panel" />

  const b = state.booking

  async function handleSubmit(event: React.FormEvent) {
    event.preventDefault()
    if (!state || busy) return
    setBusy(true); setError('')
    try {
      const id = encodeURIComponent(b.id)
      switch (state.kind) {
        case 'report-payment':
          await authRequest(`/api/v1/tourist/bookings/${id}/payments`, { amount, payment_date: payDate, payment_method: payMethod, payment_reference: payReference, payment_type: payType, remarks })
          await onCompleted('External payment reported. Awaiting guide verification.')
          break
        case 'guide-payment':
          await authRequest(`/api/v1/guide/bookings/${id}/payments`, state.existing ? { payment_id: state.existing.id, amount: null, payment_date: null, payment_method: null, payment_reference: null, payment_type: null, verification_status: verificationStatus, remarks } : { payment_id: null, amount, payment_date: payDate, payment_method: payMethod, payment_reference: payReference, payment_type: payType, verification_status: verificationStatus, remarks })
          await onCompleted(`External payment marked ${label(verificationStatus)}.`)
          break
        case 'confirm-transport':
          await authRequest(`/api/v1/guide/bookings/${id}/transportation`, { confirmed: transportConfirmed, pickup_location: pickupLocation, designated_meeting_point: meetingPoint, pickup_time: pickupTime, instructions: transportInstructions, additional_charges: extraCharges.trim() ? extraCharges.trim() : null, additional_charges_note: extraNote.trim() ? extraNote.trim() : null })
          await onCompleted('Transportation and pickup details updated.')
          break
        case 'cancel-detailed':
          await authRequest(`/api/v1/${state.role}/bookings/${id}/cancel-detailed`, { category: state.role === 'tourist' ? 'tourist_request' : cancelCategory, reason: remarks })
          await onCompleted('Booking cancelled and resolution recorded.')
          break
        case 'guide-refund':
          await authRequest(`/api/v1/guide/bookings/${id}/refund`, { status: refundStatus, reported_amount: amount, reported_date: payDate, notes: remarks })
          await onCompleted('External refund resolution updated.')
          break
        case 'tourist-refund':
          await authRequest(`/api/v1/tourist/bookings/${id}/refund-response`, { decision: state.decision, reason: remarks })
          await onCompleted(`Refund resolution ${state.decision}d.`)
          break
        case 'propose-reschedule':
          await authRequest(`/api/v1/guide/bookings/${id}/reschedule`, { proposed_date: proposedDate, proposed_time: proposedTime, reason: remarks, meeting_point: meetingPoint, transportation_note: transportInstructions, itinerary_note: itineraryNote })
          await onCompleted('Rescheduling proposal sent to tourist.')
          break
        case 'respond-reschedule':
          await authRequest(`/api/v1/tourist/bookings/${id}/reschedule-response`, { decision: state.decision, reason: remarks })
          await onCompleted(`Rescheduling proposal ${state.decision}ed.`)
          break
        case 'request-transfer':
          await authRequest(`/api/v1/tourist/bookings/${id}/transfer`, { replacement_name: repName, replacement_email: repEmail, replacement_phone: repPhone, notes: remarks })
          await onCompleted('Participant transfer requested.')
          break
        case 'decide-transfer':
          await authRequest(`/api/v1/guide/bookings/${id}/transfer-decision`, { decision: state.decision, reason: remarks })
          await onCompleted(`Participant transfer ${state.decision}d.`)
          break
        case 'report-no-show':
          await authRequest(`/api/v1/guide/bookings/${id}/no-show`, { no_show_date: noShowDate, participant_summary: participantSummary, reason: remarks })
          await onCompleted('Guide-reported no-show recorded.')
          break
        case 'dispute-no-show':
          await authRequest(`/api/v1/tourist/bookings/${id}/no-show-dispute`, { reason: remarks })
          await onCompleted('No-show dispute recorded.')
          break
        case 'operational-issue':
          await authRequest('/api/v1/guide/operational-issues', { target_kind: b.departure_id ? 'departure' : 'booking', target_id: b.departure_id || b.id, issue_type: issueType, summary: reportSummary, details: remarks, notify_tourists: notifyTourist })
          await onCompleted(notifyTourist ? 'Operational issue recorded and affected tourists notified.' : 'Operational issue recorded.')
          break
        case 'submit-report':
          await authRequest('/api/v1/tourist/reports', { booking_id: b.id, category: reportCategory, summary: reportSummary, evidence_notes: remarks })
          await onCompleted('Complaint report submitted to platform moderators.')
          break
      }
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not complete this action.')
    } finally {
      setBusy(false)
    }
  }

  const titles: Record<OperationModalState['kind'], string> = {
    'report-payment': 'Report external payment',
    'guide-payment': state.kind === 'guide-payment' && state.existing ? 'Verify reported payment' : 'Record external payment',
    'confirm-transport': 'Transportation & quotation details',
    'cancel-detailed': 'Cancel booking',
    'guide-refund': 'Update external refund resolution',
    'tourist-refund': state.kind === 'tourist-refund' && state.decision === 'acknowledge' ? 'Acknowledge refund resolution' : 'Dispute refund resolution',
    'propose-reschedule': 'Propose tour rescheduling',
    'respond-reschedule': state.kind === 'respond-reschedule' && state.decision === 'accept' ? 'Accept proposed schedule' : 'Decline proposed schedule',
    'request-transfer': 'Request participant transfer',
    'decide-transfer': state.kind === 'decide-transfer' && state.decision === 'approve' ? 'Approve participant transfer' : 'Reject participant transfer',
    'report-no-show': 'Record guide-reported no-show',
    'dispute-no-show': 'Dispute no-show report',
    'submit-report': 'Report booking or payment dispute',
    'operational-issue': 'Report operational problem',
  }

  return (
    <dialog ref={ref} onCancel={e => { e.preventDefault(); if (!busy) onClose() }} aria-labelledby={titleId} className="dialog-panel">
      <form onSubmit={handleSubmit} className="max-h-[85vh] space-y-4 overflow-y-auto p-6 sm:p-7">
        <div>
          <h2 id={titleId} className="text-xl font-bold text-forest">{titles[state.kind]}</h2>
          <p className="mt-1 text-xs text-slate-600">{b.experience_title} · {b.date} {b.time}</p>
        </div>

        {(state.kind === 'report-payment' || (state.kind === 'guide-payment' && !state.existing)) && (
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="field-label">Amount paid (PHP)<input required type="number" min="0.01" step="0.01" value={amount} onChange={e => setAmount(e.target.value)} className="field-input" /></label>
            <label className="field-label">Payment date<input required type="date" value={payDate} onChange={e => setPayDate(e.target.value)} className="field-input" /></label>
            <label className="field-label">Payment method<input required minLength={2} maxLength={80} value={payMethod} onChange={e => setPayMethod(e.target.value)} className="field-input" placeholder="GCash, Bank Transfer, Cash" /></label>
            <label className="field-label">Payment type<select value={payType} onChange={e => setPayType(e.target.value as 'reservation_fee' | 'balance')} className="field-input"><option value="reservation_fee">Reservation fee</option><option value="balance">Remaining balance</option></select></label>
            <label className="field-label sm:col-span-2">External reference (optional)<input maxLength={120} value={payReference} onChange={e => setPayReference(e.target.value)} className="field-input" placeholder="Last digits or receipt reference" /></label>
          </div>
        )}

        {state.kind === 'guide-payment' && (
          <>
            {state.existing && (
              <p className="rounded-xl bg-green-50 p-3 text-xs text-slate-800">
                Tourist reported <strong className="tabular-nums">{money(state.existing.amount_cents)}</strong> ({label(state.existing.payment_type)}) via {state.existing.payment_method} on {state.existing.payment_date}{state.existing.payment_reference ? ` · Ref: ${state.existing.payment_reference}` : ''}.
              </p>
            )}
            <label className="field-label">
              Verification status
              <select value={verificationStatus} onChange={e => setVerificationStatus(e.target.value as 'verified' | 'declined' | 'disputed')} className="field-input">
                <option value="verified">Verified (received externally)</option>
                <option value="declined">Declined (not received)</option>
                <option value="disputed">Disputed (amount or reference mismatch)</option>
              </select>
            </label>
            <label className="field-label">
              Payment remarks {verificationStatus !== 'verified' ? '(required, min 5 chars)' : '(optional)'}
              <textarea required={verificationStatus !== 'verified'} minLength={verificationStatus !== 'verified' ? 5 : 0} maxLength={500} rows={2} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" />
            </label>
          </>
        )}

        {state.kind === 'report-payment' && (
          <>
            <label className="field-label">Remarks (optional)<textarea maxLength={500} rows={2} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
            <p className="text-xs text-slate-600">Send your deposit slip directly through your guide’s Messenger link. Reporting here notifies your guide to verify it.</p>
          </>
        )}

        {state.kind === 'confirm-transport' && (
          <div className="grid gap-3 sm:grid-cols-2">
            {b.transportation !== 'own' && (
              <label className="flex min-h-11 items-center gap-2 text-sm font-semibold text-forest sm:col-span-2">
                <input type="checkbox" checked={transportConfirmed} onChange={e => setTransportConfirmed(e.target.checked)} />
                Confirm requested {label(b.transportation)} transportation arrangement
              </label>
            )}
            <label className="field-label">Pickup location<input maxLength={200} value={pickupLocation} onChange={e => setPickupLocation(e.target.value)} className="field-input" /></label>
            <label className="field-label">Designated meeting point<input maxLength={200} value={meetingPoint} onChange={e => setMeetingPoint(e.target.value)} className="field-input" /></label>
            <label className="field-label">Pickup / meeting time<input type="time" value={pickupTime} onChange={e => setPickupTime(e.target.value)} className="field-input" /></label>
            <label className="field-label">Agreed additional charges (PHP, optional)<input type="number" min="0" step="0.01" value={extraCharges} onChange={e => setExtraCharges(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">Additional charge note<input maxLength={200} value={extraNote} onChange={e => setExtraNote(e.target.value)} className="field-input" placeholder="Agreed extra stop or gear rental" /></label>
            <label className="field-label sm:col-span-2">Transportation instructions<textarea maxLength={500} rows={2} value={transportInstructions} onChange={e => setTransportInstructions(e.target.value)} className="field-input" /></label>
          </div>
        )}

        {state.kind === 'cancel-detailed' && (
          <>
            {state.role === 'guide' && (
              <label className="field-label">
                Cancellation category
                <select value={cancelCategory} onChange={e => setCancelCategory(e.target.value)} className="field-input">
                  <option value="weather">Unfavorable weather</option>
                  <option value="insufficient_participants">Insufficient Joiners participants</option>
                  <option value="destination_closure">Destination closure or access restriction</option>
                  <option value="guide_cancellation">Guide schedule or operational cancellation</option>
                  <option value="other">Other documented reason</option>
                </select>
              </label>
            )}
            <p className="rounded-xl bg-green-50 p-3 text-xs text-slate-800">
              Accepted cancellation policy: {b.cancellation_policy}. Reserved seats or calendar locks are released on cancellation, and any external payment resolution is tracked under the accepted policy.
            </p>
            <label className="field-label">Cancellation reason (at least 5 characters)<textarea required minLength={5} maxLength={500} rows={3} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
          </>
        )}

        {state.kind === 'guide-refund' && (
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="field-label sm:col-span-2">
              Resolution status (external arrangement)
              <select value={refundStatus} onChange={e => setRefundStatus(e.target.value)} className="field-input">
                <option value="refund_pending">Refund Pending</option>
                <option value="refund_reported_completed">Refund Reported Completed</option>
                <option value="rescheduling_agreed">Rescheduling Agreed</option>
                <option value="not_applicable">Not Applicable (unpaid tourist cancellation)</option>
              </select>
            </label>
            <label className="field-label">Reported refund amount (PHP)<input required type="number" min="0" step="0.01" value={amount} onChange={e => setAmount(e.target.value)} className="field-input" /></label>
            <label className="field-label">Reported date<input type="date" value={payDate} onChange={e => setPayDate(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">Resolution notes (at least 5 characters)<textarea required minLength={5} maxLength={1000} rows={3} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
          </div>
        )}

        {state.kind === 'tourist-refund' && (
          <label className="field-label">
            {state.decision === 'dispute' ? 'Dispute reason (at least 5 characters)' : 'Notes (optional)'}
            <textarea required={state.decision === 'dispute'} minLength={state.decision === 'dispute' ? 5 : 0} maxLength={500} rows={3} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" />
          </label>
        )}

        {state.kind === 'propose-reschedule' && (
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="field-label">Proposed date<input required type="date" min={new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Manila' }).format(new Date(Date.now() + 86_400_000))} value={proposedDate} onChange={e => setProposedDate(e.target.value)} className="field-input" /></label>
            <label className="field-label">Updated meeting time<input required type="time" value={proposedTime} onChange={e => setProposedTime(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">Updated meeting point<input maxLength={200} value={meetingPoint} onChange={e => setMeetingPoint(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">Transportation adjustments<input maxLength={500} value={transportInstructions} onChange={e => setTransportInstructions(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">Updated itinerary details<input maxLength={500} value={itineraryNote} onChange={e => setItineraryNote(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">Reason for rescheduling (at least 5 characters)<textarea required minLength={5} maxLength={500} rows={2} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
          </div>
        )}

        {state.kind === 'respond-reschedule' && b.reschedule_proposal && (
          <>
            <p className="rounded-xl bg-green-50 p-3 text-xs text-slate-800">
              Proposed schedule: <strong>{b.reschedule_proposal.proposed_date} at {b.reschedule_proposal.proposed_time}</strong> · Reason: {b.reschedule_proposal.reason}
            </p>
            <label className="field-label">Response notes (optional)<textarea maxLength={500} rows={2} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
          </>
        )}

        {state.kind === 'request-transfer' && (
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="field-label sm:col-span-2">Replacement participant full name<input required minLength={2} maxLength={100} value={repName} onChange={e => setRepName(e.target.value)} className="field-input" /></label>
            <label className="field-label">Replacement email<input required type="email" maxLength={160} value={repEmail} onChange={e => setRepEmail(e.target.value)} className="field-input" /></label>
            <label className="field-label">Replacement PH mobile<input required placeholder="0917 123 4567" value={repPhone} onChange={e => setRepPhone(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">Notes for guide (optional)<textarea maxLength={500} rows={2} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
          </div>
        )}

        {state.kind === 'decide-transfer' && b.pending_transfer && (
          <>
            <p className="rounded-xl bg-green-50 p-3 text-xs text-slate-800">
              Replacement participant: <strong>{b.pending_transfer.replacement_name}</strong> ({b.pending_transfer.replacement_email} · {b.pending_transfer.replacement_phone})
            </p>
            <label className="field-label">
              {state.decision === 'reject' ? 'Reason for rejection (at least 5 characters)' : 'Approval note (optional)'}
              <textarea required={state.decision === 'reject'} minLength={state.decision === 'reject' ? 5 : 0} maxLength={500} rows={2} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" />
            </label>
          </>
        )}

        {state.kind === 'report-no-show' && (
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="field-label">No-show date<input required type="date" max={today} value={noShowDate} onChange={e => setNoShowDate(e.target.value)} className="field-input" /></label>
            <label className="field-label">Participant info<input required minLength={2} maxLength={200} value={participantSummary} onChange={e => setParticipantSummary(e.target.value)} className="field-input" /></label>
            <label className="field-label sm:col-span-2">No-show details (at least 5 characters)<textarea required minLength={5} maxLength={500} rows={2} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
            <p className="text-xs text-slate-600 sm:col-span-2">Recorded as a guide-reported attendance record (not independently verified by ImpaExplore). The tourist may submit a dispute.</p>
          </div>
        )}

        {state.kind === 'dispute-no-show' && (
          <label className="field-label">Dispute explanation (at least 5 characters)<textarea required minLength={5} maxLength={500} rows={3} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
        )}

        {state.kind === 'operational-issue' && (
          <>
            <label className="field-label">
              Issue type
              <select value={issueType} onChange={e => setIssueType(e.target.value)} className="field-input">
                <option value="trail_hazard">Trail hazard</option>
                <option value="weather_disruption">Weather disruption</option>
                <option value="transport_breakdown">Transport breakdown</option>
                <option value="access_restriction">Access restriction</option>
                <option value="other">Other</option>
              </select>
            </label>
            <label className="field-label">Summary (at least 5 characters)<input required minLength={5} maxLength={200} value={reportSummary} onChange={e => setReportSummary(e.target.value)} className="field-input" /></label>
            <label className="field-label">Details (at least 10 characters)<textarea required minLength={10} maxLength={1500} rows={3} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
            <label className="flex min-h-11 items-center gap-2 text-sm font-semibold text-forest">
              <input type="checkbox" checked={notifyTourist} onChange={e => setNotifyTourist(e.target.checked)} />
              {b.departure_id ? 'Notify all tourists on this departure' : 'Notify the tourist on this booking'}
            </label>
            <p className="text-xs text-slate-600">Report only conditions you have verified. This is recorded in your operational history and is not an official ImpaExplore safety guarantee.</p>
          </>
        )}

        {state.kind === 'submit-report' && (
          <>
            <label className="field-label">
              Issue category
              <select value={reportCategory} onChange={e => setReportCategory(e.target.value)} className="field-input">
                <option value="unverified_payment">Unverified external payment</option>
                <option value="incorrect_payment_instructions">Incorrect payment instructions</option>
                <option value="disputed_cancellation_charge">Disputed cancellation charge</option>
                <option value="unresolved_refund">Unresolved external refund</option>
                <option value="guide_no_show">Guide no-show</option>
                <option value="misleading_booking_info">Misleading booking information</option>
              </select>
            </label>
            <label className="field-label">Short summary (at least 10 characters)<input required minLength={10} maxLength={300} value={reportSummary} onChange={e => setReportSummary(e.target.value)} className="field-input" /></label>
            <label className="field-label">Evidence & details for moderation review (at least 10 characters)<textarea required minLength={10} maxLength={2000} rows={3} value={remarks} onChange={e => setRemarks(e.target.value)} className="field-input" /></label>
          </>
        )}

        {error && <p role="alert" className="text-sm text-red-800">{error}</p>}

        <div className="flex flex-wrap justify-end gap-3 pt-2">
          <button type="button" onClick={onClose} disabled={busy} className="btn-secondary">Close</button>
          <button type="submit" disabled={busy} className={state.kind === 'cancel-detailed' ? 'btn-danger' : 'btn-primary'}>
            {busy ? 'Saving…' : 'Confirm'}
          </button>
        </div>
      </form>
    </dialog>
  )
}
