import { Link } from 'react-router-dom'
import { ArrowUpRightIcon } from '../../components/shared/DesignPrimitives'
import type { OperationModalState } from './BookingOperationsModal'
import { label, manilaDateTime, manilaToday, money, safeMessengerUrl, type Booking } from './shared'

type Props = {
  item: Booking
  role: 'tourist' | 'guide'
  busy: boolean
  onQuickAction: (item: Booking, action: string) => void
  onOpenOperation: (modal: OperationModalState) => void
}

const badge: Record<string, string> = {
  pending: 'bg-amber-50 text-amber-900',
  accepted_awaiting_payment: 'bg-amber-50 text-amber-900',
  confirmed: 'bg-green-50 text-forest',
  completed: 'bg-green-100 text-forest',
  declined: 'bg-red-50 text-red-900',
  cancelled: 'bg-slate-100 text-slate-800',
  expired: 'bg-slate-100 text-slate-800',
}

const paymentBadge: Record<string, string> = {
  unpaid: 'bg-slate-100 text-slate-800',
  awaiting_guide_verification: 'bg-amber-50 text-amber-900',
  reservation_paid: 'bg-green-50 text-forest',
  partially_paid: 'bg-green-50 text-forest',
  fully_paid: 'bg-green-100 text-forest',
  disputed: 'bg-red-50 text-red-900',
}

function Fact({ term, children }: { term: string; children: React.ReactNode }) {
  return <div><dt className="text-slate-600">{term}</dt><dd className="font-semibold tabular-nums">{children}</dd></div>
}

