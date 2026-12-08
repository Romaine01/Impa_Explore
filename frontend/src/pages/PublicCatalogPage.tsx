import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { Breadcrumbs, EmptyState, SkeletonGrid } from '../components/DesignPrimitives'
import { StarDisplay } from '../workspaces/TouristReviewsWorkspace'

type CatalogEntry = { slug?: string; title?: string; comment?: string; summary?: string; rating?: number; experience_slug?: string }

export default function PublicCatalogPage({ kind }: { kind: 'reviews' | 'itineraries' }) {
  const [entries, setEntries] = useState<CatalogEntry[]>([])
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading')

  useEffect(() => {
    const controller = new AbortController()
    setStatus('loading')
    fetch(`/api/v1/${kind}`, { signal: controller.signal })
      .then(response => { if (!response.ok) throw new Error('Unavailable'); return response.json() })
      .then((result: { data: CatalogEntry[] }) => { setEntries(result.data); setStatus('ready') })
      .catch(() => { if (!controller.signal.aborted) setStatus('error') })
    return () => controller.abort()
  }, [kind])

  const heading = kind === 'reviews' ? 'Client Experiences' : 'Published Itineraries'
  const subtitle = kind === 'reviews'
    ? 'Authentic traveler ratings submitted after completed tours with approved local guides.'
    : 'Day-by-day schedules published by approved Impasug-ong tour guides.'

  return (
    <>
      <a href="#content" className="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:rounded-lg focus:bg-white focus:p-3 focus:font-semibold focus:text-forest">Skip to content</a>
      <main id="content" className="min-h-screen bg-paper px-4 py-10 sm:px-6 sm:py-14">
        <div className="mx-auto max-w-6xl">
          <Breadcrumbs items={[{ label: 'Home', to: '/' }, { label: heading }]} />
          <h1 className="display-heading mt-4 text-4xl sm:text-5xl">{heading}</h1>
          <p className="mt-3 max-w-2xl text-base text-slate-700">{subtitle}</p>

          {status === 'loading' && <SkeletonGrid count={4} />}
          {status === 'error' && (
            <div className="mt-8">
              <EmptyState title="Catalog temporarily unavailable" description="Please try reloading in a moment." actionLabel="Back to home" actionTo="/" />
            </div>
          )}
          {status === 'ready' && entries.length === 0 && (
            <div className="mt-8">
              <EmptyState
                title={kind === 'reviews' ? 'No verified reviews published yet' : 'No published itineraries yet'}
                description={kind === 'reviews' ? 'Reviews appear here once tourists complete confirmed tours and share their feedback.' : 'Itineraries appear here once approved guides publish their schedules.'}
                actionLabel="Explore experiences"
                actionTo="/experiences"
              />
            </div>
          )}
          {status === 'ready' && entries.length > 0 && (
            <div className="mt-8 grid gap-5 sm:grid-cols-2">
              {entries.map((entry, index) => (
                <article key={entry.slug || index} className="surface-card p-6">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <h2 className="text-lg font-bold text-forest">{entry.title || entry.experience_slug || 'Guided Tour'}</h2>
                    {typeof entry.rating === 'number' && (
                      <div className="flex items-center gap-2">
                        <StarDisplay rating={entry.rating} />
                        <span className="text-sm font-bold text-forest tabular-nums">{entry.rating} / 5</span>
                      </div>
                    )}
                  </div>
                  <p className="mt-3 whitespace-pre-line text-sm leading-relaxed text-slate-700">{entry.summary || entry.comment}</p>
                  {entry.experience_slug && (
                    <Link to={`/experiences/${encodeURIComponent(entry.experience_slug)}`} className="mt-4 inline-block text-xs font-bold text-forest underline">
                      View experience →
                    </Link>
                  )}
                </article>
              ))}
            </div>
          )}
        </div>
      </main>
    </>
  )
}
