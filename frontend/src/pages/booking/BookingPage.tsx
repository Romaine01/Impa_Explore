import { useEffect, useMemo, useRef, useState } from 'react'
import { useNavigate, useParams, useSearchParams } from 'react-router-dom'
import { authRequest, currentAccount } from '../../lib/auth'
import ItineraryPreview from '../../components/booking/ItineraryPreview'
import { Breadcrumbs, EmptyState } from '../../components/shared/DesignPrimitives'
import { PublicHeader, PublicFooter } from '../../components/public/PublicChrome'
import { idempotencyFor, type SubmissionKey } from '../../lib/bookingSubmission'
import { validateField } from '../../lib/validation'
import { calculateCostBreakdown, parseBookingOptions, type Offer, type Departure, type TransportOptionPublic } from '../../lib/bookingData'
import { TOURIST_PATHS } from '../../lib/navigation'

const money = (cents: number) => `₱${(cents / 100).toLocaleString('en-PH', { minimumFractionDigits: 2 })}`
const transportNames: Record<string, string> = {
  own: 'Own transportation',
  '4x4': '4×4 Vehicle',
  van: 'Van',
  habal_habal: 'Habal-Habal',
}

export default function BookingPage({ workspace = false }: { workspace?: boolean }) {
  const Content = workspace ? 'section' : 'main'
  const { slug = '' } = useParams()
  const [params] = useSearchParams()
  const navigate = useNavigate()
  const [offers, setOffers] = useState<Offer[]>([])
  const [departures, setDepartures] = useState<Departure[]>([])
  const [offerId, setOfferId] = useState('')
  const [tourType, setTourType] = useState<'exclusive' | 'joiners'>('exclusive')
  const [date, setDate] = useState('')
  const [departureId, setDepartureId] = useState('')
  const [participants, setParticipants] = useState(1)
  const [transportation, setTransportation] = useState('own')
  const [pickupLocation, setPickupLocation] = useState('')
  const [specialRequests, setSpecialRequests] = useState('')
  const [termsAccepted, setTermsAccepted] = useState(false)
  const [step, setStep] = useState(1)
  const [state, setState] = useState<'loading' | 'ready' | 'error' | 'sending'>('loading')
  const [message, setMessage] = useState('')
  const [retry, setRetry] = useState(0)
  const submission = useRef<SubmissionKey | null>(null)

  useEffect(() => {
    const controller = new AbortController()
    setState('loading')
    fetch(`/api/v1/booking-options/${encodeURIComponent(slug)}`, { signal: controller.signal })
      .then(async response => {
        if (!response.ok) throw new Error('Booking options are unavailable.')
        return parseBookingOptions(await response.json())
      })
      .then(data => {
        const guide = params.get('guide')
        const available = guide ? data.offers.filter(item => item.guide_slug === guide) : data.offers
        setOffers(available)
        setDepartures(data.departures)
        const first = available[0]
        setOfferId(first?.id || '')
        setTourType(first?.tour_type === 'joiners' ? 'joiners' : 'exclusive')
        const modes = first?.transportation_options?.filter(item => item.available) || []
        if (modes.length && !modes.some(item => item.mode === 'own')) setTransportation(modes[0].mode)
        setState('ready')
      })
      .catch(() => { if (!controller.signal.aborted) setState('error') })
    return () => controller.abort()
  }, [slug, params, retry])

  const offer = offers.find(item => item.id === offerId)
  const transportChoices: TransportOptionPublic[] = useMemo(() => {
    const configured = offer?.transportation_options?.filter(item => item.available) || []
    if (configured.length) return configured
    return [{
      mode: 'own',
      available: true,
      fee_cents: 0,
      capacity: 100,
      pickup_location_note: '',
      meeting_point: offer?.itinerary?.meeting_point || '',
      pickup_time: '',
      instructions: 'Arrange your own transportation to the designated meeting point.',
      shared_for_joiners: false,
    }]
  }, [offer])

  const selectedTransport = transportChoices.find(item => item.mode === transportation) || transportChoices[0]
  const availableDepartures = useMemo(
    () => departures.filter(item => item.offer_id === offerId && item.status === 'open' && item.remaining_seats > 0),
    [departures, offerId],
  )
  const departure = availableDepartures.find(item => item.id === departureId)
  const tourMax = tourType === 'exclusive' ? offer?.maximum_participants || 1 : departure?.remaining_seats || 1
  const transportCap = selectedTransport && selectedTransport.mode !== 'own' && selectedTransport.capacity > 0 ? selectedTransport.capacity : tourMax
  const max = Math.min(tourMax, transportCap)

  const breakdown = calculateCostBreakdown({
    tourType,
    participants,
    exclusivePriceCents: offer?.exclusive_price_cents || 0,
    pricePerPersonCents: departure?.price_per_person_cents || 0,
    offerReservationFeeCents: offer?.reservation_fee_cents || 0,
    policy: offer?.booking_policy,
    transport: selectedTransport,
  })

  const dateError = tourType === 'exclusive' ? validateField('booking_date', date, { kind: 'exclusive' }) : undefined
  const participantsError = validateField('participants', String(participants)) || (participants > max ? `Choose no more than ${max} participants for the selected tour and vehicle capacity.` : undefined)
  const requestsError = validateField('special_requests', specialRequests, { kind: 'booking' })
  const canContinue = !!offer
    && (offer.tour_type === 'both' || offer.tour_type === tourType)
    && !participantsError
    && (tourType === 'exclusive' ? !dateError : !!departure)
    && pickupLocation.trim().length <= 200
    && !requestsError

  async function submit() {
    if (!canContinue || !termsAccepted || !offer) return
    setState('sending'); setMessage('')
    try {
      const account = await currentAccount()
      if (!account) { navigate(`/login?next=${encodeURIComponent(location.pathname + location.search)}`); return }
      if (account.role !== 'tourist') { setMessage('Only a tourist account can request a booking.'); setState('ready'); return }
      const details = {
        offer_id: offer.id,
        tour_type: tourType,
        date: tourType === 'exclusive' ? date : null,
        departure_id: tourType === 'joiners' ? departureId : null,
        participants,
        transportation: selectedTransport.mode,
        pickup_location: pickupLocation,
        special_requests: specialRequests,
        terms_accepted: termsAccepted,
      }
      submission.current = idempotencyFor(submission.current, JSON.stringify(details), () => crypto.randomUUID())
      await authRequest('/api/v1/tourist/bookings', { ...details, idempotency_key: submission.current.key })
      navigate('/tourist/bookings')
    } catch (error) {
      setMessage(error instanceof Error ? error.message : 'Could not submit this request.')
      setState('ready')
    }
  }

  const policy = offer?.booking_policy

  return (
    <div className={workspace ? 'text-slate-900' : 'min-h-screen bg-paper text-slate-900'}>
      {!workspace && <PublicHeader />}
      <Content className={workspace ? '' : 'mx-auto max-w-5xl px-4 py-10 sm:px-6 sm:py-16'}>
        <Breadcrumbs items={workspace ? [
          { label: 'Tourist Dashboard', to: TOURIST_PATHS.dashboard },
          { label: 'Explore Guided Tours', to: TOURIST_PATHS.tours },
          { label: offer?.experience_title || slug, to: `${TOURIST_PATHS.tours}/${encodeURIComponent(slug)}` },
          { label: 'Plan tour' },
        ] : [
          { label: 'Home', to: '/' },
          { label: 'Guided Tours', to: '/tours' },
          { label: offer?.experience_title || slug, to: `/tours/${encodeURIComponent(slug)}` },
          { label: 'Plan tour' },
        ]} />
        <h1 className="display-heading mt-6 text-3xl sm:text-4xl">Plan your tour</h1>
        <p className="mt-3 max-w-2xl text-slate-700">Choose a guide’s published tour, transportation preference, and review the itemized cost and booking terms before sending a request.</p>

        {state === 'loading' && (
          <div role="status" className="surface-card mt-8 p-6">
            <div className="skeleton-block h-6 w-1/3" />
            <div className="skeleton-block mt-4 h-12 w-full" />
            <div className="skeleton-block mt-3 h-12 w-full" />
          </div>
        )}
        {state === 'error' && (
          <div className="surface-card mt-8 p-6">
            <p role="alert" className="text-red-800">Booking options are unavailable.</p>
            <button type="button" onClick={() => setRetry(value => value + 1)} className="btn-primary mt-4">Try loading tours again</button>
          </div>
        )}
        {(state === 'ready' || state === 'sending') && !offers.length && (
          <div className="mt-8">
            <EmptyState
              title="No bookable tours published yet"
              description="No approved guide has published an open tour offer for this tour yet. Explore published tours or connect with local guides."
              actionLabel={workspace ? 'Browse guided tours' : 'Browse Guided Tours'}
              actionTo={workspace ? TOURIST_PATHS.tours : '/tours'}
            />
          </div>
        )}

        {(state === 'ready' || state === 'sending') && !!offers.length && (
          <div className="mt-9 grid gap-8 lg:grid-cols-[minmax(0,1.6fr)_minmax(17rem,1fr)]">
            <div className="surface-card p-5 sm:p-8">
              <ol className="flex flex-wrap items-center gap-3" aria-label="Booking steps">
                {['Tour & transport', 'Itemized review & terms'].map((name, index) => (
                  <li key={name} className="flex items-center gap-2 text-sm font-bold text-forest">
                    <span className="step-dot" aria-current={step === index + 1 ? 'step' : undefined} data-done={step > index + 1}>{index + 1}</span>
                    <span className={step === index + 1 ? '' : 'text-slate-600'}>{name}</span>
                    {index === 0 && <span aria-hidden="true" className="mx-1 hidden h-px w-8 bg-slate-300 sm:inline-block" />}
                  </li>
                ))}
              </ol>

              {step === 1 ? (
                <div className="mt-8 space-y-6">
                  <label className="field-label">
                    Guide
                    <select
                      className="field-input"
                      value={offerId}
                      onChange={event => {
                        const selected = offers.find(item => item.id === event.target.value)
                        setOfferId(event.target.value)
                        setTourType(selected?.tour_type === 'joiners' ? 'joiners' : 'exclusive')
                        setDepartureId('')
                        setParticipants(1)
                        setTransportation('own')
                      }}
                    >
                      {offers.map(item => <option key={item.id} value={item.id}>{item.guide_name || item.guide_slug}</option>)}
                    </select>
                  </label>

                  <fieldset>
                    <legend className="text-sm font-semibold text-forest">Tour type</legend>
                    <div className="mt-2 flex flex-wrap gap-3">
                      {(['exclusive', 'joiners'] as const).map(type => (
                        <label key={type} className="flex min-h-11 items-center gap-2 rounded-xl border border-slate-300 px-4 py-2 capitalize">
                          <input
                            type="radio"
                            name="tour_type"
                            checked={tourType === type}
                            disabled={offer?.tour_type !== 'both' && offer?.tour_type !== type}
                            onChange={() => { setTourType(type); setDepartureId(''); setParticipants(1) }}
                          />
                          {type}
                        </label>
                      ))}
                    </div>
                  </fieldset>

                  {tourType === 'exclusive' ? (
                    <label className="field-label">
                      Preferred date
                      <input
                        required
                        type="date"
                        min={new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Manila' }).format(new Date(Date.now() + 86_400_000))}
                        aria-invalid={!!dateError}
                        aria-describedby={dateError ? 'booking-date-error' : undefined}
                        value={date}
                        onChange={event => setDate(event.target.value)}
                        className="field-input"
                      />
                      {dateError && <span id="booking-date-error" role="alert" className="mt-1 block font-normal text-red-800">{dateError}</span>}
                    </label>
                  ) : (
                    <label className="field-label">
                      Scheduled departure
                      <select required className="field-input" value={departureId} onChange={event => { setDepartureId(event.target.value); setParticipants(1) }}>
                        <option value="">Select a departure</option>
                        {availableDepartures.map(item => (
                          <option key={item.id} value={item.id}>
                            {item.date} · {item.time} · {item.remaining_seats} seats left · {money(item.price_per_person_cents)} per person
                          </option>
                        ))}
                      </select>
                      {!availableDepartures.length && <span className="mt-2 block font-normal text-slate-600">No open departures from this guide.</span>}
                    </label>
                  )}

                  <label className="field-label">
                    Transportation arrangement
                    <select value={selectedTransport.mode} onChange={event => setTransportation(event.target.value)} className="field-input">
                      {transportChoices.map(choice => (
                        <option key={choice.mode} value={choice.mode}>
                          {transportNames[choice.mode] || choice.mode}
                          {choice.mode !== 'own' ? ` · ${money(choice.fee_cents)}${tourType === 'joiners' && choice.shared_for_joiners ? ' / person (shared)' : ' arrangement'}${choice.capacity > 0 ? ` · up to ${choice.capacity} pax` : ''}` : ' · No vehicle charge'}
                        </option>
                      ))}
                    </select>
                    <span className="mt-2 block text-xs font-normal text-slate-600">
                      {selectedTransport.mode === 'own'
                        ? `Meet at: ${selectedTransport.meeting_point || offer?.itinerary?.meeting_point || 'Guide meeting point'}.`
                        : `Requested transport is subject to guide confirmation and is not automatically guaranteed.${selectedTransport.meeting_point ? ` Meeting point: ${selectedTransport.meeting_point}.` : ''}${selectedTransport.pickup_time ? ` Pickup/meetup time: ${selectedTransport.pickup_time}.` : ''}`}
                      {selectedTransport.instructions ? ` ${selectedTransport.instructions}` : ''}
                    </span>
                  </label>

                  <label className="field-label">
                    Participants <span className="font-normal text-slate-600">(up to {max})</span>
                    <input
                      required
                      type="number"
                      min={1}
                      max={max}
                      aria-invalid={!!participantsError}
                      aria-describedby={participantsError ? 'booking-participants-error' : undefined}
                      value={participants}
                      onChange={event => setParticipants(Number(event.target.value))}
                      className="field-input"
                    />
                    {participantsError && <span id="booking-participants-error" role="alert" className="mt-1 block font-normal text-red-800">{participantsError}</span>}
                  </label>

                  <label className="field-label">
                    Requested pickup or meeting location
                    <input
                      maxLength={200}
                      value={pickupLocation}
                      onChange={event => setPickupLocation(event.target.value)}
                      className="field-input"
                      placeholder={selectedTransport.pickup_location_note || selectedTransport.meeting_point || offer?.itinerary?.meeting_point || 'Where will you meet?'}
                    />
                  </label>

                  <label className="field-label">
                    Special requests <span className="font-normal text-slate-600">(optional, {500 - specialRequests.length} characters left)</span>
                    <textarea
                      maxLength={500}
                      aria-invalid={!!requestsError}
                      aria-describedby={requestsError ? 'booking-requests-error' : undefined}
                      value={specialRequests}
                      onChange={event => setSpecialRequests(event.target.value)}
                      rows={3}
                      className="field-input"
                    />
                    {requestsError && <span id="booking-requests-error" role="alert" className="mt-1 block font-normal text-red-800">{requestsError}</span>}
                  </label>

                  <button type="button" disabled={!canContinue} onClick={() => setStep(2)} className="btn-primary">Review itemized summary</button>
                </div>
              ) : (
                <div className="mt-8 space-y-6">
                  <h2 className="text-2xl font-bold text-forest">Itemized booking summary</h2>
                  <dl className="grid gap-3 text-sm sm:grid-cols-2">
                    <div><dt className="text-slate-600">Experience</dt><dd className="font-semibold">{offer?.experience_title}</dd></div>
                    <div><dt className="text-slate-600">Guide</dt><dd className="font-semibold">{offer?.guide_name}</dd></div>
                    <div><dt className="text-slate-600">Schedule (Philippine time)</dt><dd className="font-semibold tabular-nums">{tourType === 'exclusive' ? date : `${departure?.date} ${departure?.time}`}</dd></div>
                    <div><dt className="text-slate-600">Participants</dt><dd className="font-semibold tabular-nums">{participants}</dd></div>
                    <div><dt className="text-slate-600">Transportation</dt><dd className="font-semibold">{transportNames[selectedTransport.mode] || selectedTransport.mode}{selectedTransport.mode !== 'own' ? ' (awaiting guide confirmation)' : ''}</dd></div>
                    <div><dt className="text-slate-600">Pickup / meeting point</dt><dd className="font-semibold">{pickupLocation.trim() || selectedTransport.meeting_point || offer?.itinerary?.meeting_point || 'Per guide itinerary'}</dd></div>
                  </dl>

                  <div className="rounded-xl border border-slate-200 p-4 text-sm">
                    <p className="font-bold text-forest">Cost breakdown (PHP)</p>
                    <dl className="mt-3 space-y-2">
                      <div className="flex justify-between gap-4">
                        <dt className="text-slate-700">{tourType === 'exclusive' ? 'Exclusive package price' : `Joiners seats (${participants} × ${money(departure?.price_per_person_cents || 0)})`}</dt>
                        <dd className="font-semibold tabular-nums">{money(breakdown.baseCents)}</dd>
                      </div>
                      <div className="flex justify-between gap-4">
                        <dt className="text-slate-700">Transportation ({transportNames[selectedTransport.mode] || selectedTransport.mode})</dt>
                        <dd className="font-semibold tabular-nums">{money(breakdown.transportCents)}</dd>
                      </div>
                      <div className="flex justify-between gap-4 border-t border-slate-200 pt-2 font-bold text-forest">
                        <dt>Total guide-quoted price</dt>
                        <dd className="tabular-nums">{money(breakdown.totalCents)}</dd>
                      </div>
                      <div className="flex justify-between gap-4 text-slate-700">
                        <dt>Required reservation fee (after guide accepts)</dt>
                        <dd className="font-semibold tabular-nums">{money(breakdown.reservationFeeCents)}</dd>
                      </div>
                      <div className="flex justify-between gap-4 text-slate-700">
                        <dt>Remaining balance after reservation fee</dt>
                        <dd className="font-semibold tabular-nums">{money(breakdown.remainingBalanceCents)}</dd>
                      </div>
                    </dl>
                    <p className="mt-3 text-xs text-slate-600">Payments are arranged directly between you and your guide after your request is accepted. ImpaExplore does not process, collect, or hold payments.</p>
                  </div>

                  <div className="space-y-3 rounded-xl bg-green-50 p-4 text-sm text-slate-800">
                    <p className="font-bold text-forest">Guide booking & cancellation policy (Version {policy?.version || 1})</p>
                    <p className="whitespace-pre-line">{policy?.cancellation_policy || offer?.cancellation_policy}</p>
                    {policy && (
                      <dl className="grid gap-2 border-t border-green-900/10 pt-3 text-xs sm:grid-cols-2">
                        <div><dt className="font-semibold text-forest">Accepted payment methods</dt><dd>{policy.accepted_payment_methods}</dd></div>
                        <div><dt className="font-semibold text-forest">Payment & cancellation cutoffs</dt><dd>Pay within {policy.payment_deadline_hours}h of acceptance · Cancel {policy.cancellation_deadline_hours}h before tour</dd></div>
                        <div className="sm:col-span-2"><dt className="font-semibold text-forest">Balance settlement</dt><dd>{policy.balance_settlement_terms}</dd></div>
                        <div className="sm:col-span-2"><dt className="font-semibold text-forest">Refund conditions</dt><dd>{policy.refund_conditions}</dd></div>
                        <div className="sm:col-span-2"><dt className="font-semibold text-forest">Rescheduling conditions</dt><dd>{policy.rescheduling_conditions}</dd></div>
                        <div className="sm:col-span-2"><dt className="font-semibold text-forest">Participant transfers</dt><dd>{policy.participant_transfer_allowed ? (policy.participant_transfer_policy || 'Allowed with guide approval.') : 'Not permitted under this guide’s policy.'}</dd></div>
                        <div className="sm:col-span-2"><dt className="font-semibold text-forest">No-show policy</dt><dd>{policy.no_show_policy}</dd></div>
                        {policy.additional_instructions && <div className="sm:col-span-2"><dt className="font-semibold text-forest">Additional instructions</dt><dd>{policy.additional_instructions}</dd></div>}
                      </dl>
                    )}
                  </div>

                  <label className="flex items-start gap-3 text-sm">
                    <input type="checkbox" className="mt-1" checked={termsAccepted} onChange={event => setTermsAccepted(event.target.checked)} />
                    <span>I have reviewed and accept the itinerary, itemized price breakdown, external payment terms, and the guide’s booking, cancellation, refund, rescheduling, transfer, and no-show policies.</span>
                  </label>

                  {message && <p role="alert" className="text-sm text-red-800">{message}</p>}
                  <div className="flex flex-wrap gap-3">
                    <button type="button" onClick={() => setStep(1)} className="btn-secondary">Edit details</button>
                    <button type="button" disabled={!termsAccepted || state === 'sending'} onClick={submit} className="btn-primary">
                      {state === 'sending' ? 'Sending request…' : 'Request booking'}
                    </button>
                  </div>
                </div>
              )}
            </div>
            <ItineraryPreview offer={offer} />
          </div>
        )}
      </Content>
      {!workspace && <PublicFooter />}
    </div>
  )
}
