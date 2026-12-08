import { describe, expect, it } from 'vitest'
import { calculateCostBreakdown, parseBookingOptions } from './bookingData'

describe('public booking data', () => {
  it('rejects malformed offer and departure responses instead of rendering them as prices or seats', () => {
    expect(() => parseBookingOptions({ offers: 'invalid', departures: [] })).toThrow()
    expect(() => parseBookingOptions({ offers: [{ id: 'offer', exclusive_price_cents: '100' }], departures: [] })).toThrow()
    expect(() => parseBookingOptions({ offers: [], departures: [{ id: 'departure', remaining_seats: 'two' }] })).toThrow()
  })

  it('accepts an empty catalog without inventing bookable inventory', () => {
    expect(parseBookingOptions({ offers: [], departures: [] })).toEqual({ offers: [], departures: [] })
  })

  it('calculates exact integer centavo cost breakdowns for exclusive and joiners tours without floating-point errors', () => {
    const exclusive = calculateCostBreakdown({
      tourType: 'exclusive',
      participants: 4,
      exclusivePriceCents: 350000,
      pricePerPersonCents: 0,
      offerReservationFeeCents: 50000,
      transport: {
        mode: '4x4',
        available: true,
        fee_cents: 150000,
        capacity: 6,
        pickup_location_note: '',
        meeting_point: 'Tourism Center',
        pickup_time: '05:00',
        instructions: '',
        shared_for_joiners: false,
      },
    })
    expect(exclusive).toEqual({
      baseCents: 350000,
      transportCents: 150000,
      totalCents: 500000,
      reservationFeeCents: 50000,
      remainingBalanceCents: 450000,
    })

    const joinersShared = calculateCostBreakdown({
      tourType: 'joiners',
      participants: 3,
      exclusivePriceCents: 0,
      pricePerPersonCents: 89950,
      offerReservationFeeCents: 30000,
      transport: {
        mode: 'van',
        available: true,
        fee_cents: 25000,
        capacity: 12,
        pickup_location_note: '',
        meeting_point: 'Plaza',
        pickup_time: '06:00',
        instructions: '',
        shared_for_joiners: true,
      },
    })
    expect(joinersShared).toEqual({
      baseCents: 269850,
      transportCents: 75000,
      totalCents: 344850,
      reservationFeeCents: 30000,
      remainingBalanceCents: 314850,
    })
  })
})
