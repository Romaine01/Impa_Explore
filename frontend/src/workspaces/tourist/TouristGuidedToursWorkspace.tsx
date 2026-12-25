import { useEffect, useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router-dom'
import { Breadcrumbs, EmptyState, MountainIcon, SkeletonGrid } from '../../components/shared/DesignPrimitives'
import { parseBookingOptions, type Departure, type Offer } from '../../lib/bookingData'
import { TOURIST_PATHS } from '../../lib/navigation'
import { money } from '../booking/shared'

type Tour = {
  slug: string
  title: string
  summary?: string
  description?: string
  cover_image?: string
  cover_alt?: string
  destination_slug?: string
  location?: string
  category?: string
  starting_price?: string
  difficulty?: string
  estimated_duration?: string
  activities?: string[]
}

type Guide = {
  slug: string
  name: string
  biography?: string
  image_url?: string
}

type Activity = { day?: number; time?: string; title?: string; details?: string }
type Itinerary = {
  slug: string
  title: string
  summary?: string
  tour_type?: string
  duration_type?: string
  meeting_point?: string
  activities: Activity[]
}

type TourDetails = { tour: Tour; guides: Guide[]; itineraries: Itinerary[] }
type TourPageState = 'loading' | 'ready' | 'error' | 'missing'

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function optionalString(value: unknown): string | undefined {
  return typeof value === 'string' ? value : undefined
}

function parseTour(value: unknown): Tour | null {
  if (!isRecord(value) || typeof value.slug !== 'string') return null
  return {
    slug: value.slug,
    title: optionalString(value.title) || optionalString(value.name) || value.slug,
    summary: optionalString(value.summary),
    description: optionalString(value.description),
    cover_image: optionalString(value.cover_image) || optionalString(value.image_url),
    cover_alt: optionalString(value.cover_alt),
    destination_slug: optionalString(value.destination_slug),
    location: optionalString(value.location),
    category: optionalString(value.category),
    starting_price: optionalString(value.starting_price),
    difficulty: optionalString(value.difficulty),
    estimated_duration: optionalString(value.estimated_duration),
    activities: Array.isArray(value.activities) ? value.activities.filter((item): item is string => typeof item === 'string') : [],
  }
}

function parseGuide(value: unknown): Guide | null {
  if (!isRecord(value) || typeof value.slug !== 'string') return null
  return {
    slug: value.slug,
    name: optionalString(value.name) || value.slug,
    biography: optionalString(value.biography),
    image_url: optionalString(value.image_url) || optionalString(value.cover_image),
  }
}

function parseItinerary(value: unknown): Itinerary | null {
  if (!isRecord(value) || typeof value.slug !== 'string' || typeof value.title !== 'string') return null
  const activities = Array.isArray(value.activities)
    ? value.activities.flatMap(activity => {
        if (!isRecord(activity)) return []
        return [{
          day: typeof activity.day === 'number' ? activity.day : undefined,
          time: optionalString(activity.time),
          title: optionalString(activity.title),
          details: optionalString(activity.details),
        }]
      })
    : []
  return {
    slug: value.slug,
    title: value.title,
    summary: optionalString(value.summary),
    tour_type: optionalString(value.tour_type),
    duration_type: optionalString(value.duration_type),
    meeting_point: optionalString(value.meeting_point),
    activities,
  }
}

function parseTourDetails(value: unknown): TourDetails {
  if (!isRecord(value)) throw new Error('Tour details are unavailable.')
  const tour = parseTour(value.data)
  if (!tour) throw new Error('Tour details are unavailable.')
  return {
    tour,
    guides: Array.isArray(value.guides) ? value.guides.map(parseGuide).filter((item): item is Guide => item !== null) : [],
    itineraries: Array.isArray(value.itineraries) ? value.itineraries.map(parseItinerary).filter((item): item is Itinerary => item !== null) : [],
  }
}

function safeImage(value?: string): string {
  if (!value) return ''
  if (value.startsWith('/api/v1/media/')) return value
  try {
    const url = new URL(value)
    return url.protocol === 'https:' ? url.href : ''
  } catch {
    return ''
  }
}

function label(value?: string): string {
  return value ? value.replaceAll('_', ' ').replace(/\b\w/g, char => char.toUpperCase()) : ''
}

function formatSlug(value?: string): string {
  return value ? label(value.replaceAll('-', ' ')) : ''
}

export function TouristGuidedToursPage() {
  const [params, setParams] = useSearchParams()
  const search = params.get('search') || ''
  const page = Math.max(1, Math.min(100, Number(params.get('page')) || 1))
  const [tours, setTours] = useState<Tour[]>([])
  const [hasMore, setHasMore] = useState(false)
  const [state, setState] = useState<TourPageState>('loading')

  useEffect(() => {
    const controller = new AbortController()
    setState('loading')
    const query = new URLSearchParams({ page: String(page), search })
    fetch(`/api/v1/marketplace/tours?${query}`, { signal: controller.signal })
      .then(async response => {
        if (!response.ok) throw new Error('Could not load guided tours.')
        const result = await response.json() as { data?: unknown; has_more?: unknown }
        if (!Array.isArray(result.data)) throw new Error('Guided tours are unavailable.')
        const items = result.data.map(parseTour).filter((item): item is Tour => item !== null)
        if (!controller.signal.aborted) {
          setTours(items)
          setHasMore(result.has_more === true)
          setState('ready')
        }
      })
      .catch(() => {
        if (!controller.signal.aborted) setState('error')
      })
    return () => controller.abort()
  }, [page, search])

  function updateSearch(value: string) {
    const next = new URLSearchParams(params)
    if (value) next.set('search', value)
    else next.delete('search')
    next.delete('page')
    setParams(next, { replace: true })
  }

  function updatePage(value: number) {
    const next = new URLSearchParams(params)
    next.set('page', String(value))
    setParams(next)
  }

  return (
    <section>
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="display-heading text-3xl sm:text-4xl">Explore Guided Tours</h1>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-slate-700">
            Compare published Impasug-ong itineraries, local guides, tour types, and prices before planning a request.
          </p>
        </div>
        <Link to={TOURIST_PATHS.bookings} className="btn-secondary btn-sm">My Bookings</Link>
      </div>

      <label className="field-label mt-6 max-w-xl">
        Search guided tours
        <input
          type="search"
          value={search}
          onChange={event => updateSearch(event.target.value)}
          maxLength={100}
          placeholder="Search by tour name or activity"
          className="field-input"
        />
      </label>

      {state === 'loading' && <SkeletonGrid count={6} />}
      {state === 'error' && (
        <div className="mt-8">
          <EmptyState
            title="Guided tours are temporarily unavailable"
            description="Please try again in a moment or return to your Tourist Dashboard."
            actionLabel="Return to dashboard"
            actionTo={TOURIST_PATHS.dashboard}
          />
        </div>
      )}
      {state === 'ready' && tours.length === 0 && (
        <div className="mt-8">
          <EmptyState
            title={search ? 'No guided tours match your search' : 'No guided tours published yet'}
            description={search ? 'Try another tour name or activity.' : 'Published tours from approved local guides will appear here.'}
            actionLabel={search ? 'Clear search' : 'Return to dashboard'}
            actionTo={search ? TOURIST_PATHS.tours : TOURIST_PATHS.dashboard}
          />
        </div>
      )}
      {state === 'ready' && tours.length > 0 && (
        <>
          <div className="listing-card-grid mt-8">
            {tours.map(tour => {
              const image = safeImage(tour.cover_image)
              return (
                <article key={tour.slug} className="interactive-card flex flex-col overflow-hidden">
                  <div className="aspect-[16/10] overflow-hidden bg-forest-soft">
                    {image ? (
                      <img src={image} alt={tour.cover_alt || tour.title} loading="lazy" className="card-media h-full w-full object-cover" />
                    ) : (
                      <div className="flex h-full w-full items-center justify-center text-forest/40">
                        <MountainIcon className="h-10 w-10" />
                      </div>
                    )}
                  </div>
                  <div className="flex flex-1 flex-col p-6">
                    {tour.category && <span className="mb-2 w-fit rounded-full bg-forest-soft px-3 py-0.5 text-xs font-bold text-forest">{tour.category}</span>}
                    <h2 className="text-xl font-bold text-forest">{tour.title}</h2>
                    <p className="mt-2.5 line-clamp-3 flex-1 text-sm leading-relaxed text-slate-700">{tour.summary || tour.description}</p>
                    {tour.destination_slug && <p className="mt-4 text-xs font-semibold text-slate-600">Destination: {formatSlug(tour.destination_slug)}</p>}
                    {tour.starting_price && <p className="mt-1 text-sm font-semibold text-slate-700 tabular-nums">From {tour.starting_price}</p>}
                    <Link to={`${TOURIST_PATHS.tours}/${encodeURIComponent(tour.slug)}`} className="mt-5 inline-flex items-center gap-1.5 text-sm font-bold text-forest hover:underline">
                      View tour details
                    </Link>
                  </div>
                </article>
              )
            })}
          </div>
          <nav aria-label="Guided tour pages" className="mt-8 flex items-center justify-between gap-4">
            <button type="button" disabled={page === 1} onClick={() => updatePage(page - 1)} className="btn-secondary btn-sm">Previous</button>
            <span className="text-sm font-semibold text-slate-700 tabular-nums">Page {page}</span>
            <button type="button" disabled={!hasMore || page === 100} onClick={() => updatePage(page + 1)} className="btn-secondary btn-sm">Next</button>
          </nav>
        </>
      )}
    </section>
  )
}

export function TouristGuidedTourDetailPage() {
  const { slug = '' } = useParams()
  const [details, setDetails] = useState<TourDetails | null>(null)
  const [offers, setOffers] = useState<Offer[]>([])
  const [departures, setDepartures] = useState<Departure[]>([])
  const [state, setState] = useState<TourPageState>('loading')
  const [retry, setRetry] = useState(0)

  useEffect(() => {
    const controller = new AbortController()
    setState('loading')
    Promise.all([
      fetch(`/api/v1/tours/${encodeURIComponent(slug)}`, { signal: controller.signal }),
      fetch(`/api/v1/booking-options/${encodeURIComponent(slug)}`, { signal: controller.signal }),
    ])
      .then(async ([tourResponse, optionsResponse]) => {
        if (tourResponse.status === 404) {
          if (!controller.signal.aborted) setState('missing')
          return
        }
        if (!tourResponse.ok || !optionsResponse.ok) throw new Error('Could not load tour details.')
        const [tourData, optionsData] = await Promise.all([tourResponse.json(), optionsResponse.json()])
        const parsedDetails = parseTourDetails(tourData)
        const bookingOptions = parseBookingOptions(optionsData)
        if (!controller.signal.aborted) {
          setDetails(parsedDetails)
          setOffers(bookingOptions.offers)
          setDepartures(bookingOptions.departures)
          setState('ready')
        }
      })
      .catch(() => {
        if (!controller.signal.aborted) setState('error')
      })
    return () => controller.abort()
  }, [slug, retry])

  const tour = details?.tour

  return (
    <section>
      <Breadcrumbs items={[
        { label: 'Tourist Dashboard', to: TOURIST_PATHS.dashboard },
        { label: 'Explore Guided Tours', to: TOURIST_PATHS.tours },
        { label: tour?.title || 'Tour details' },
      ]} />

      {state === 'loading' && <SkeletonGrid count={2} />}
      {state === 'error' && (
        <div className="mt-8">
          <EmptyState
            title="Tour details are temporarily unavailable"
            description="Please try again or return to the guided tours directory."
            actionLabel="Browse guided tours"
            actionTo={TOURIST_PATHS.tours}
          />
          <button type="button" onClick={() => setRetry(value => value + 1)} className="btn-secondary btn-sm mt-4">Try again</button>
        </div>
      )}
      {state === 'missing' && (
        <div className="mt-8">
          <EmptyState
            title="Guided tour not found"
            description="This tour may no longer be published. Browse the current guided tours instead."
            actionLabel="Browse guided tours"
            actionTo={TOURIST_PATHS.tours}
          />
        </div>
      )}

      {state === 'ready' && details && tour && (
        <>
          <div className="mt-6 grid gap-7 lg:grid-cols-[minmax(0,1.6fr)_minmax(17rem,0.8fr)]">
            <div>
              <h1 className="display-heading text-3xl sm:text-4xl">{tour.title}</h1>
              <p className="mt-3 max-w-prose whitespace-pre-line text-sm leading-relaxed text-slate-700 sm:text-base">
                {tour.description || tour.summary}
              </p>
              {tour.activities?.length ? (
                <div className="mt-5 flex flex-wrap gap-2">
                  {tour.activities.map(activity => <span key={activity} className="rounded-full bg-forest-soft px-3 py-1 text-xs font-semibold text-forest">{activity}</span>)}
                </div>
              ) : null}
            </div>
            {safeImage(tour.cover_image) && (
              <div className="overflow-hidden rounded-2xl border border-green-950/10 bg-forest-soft">
                <img src={safeImage(tour.cover_image)} alt={tour.cover_alt || tour.title} className="aspect-[16/10] h-full w-full object-cover" />
              </div>
            )}
          </div>

          <dl className="mt-7 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
            {tour.destination_slug && <div className="surface-card p-4"><dt className="text-xs font-bold uppercase tracking-wide text-forest">Destination</dt><dd className="mt-1 text-sm font-semibold">{formatSlug(tour.destination_slug)}</dd></div>}
            {tour.location && <div className="surface-card p-4"><dt className="text-xs font-bold uppercase tracking-wide text-forest">Location</dt><dd className="mt-1 text-sm font-semibold">{tour.location}</dd></div>}
            {tour.difficulty && <div className="surface-card p-4"><dt className="text-xs font-bold uppercase tracking-wide text-forest">Difficulty</dt><dd className="mt-1 text-sm font-semibold">{label(tour.difficulty)}</dd></div>}
            {tour.estimated_duration && <div className="surface-card p-4"><dt className="text-xs font-bold uppercase tracking-wide text-forest">Estimated duration</dt><dd className="mt-1 text-sm font-semibold">{tour.estimated_duration}</dd></div>}
            {tour.starting_price && <div className="surface-card p-4"><dt className="text-xs font-bold uppercase tracking-wide text-forest">Published starting price</dt><dd className="mt-1 text-sm font-semibold tabular-nums">{tour.starting_price}</dd></div>}
          </dl>

          {details.itineraries.length > 0 && (
            <section className="mt-10">
              <h2 className="section-heading">Published itineraries</h2>
              <div className="mt-4 grid gap-4 md:grid-cols-2">
                {details.itineraries.map(itinerary => (
                  <article key={itinerary.slug} className="surface-card p-5">
                    <h3 className="text-lg font-bold text-forest">{itinerary.title}</h3>
                    {(itinerary.tour_type || itinerary.duration_type) && (
                      <p className="mt-1 text-xs font-semibold text-slate-600">
                        {[itinerary.tour_type, itinerary.duration_type].filter(Boolean).map(label).join(' · ')}
                      </p>
                    )}
                    {itinerary.summary && <p className="mt-3 text-sm leading-relaxed text-slate-700">{itinerary.summary}</p>}
                    {itinerary.meeting_point && <p className="mt-3 text-sm text-slate-700"><strong>Meeting point:</strong> {itinerary.meeting_point}</p>}
                    {itinerary.activities.length > 0 && (
                      <ol className="mt-4 space-y-2">
                        {itinerary.activities.map((activity, index) => (
                          <li key={`${itinerary.slug}-${index}`} className="rounded-lg bg-paper-subtle p-3 text-sm">
                            <span className="text-xs font-semibold text-forest">
                              {activity.day ? `Day ${activity.day}` : 'Itinerary'}{activity.time ? ` · ${activity.time}` : ''}
                            </span>
                            {activity.title && <p className="mt-1 font-semibold">{activity.title}</p>}
                            {activity.details && <p className="mt-1 text-xs leading-relaxed text-slate-700">{activity.details}</p>}
                          </li>
                        ))}
                      </ol>
                    )}
                  </article>
                ))}
              </div>
            </section>
          )}

          {details.guides.length > 0 && (
            <section className="mt-10">
              <h2 className="section-heading">Associated local guides</h2>
              <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                {details.guides.map(guide => {
                  const guideOffers = offers.filter(offer => offer.guide_slug === guide.slug)
                  return (
                    <article key={guide.slug} className="surface-card p-5">
                      <h3 className="text-lg font-bold text-forest">{guide.name}</h3>
                      {guide.biography && <p className="mt-2 line-clamp-3 text-sm leading-relaxed text-slate-700">{guide.biography}</p>}
                      {guideOffers.length > 0 && (
                        <p className="mt-3 text-xs font-semibold text-slate-600">
                          Offers {guideOffers.map(offer => label(offer.tour_type)).join(' and ')} tours
                        </p>
                      )}
                    </article>
                  )
                })}
              </div>
            </section>
          )}

          <section className="mt-10">
            <h2 className="section-heading">Booking options</h2>
            {offers.length === 0 ? (
              <div className="mt-4">
                <EmptyState title="No bookable offers published yet" description="This tour has no active guide offers. You can check again later or explore another guided tour." actionLabel="Browse guided tours" actionTo={TOURIST_PATHS.tours} />
              </div>
            ) : (
              <div className="mt-4 grid gap-4 lg:grid-cols-2">
                {offers.map(offer => {
                  const availableDepartures = departures.filter(item => item.offer_id === offer.id && item.status === 'open' && item.remaining_seats > 0)
                  return (
                    <article key={offer.id} className="surface-card p-5 sm:p-6">
                      <div className="flex flex-wrap items-start justify-between gap-3">
                        <div>
                          <h3 className="text-lg font-bold text-forest">{offer.guide_name}</h3>
                          <p className="mt-1 text-sm text-slate-700">{offer.itinerary_title}</p>
                        </div>
                        <span className="rounded-full bg-forest-soft px-3 py-1 text-xs font-bold text-forest">{label(offer.tour_type)}</span>
                      </div>
                      {offer.tour_type !== 'joiners' && offer.exclusive_price_cents > 0 && (
                        <p className="mt-4 text-sm text-slate-700">Exclusive tour: <strong className="tabular-nums">{money(offer.exclusive_price_cents)}</strong></p>
                      )}
                      {offer.tour_type !== 'exclusive' && (
                        <div className="mt-4">
                          <h4 className="text-sm font-bold text-forest">Available Joiners departures</h4>
                          {availableDepartures.length > 0 ? (
                            <ul className="mt-2 space-y-2">
                              {availableDepartures.map(departure => (
                                <li key={departure.id} className="flex flex-wrap justify-between gap-2 rounded-lg bg-paper-subtle p-3 text-sm">
                                  <span>{departure.date} · {departure.time} · {departure.remaining_seats} seats left</span>
                                  <strong className="tabular-nums">{money(departure.price_per_person_cents)} / person</strong>
                                </li>
                              ))}
                            </ul>
                          ) : <p className="mt-2 text-sm text-slate-600">No upcoming Joiners departures are open for booking.</p>}
                        </div>
                      )}
                      {offer.reservation_fee_cents > 0 && <p className="mt-3 text-xs text-slate-600">Reservation fee after guide acceptance: {money(offer.reservation_fee_cents)}</p>}
                      <Link
                        to={`${TOURIST_PATHS.tours}/${encodeURIComponent(slug)}/book?guide=${encodeURIComponent(offer.guide_slug)}`}
                        className="btn-primary mt-5 w-full"
                      >
                        Choose this guide
                      </Link>
                    </article>
                  )
                })}
              </div>
            )}
          </section>
        </>
      )}
    </section>
  )
}
