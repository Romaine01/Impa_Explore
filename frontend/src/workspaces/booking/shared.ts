export type PolicySnapshot = {
  version: number
  reservation_fee_required: boolean
  reservation_fee_cents?: number
  default_reservation_fee_cents?: number
  accepted_payment_methods: string
  payment_deadline_hours: number
  balance_settlement_terms: string
  cancellation_deadline_hours: number
  cancellation_policy: string
  refund_conditions: string
  rescheduling_conditions: string
  participant_transfer_allowed: boolean
  participant_transfer_policy: string
  no_show_policy: string
  additional_instructions: string
  payment_instructions?: string
  messenger_url?: string
}

export type TransportArrangement = {
  mode: string
  fee_cents: number
  capacity: number
  requested_pickup_location: string
  designated_meeting_point: string
  pickup_time: string
  instructions: string
  shared_for_joiners?: boolean
  status: string
  confirmed_by_guide: boolean
}

export type ExternalPaymentRecord = {
  id: string
  amount_cents: number
  payment_date: string
  payment_method: string
  payment_reference: string
  payment_type: string
  reported_by: string
  verification_status: string
  remarks: string
  created_at?: string
}

export type RefundResolution = {
  status: string
  reason: string
  applicable_policy: string
  reported_amount_cents: number
  reported_date: string
  notes: string
  tourist_acknowledged: boolean
  tourist_dispute_reason: string
}

export type RescheduleProposal = {
  id: string
  proposed_date: string
  proposed_time: string
  reason: string
  meeting_point: string
  transportation_note: string
  itinerary_note: string
  status: string
}

export type PendingTransfer = {
  id: string
  replacement_name: string
  replacement_email: string
  replacement_phone: string
  notes: string
  status: string
}

export type NoShowRecord = {
  no_show_date: string
  participant_summary: string
  reason: string
  applicable_policy: string
  status: string
  tourist_dispute_reason: string
}

export type Booking = {
  id: string
  tour_type: string
  guide_name: string
  tourist_name: string
  experience_title: string
  date: string
  time: string
  original_date?: string
  original_time?: string
  departure_id?: string | null
  participants: number
  transportation: string
  pickup_location: string
  special_requests: string
  price_cents: number
  base_price_cents?: number
  transportation_fee_cents?: number
  additional_charges_cents?: number
  additional_charges_note?: string
  total_price_cents?: number
  reservation_fee_cents: number
  verified_paid_cents?: number
  remaining_balance_cents?: number
  cancellation_policy: string
  inclusions: string
  exclusions: string
  itinerary?: { title: string; version: number; meeting_point: string; instructions: string; activities: { day: number; time: string; title: string; details: string }[] }
  policy_snapshot?: PolicySnapshot
  transportation_arrangement?: TransportArrangement
  participant_info?: { primary_name: string; primary_email: string; primary_phone?: string; transferred?: boolean }
  status: string
  payment_status: string
  external_payment_status?: string
  payment_instructions?: string
  guide_messenger_url?: string
  external_payments?: ExternalPaymentRecord[]
  refund_resolution?: RefundResolution
  reschedule_proposal?: RescheduleProposal
  pending_transfer?: PendingTransfer
  no_show_record?: NoShowRecord
  review?: { id: string; rating: number; comment: string; status: string; edit_count: number }
  completed_at?: string
  expires_at?: string
  closed_reason?: string
  cancellation_category?: string
}

export type Departure = { id: string; offer_id: string; experience_slug: string; date: string; time: string; minimum_participants: number; maximum_participants: number; held_seats: number; confirmed_seats: number; remaining_seats: number; price_per_person_cents: number; status: string }
export type Offer = { id: string; experience_slug: string; itinerary_slug: string; exclusive_price_cents: number; maximum_participants: number; reservation_fee_cents: number; cancellation_policy: string; cancellation_cutoff_hours: number; inclusions: string; exclusions: string }
export type Itinerary = { slug: string; title: string; experience_slug: string; published: boolean }

export const money = (cents: number) => `₱${(cents / 100).toLocaleString('en-PH', { minimumFractionDigits: 2 })}`
export const label = (value: string) => value.replaceAll('_', ' ').replace(/\b\w/g, char => char.toUpperCase())
export const manilaToday = () => new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Manila' }).format(new Date())
export function manilaDateTime(value?: string) {
  if (!value) return ''
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value
  return new Intl.DateTimeFormat('en-PH', { timeZone: 'Asia/Manila', dateStyle: 'medium', timeStyle: 'short' }).format(date)
}
export function safeMessengerUrl(value?: string): string {
  if (!value) return ''
  try {
    const url = new URL(value)
    if (url.protocol !== 'https:' || url.username || url.password) return ''
    return ['m.me', 'messenger.com', 'www.messenger.com', 'facebook.com', 'www.facebook.com'].includes(url.hostname) ? url.href : ''
  } catch {
    return ''
  }
}
export async function read<T>(path: string): Promise<T> {
  const response = await fetch(path, { credentials: 'same-origin', headers: { Accept: 'application/json' } })
  if (!response.ok) throw new Error('Could not load this section.')
  return response.json() as Promise<T>
}