export default function BookingCard({ item, role, busy, onQuickAction, onOpenOperation }: Props) {
  const cancellable = ['pending', 'accepted_awaiting_payment', 'confirmed'].includes(item.status)
  const extPay = item.external_payment_status || 'unpaid'
  const total = item.total_price_cents ?? item.price_cents
  const base = item.base_price_cents ?? total
  const transportFee = item.transportation_fee_cents ?? 0
  const extraFee = item.additional_charges_cents ?? 0
  const verifiedPaid = item.verified_paid_cents ?? 0
  const remaining = item.remaining_balance_cents ?? Math.max(0, total - verifiedPaid)
  const messenger = safeMessengerUrl(item.guide_messenger_url)
  const arr = item.transportation_arrangement
  const transferAllowed = item.policy_snapshot?.participant_transfer_allowed ?? false

  return (
    <article className="surface-card p-5 sm:p-6">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-xl font-bold text-forest">{item.experience_title}</h2>
          <p className="mt-1 text-sm text-slate-700">
            {label(item.tour_type)} tour · {role === 'tourist' ? `Guide: ${item.guide_name}` : `Tourist: ${item.tourist_name}`}
            {item.participant_info?.transferred && ` · Transferred to ${item.participant_info.primary_name}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <span className={`rounded-full px-3 py-1 text-xs font-bold ${badge[item.status] || 'bg-green-50 text-forest'}`}>Booking: {label(item.status)}</span>
          <span className={`rounded-full px-3 py-1 text-xs font-bold ${paymentBadge[extPay] || 'bg-slate-100 text-slate-800'}`}>Payment: {label(extPay)}</span>
        </div>
      </div>

      <dl className="mt-5 grid gap-3 text-sm sm:grid-cols-3">
        <Fact term="Schedule (Philippine time)">
          {item.date} {item.time}
          {item.original_date && item.original_date !== item.date && <span className="block text-xs font-normal text-slate-600">Originally {item.original_date} {item.original_time}</span>}
        </Fact>
        <Fact term="Participants">{item.participants}</Fact>
        <Fact term="Transportation">
          {label(item.transportation)}
          {arr && <span className="block text-xs font-normal text-slate-600">{arr.status === 'confirmed' ? 'Confirmed by guide' : arr.status === 'self_arranged' ? 'Self-arranged' : 'Requested — awaiting guide confirmation'}</span>}
        </Fact>
        <Fact term="Total quoted price">{money(total)}</Fact>
        <Fact term="Reservation fee">{money(item.reservation_fee_cents)}</Fact>
        <Fact term="Remaining balance">{money(remaining)} <span className="text-xs font-normal text-slate-600">({money(verifiedPaid)} guide-verified)</span></Fact>
      </dl>

      <div className="mt-4 rounded-xl border border-slate-200 p-4 text-xs text-slate-700">
        <p className="font-bold text-forest">Itemized pricing & transportation</p>
        <p className="mt-1 tabular-nums">
          Base tour: {money(base)} · Transport: {money(transportFee)}
          {extraFee > 0 ? ` · Agreed extras (${item.additional_charges_note || 'adjustment'}): ${money(extraFee)}` : ''}
          {' '}· Total: <strong>{money(total)}</strong>
        </p>
        <p className="mt-1">
          Pickup: {arr?.requested_pickup_location || item.pickup_location || 'Not specified'}
          {arr?.designated_meeting_point ? ` · Meeting point: ${arr.designated_meeting_point}` : ''}
          {arr?.pickup_time ? ` · Time: ${arr.pickup_time}` : ''}
        </p>
        {arr?.instructions && <p className="mt-1">Transport notes: {arr.instructions}</p>}
      </div>

      {['accepted_awaiting_payment', 'confirmed'].includes(item.status) && (item.payment_instructions || messenger || role === 'tourist') && (
        <div className="mt-4 rounded-xl bg-green-50 p-4 text-sm text-slate-800">
          <p className="font-bold text-forest">External payment arrangement</p>
          <p className="mt-1 text-xs text-slate-700">External arrangement — ImpaExplore does not process, collect, hold, or independently verify payments.</p>
          {item.payment_instructions && <p className="mt-2 whitespace-pre-line">{item.payment_instructions}</p>}
          {item.expires_at && item.status === 'accepted_awaiting_payment' && (
            <p className="mt-2 text-xs font-semibold text-amber-900">Payment deadline: {manilaDateTime(item.expires_at)} (Philippine time)</p>
          )}
          {messenger && (
            <p className="mt-2">
              <a href={messenger} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-1.5 font-bold text-forest underline">
                <span>Open Guide’s Messenger to send deposit slip or receipt</span>
                <ArrowUpRightIcon className="h-3.5 w-3.5" />
              </a>
            </p>
          )}
        </div>
      )}

      {!!item.external_payments?.length && (
        <details className="mt-4 text-sm">
          <summary className="cursor-pointer font-semibold text-forest">Reported external payments ({item.external_payments.length})</summary>
          <ul className="mt-2 space-y-2 text-xs text-slate-700">
            {item.external_payments.map(pay => (
              <li key={pay.id} className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 p-3">
                <div>
                  <strong className="tabular-nums">{money(pay.amount_cents)}</strong> · {label(pay.payment_type)} · {pay.payment_method} · {pay.payment_date}
                  {pay.payment_reference ? ` · Ref: ${pay.payment_reference}` : ''}
                  <span className="block text-slate-600">Status: {label(pay.verification_status)} (guide-reported verification){pay.remarks ? ` · ${pay.remarks}` : ''}</span>
                </div>
                {role === 'guide' && pay.verification_status === 'awaiting_guide_verification' && (
                  <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'guide-payment', booking: item, existing: pay })} className="btn-primary btn-sm">Review payment</button>
                )}
              </li>
            ))}
          </ul>
        </details>
      )}

      {item.reschedule_proposal && (
        <div className="mt-4 rounded-xl border border-amber-700 bg-amber-50 p-4 text-sm text-amber-950">
          <p className="font-bold">Pending rescheduling proposal: {item.reschedule_proposal.proposed_date} at {item.reschedule_proposal.proposed_time}</p>
          <p className="mt-1 text-xs">Reason: {item.reschedule_proposal.reason}</p>
          {role === 'tourist' && (
            <div className="mt-3 flex flex-wrap gap-2">
              <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'respond-reschedule', booking: item, decision: 'accept' })} className="btn-primary btn-sm">Accept new date</button>
              <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'respond-reschedule', booking: item, decision: 'reject' })} className="btn-secondary btn-sm">Decline proposal</button>
            </div>
          )}
        </div>
      )}

      {item.pending_transfer && (
        <div className="mt-4 rounded-xl border border-amber-700 bg-amber-50 p-4 text-sm text-amber-950">
          <p className="font-bold">Pending participant transfer: {item.pending_transfer.replacement_name}</p>
          <p className="mt-1 text-xs">{item.pending_transfer.replacement_email} · {item.pending_transfer.replacement_phone}</p>
          {role === 'guide' && (
            <div className="mt-3 flex flex-wrap gap-2">
              <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'decide-transfer', booking: item, decision: 'approve' })} className="btn-primary btn-sm">Approve transfer</button>
              <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'decide-transfer', booking: item, decision: 'reject' })} className="btn-secondary btn-sm border-red-700 text-red-800">Reject transfer</button>
            </div>
          )}
        </div>
      )}

      {item.refund_resolution && (
        <div className="mt-4 rounded-xl border border-slate-300 bg-slate-50 p-4 text-sm text-slate-800">
          <p className="font-bold text-forest">External refund resolution: {label(item.refund_resolution.status)}</p>
          <p className="mt-1 text-xs text-slate-600">Guide-reported external status — not independently verified by ImpaExplore.</p>
          {item.refund_resolution.reported_amount_cents > 0 && (
            <p className="mt-1 text-xs tabular-nums">Guide-reported refund: {money(item.refund_resolution.reported_amount_cents)} {item.refund_resolution.reported_date ? `on ${item.refund_resolution.reported_date}` : ''}</p>
          )}
          {item.refund_resolution.notes && <p className="mt-1 text-xs">Notes: {item.refund_resolution.notes}</p>}
          {item.refund_resolution.tourist_dispute_reason && <p className="mt-1 text-xs text-red-800">Tourist dispute: {item.refund_resolution.tourist_dispute_reason}</p>}
          {role === 'tourist' && item.refund_resolution.status === 'refund_reported_completed' && !item.refund_resolution.tourist_acknowledged && (
            <div className="mt-3 flex flex-wrap gap-2">
              <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'tourist-refund', booking: item, decision: 'acknowledge' })} className="btn-primary btn-sm">Acknowledge refund</button>
              <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'tourist-refund', booking: item, decision: 'dispute' })} className="btn-secondary btn-sm border-red-700 text-red-800">Dispute refund</button>
            </div>
          )}
        </div>
      )}

      {item.no_show_record && (
        <div className="mt-4 rounded-xl border border-red-200 bg-red-50 p-4 text-sm text-red-950">
          <p className="font-bold">Attendance record: {label(item.no_show_record.status)} ({item.no_show_record.no_show_date})</p>
          <p className="mt-1 text-xs">Guide-reported record (not independently verified by ImpaExplore): {item.no_show_record.reason}</p>
          {item.no_show_record.tourist_dispute_reason && <p className="mt-1 text-xs font-semibold">Tourist dispute: {item.no_show_record.tourist_dispute_reason}</p>}
          {role === 'tourist' && item.no_show_record.status === 'reported_by_guide' && (
            <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'dispute-no-show', booking: item })} className="btn-secondary btn-sm mt-3 border-red-700 text-red-800">Dispute no-show report</button>
          )}
        </div>
      )}

      {item.special_requests && <p className="mt-3 text-sm"><strong>Special requests:</strong> {item.special_requests}</p>}

      <details className="mt-4 text-sm">
        <summary className="cursor-pointer font-semibold text-forest">Accepted booking policies (Version {item.policy_snapshot?.version || 1})</summary>
        <div className="mt-2 space-y-1 text-xs text-slate-700">
          <p className="whitespace-pre-line">{item.cancellation_policy}</p>
          {item.policy_snapshot && (
            <>
              <p><strong>Payment methods:</strong> {item.policy_snapshot.accepted_payment_methods}</p>
              <p><strong>Balance settlement:</strong> {item.policy_snapshot.balance_settlement_terms}</p>
              <p><strong>Refund conditions:</strong> {item.policy_snapshot.refund_conditions}</p>
              <p><strong>Rescheduling:</strong> {item.policy_snapshot.rescheduling_conditions}</p>
              <p><strong>Participant transfers:</strong> {item.policy_snapshot.participant_transfer_allowed ? (item.policy_snapshot.participant_transfer_policy || 'Allowed with guide approval.') : 'Not permitted.'}</p>
              <p><strong>No-show policy:</strong> {item.policy_snapshot.no_show_policy}</p>
            </>
          )}
        </div>
      </details>

      {(item.inclusions || item.exclusions || item.itinerary) && (
        <details className="mt-3 text-sm">
          <summary className="cursor-pointer font-semibold text-forest">Itinerary and tour details</summary>
          <div className="mt-3 space-y-2 text-slate-700">
            {item.itinerary && <>
              <p className="font-semibold">{item.itinerary.title} · version {item.itinerary.version}</p>
              <p>Meeting point: {item.itinerary.meeting_point}</p>
              <ol className="space-y-2">{item.itinerary.activities?.map((activity, index) => <li key={index} className="rounded-lg bg-green-50 p-3">Day {activity.day} · {activity.time} · {activity.title}<span className="block text-slate-700">{activity.details}</span></li>)}</ol>
              <p>{item.itinerary.instructions}</p>
            </>}
            {item.inclusions && <p><strong>Includes:</strong> {item.inclusions}</p>}
            {item.exclusions && <p><strong>Excludes:</strong> {item.exclusions}</p>}
          </div>
        </details>
      )}

      {item.closed_reason && <p className="mt-3 text-sm text-slate-700"><strong>Closed ({label(item.cancellation_category || item.status)}):</strong> {item.closed_reason}</p>}
      {item.expires_at && <p className="mt-2 text-xs text-slate-700">Deadline: {manilaDateTime(item.expires_at)} (Philippine time)</p>}

      <div className="mt-5 flex flex-wrap gap-2">
        {role === 'guide' && item.status === 'pending' && <>
          <button type="button" disabled={busy} onClick={() => onQuickAction(item, 'accept')} className="btn-primary btn-sm">Accept</button>
          <button type="button" disabled={busy} onClick={() => onQuickAction(item, 'decline')} className="btn-secondary btn-sm border-red-700 text-red-800">Decline</button>
        </>}
        {role === 'guide' && ['accepted_awaiting_payment', 'confirmed'].includes(item.status) && (
          <>
            <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'guide-payment', booking: item })} className="btn-primary btn-sm">Record / verify payment</button>
            <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'confirm-transport', booking: item })} className="btn-secondary btn-sm">Transport & pickup</button>
          </>
        )}
        {role === 'guide' && item.tour_type === 'exclusive' && ['accepted_awaiting_payment', 'confirmed'].includes(item.status) && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'propose-reschedule', booking: item })} className="btn-secondary btn-sm">Propose reschedule</button>
        )}
        {role === 'guide' && item.status === 'confirmed' && item.date <= manilaToday() && !item.no_show_record && (
          <button type="button" disabled={busy} onClick={() => onQuickAction(item, 'complete')} className="btn-primary btn-sm">Mark tour completed</button>
        )}
        {role === 'guide' && ['pending', 'accepted_awaiting_payment', 'confirmed'].includes(item.status) && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'operational-issue', booking: item })} className="btn-secondary btn-sm">Report operational issue</button>
        )}
        {role === 'guide' && item.status === 'confirmed' && !item.no_show_record && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'report-no-show', booking: item })} className="btn-secondary btn-sm">Record no-show</button>
        )}
        {role === 'guide' && item.status === 'cancelled' && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'guide-refund', booking: item })} className="btn-secondary btn-sm">Update refund resolution</button>
        )}

        {role === 'tourist' && ['accepted_awaiting_payment', 'confirmed'].includes(item.status) && remaining > 0 && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'report-payment', booking: item })} className="btn-primary btn-sm">Report external payment</button>
        )}
        {role === 'tourist' && ['accepted_awaiting_payment', 'confirmed'].includes(item.status) && transferAllowed && !item.pending_transfer && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'request-transfer', booking: item })} className="btn-secondary btn-sm">Transfer participant</button>
        )}
        {role === 'tourist' && item.status === 'completed' && (
          item.review
            ? <Link to="/tourist/reviews" className="btn-secondary btn-sm">View your review ({item.review.rating}/5)</Link>
            : <Link to="/tourist/reviews" className="btn-primary btn-sm">Write a verified review</Link>
        )}
        {cancellable && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'cancel-detailed', booking: item, role })} className="btn-secondary btn-sm border-slate-400 text-slate-800">Cancel booking</button>
        )}
        {role === 'tourist' && (
          <button type="button" disabled={busy} onClick={() => onOpenOperation({ kind: 'submit-report', booking: item })} className="btn-secondary btn-sm">Report dispute</button>
        )}
      </div>
    </article>
  )
}
