import { useEffect, useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router-dom'
import { TOURIST_PATHS } from '../../lib/navigation'

type Activity = { day: number; time: string; title: string; details: string }
type Itinerary = { slug: string; title: string; experience_slug?: string; tour_type?: string; duration_type?: string; meeting_point?: string; activities?: Activity[] }

export default function GuideItineraries({ kind = 'guides', workspace = false }: { kind?: 'guides' | 'tours'; workspace?: boolean }) {
  const { slug } = useParams()
  const [params] = useSearchParams()
  const touristContext = workspace || params.get('from') === 'tourist'
  const [items, setItems] = useState<Itinerary[]>([])
  const [photos, setPhotos] = useState<{ url: string; alt: string }[]>([])

  useEffect(() => {
    if (!slug) return
    const controller = new AbortController()
    fetch(`/api/v1/${kind}/${encodeURIComponent(slug)}`, { signal: controller.signal })
      .then(response => response.ok ? response.json() : null)
      .then((result: { itineraries?: Itinerary[]; photos?: { url: string; alt: string }[] } | null) => {
        if (result?.itineraries) setItems(result.itineraries)
        if (result?.photos) setPhotos(result.photos)
      })
      .catch(() => {})
    return () => controller.abort()
  }, [slug, kind])

  if (!items.length && !photos.length) return null

  return (
    <section className="border-y border-green-950/10 bg-paper-subtle py-14" aria-label="Guide gallery and itineraries">
      <div className="site-container">
        {photos.length > 0 && (
          <>
            <h2 className="section-heading">Photo gallery</h2>
            <div className="listing-card-grid mt-6">
              {photos.map((photo, index) => (
                <figure key={`${photo.url}-${index}`} className="surface-card overflow-hidden">
                  <img src={photo.url} alt={photo.alt} loading="lazy" className="aspect-[4/3] w-full object-cover" />
                </figure>
              ))}
            </div>
          </>
        )}

        {items.length > 0 && (
          <>
            <h2 className={`section-heading ${photos.length > 0 ? 'mt-12' : ''}`}>Published tour itineraries</h2>
            <div className="mt-6 grid gap-5 md:grid-cols-2">
              {items.map(item => (
                <article key={item.slug} className="surface-card p-6">
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div>
                      <h3 className="text-xl font-bold text-forest">{item.title}</h3>
                      <p className="mt-1 text-xs font-semibold uppercase tracking-wider text-slate-600">
                        {item.tour_type?.replace('_', ' ')} · {item.duration_type?.replace('_', ' ')}
                      </p>
                    </div>
                    {kind === 'guides' && item.experience_slug && (
                      <Link to={`${touristContext ? `${TOURIST_PATHS.tours}/${encodeURIComponent(item.experience_slug)}/book` : `/book/${encodeURIComponent(item.experience_slug)}`}?guide=${encodeURIComponent(slug || '')}`} className="btn-primary btn-sm">
                        Request this tour
                      </Link>
                    )}
                  </div>
                  {item.meeting_point && <p className="mt-3 text-sm text-slate-700"><strong>Meeting point:</strong> {item.meeting_point}</p>}
                  <ol className="mt-5 space-y-3">
                    {item.activities?.map((step, index) => (
                      <li key={`${step.day}-${step.time}-${index}`} className="rounded-xl bg-forest-soft/70 p-3.5 text-sm">
                        <span className="text-xs font-bold text-forest tabular-nums">Day {step.day} · {step.time}</span>
                        <h4 className="mt-0.5 font-bold text-slate-900">{step.title}</h4>
                        <p className="mt-1 text-xs leading-relaxed text-slate-700">{step.details}</p>
                      </li>
                    ))}
                  </ol>
                </article>
              ))}
            </div>
          </>
        )}
      </div>
    </section>
  )
}
