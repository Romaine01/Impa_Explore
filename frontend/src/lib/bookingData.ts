export type Activity = { day: number; time: string; title: string; details: string }
export type TransportOptionPublic = {
  mode: '4x4' | 'van' | 'habal_habal' | 'own'
  available: boolean
  fee_cents: number
  capacity: number
  pickup_location_note: string
  meeting_point: string
  pickup_time: string
  instructions: string
  shared_for_joiners: boolean
}
export type BookingPolicyPublic = {
  version: number
  reservation_fee_required: boolean
  default_reservation_fee_cents: number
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
}
export type Offer = {
  id: string; tour_type: 'exclusive' | 'joiners' | 'both'; guide_slug: string; guide_name: string; experience_slug: string; experience_title: string
  destination_slug: string; itinerary_title: string; exclusive_price_cents: number
  maximum_participants: number; reservation_fee_cents: number; cancellation_policy: string
  cancellation_cutoff_hours: number; inclusions: string; exclusions: string
  itinerary?: { meeting_point: string; instructions: string; activities?: Activity[] }
  booking_policy?: BookingPolicyPublic
  transportation_options?: TransportOptionPublic[]
}
export type Departure = {
  id: string; offer_id: string; date: string; time: string; price_per_person_cents: number
  minimum_participants: number; maximum_participants: number; remaining_seats: number; status: string
}

const record = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)
const stringFields = (value: Record<string, unknown>, fields: string[]) => fields.every(field => typeof value[field] === 'string')
const numberFields = (value: Record<string, unknown>, fields: string[]) => fields.every(field => typeof value[field] === 'number' && Number.isFinite(value[field]))

function activity(value: unknown): value is Activity {
  return record(value) && stringFields(value, ['time', 'title', 'details']) && numberFields(value, ['day'])
}

function transportOption(value: unknown): value is TransportOptionPublic {
  return record(value)
    && ['4x4', 'van', 'habal_habal', 'own'].includes(String(value.mode))
    && typeof value.available === 'boolean'
    && typeof value.shared_for_joiners === 'boolean'
    && numberFields(value, ['fee_cents', 'capacity'])
    && stringFields(value, ['pickup_location_note', 'meeting_point', 'pickup_time', 'instructions'])
}

function bookingPolicy(value: unknown): value is BookingPolicyPublic {
  return record(value)
    && typeof value.reservation_fee_required === 'boolean'
    && typeof value.participant_transfer_allowed === 'boolean'
    && numberFields(value, ['version', 'default_reservation_fee_cents', 'payment_deadline_hours', 'cancellation_deadline_hours'])
    && stringFields(value, [
      'accepted_payment_methods', 'balance_settlement_terms', 'cancellation_policy',
      'refund_conditions', 'rescheduling_conditions', 'participant_transfer_policy',
      'no_show_policy', 'additional_instructions',
    ])
}

function offer(value: unknown): value is Offer {
  if (!record(value) || !stringFields(value, ['id', 'guide_slug', 'guide_name', 'experience_slug', 'experience_title', 'destination_slug', 'itinerary_title', 'cancellation_policy', 'inclusions', 'exclusions'])
    || !numberFields(value, ['exclusive_price_cents', 'maximum_participants', 'reservation_fee_cents', 'cancellation_cutoff_hours'])) return false
  if (!['exclusive', 'joiners', 'both'].includes(String(value.tour_type))) return false
  if (value.booking_policy != null && !bookingPolicy(value.booking_policy)) return false
  if (value.transportation_options != null && (!Array.isArray(value.transportation_options) || !value.transportation_options.every(transportOption))) return false
  if (value.itinerary == null) return true
  if (!record(value.itinerary) || !stringFields(value.itinerary, ['meeting_point', 'instructions'])) return false
  return value.itinerary.activities == null || Array.isArray(value.itinerary.activities) && value.itinerary.activities.every(activity)
}

function departure(value: unknown): value is Departure {
  return record(value) && stringFields(value, ['id', 'offer_id', 'date', 'time', 'status'])
    && numberFields(value, ['price_per_person_cents', 'minimum_participants', 'maximum_participants', 'remaining_seats'])
}

export function parseBookingOptions(value: unknown): { offers: Offer[]; departures: Departure[] } {
  if (!record(value) || !Array.isArray(value.offers) || !Array.isArray(value.departures)
    || !value.offers.every(offer) || !value.departures.every(departure)) throw new Error('Booking options are unavailable.')
  return { offers: value.offers, departures: value.departures }
}

export function calculateCostBreakdown(params: {
  tourType: 'exclusive' | 'joiners'
  participants: number
  exclusivePriceCents: number
  pricePerPersonCents: number
  offerReservationFeeCents: number
  policy?: BookingPolicyPublic
  transport?: TransportOptionPublic
}) {
  const count = Math.max(1, Math.trunc(params.participants))
  const baseCents = params.tourType === 'exclusive'
    ? Math.trunc(params.exclusivePriceCents)
    : Math.trunc(params.pricePerPersonCents) * count
  const transportCents = !params.transport || params.transport.mode === 'own' || params.transport.fee_cents <= 0
    ? 0
    : params.tourType === 'joiners' && params.transport.shared_for_joiners
      ? Math.trunc(params.transport.fee_cents) * count
      : Math.trunc(params.transport.fee_cents)
  const totalCents = baseCents + transportCents
  const feeRequired = params.policy ? params.policy.reservation_fee_required : params.offerReservationFeeCents > 0
  const rawFee = !feeRequired
    ? 0
    : params.offerReservationFeeCents > 0
      ? Math.trunc(params.offerReservationFeeCents)
      : Math.trunc(params.policy?.default_reservation_fee_cents || 0)
  const reservationFeeCents = Math.min(rawFee, totalCents)
  const remainingBalanceCents = Math.max(0, totalCents - reservationFeeCents)
  return { baseCents, transportCents, totalCents, reservationFeeCents, remainingBalanceCents }
}
