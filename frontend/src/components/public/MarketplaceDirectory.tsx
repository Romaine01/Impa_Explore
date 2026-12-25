import { useEffect, useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { ArrowUpRightIcon, Breadcrumbs, EmptyState, MountainIcon, SkeletonGrid } from '../shared/DesignPrimitives'
import { PublicHeader } from './PublicChrome'

type Kind = 'destinations' | 'tours' | 'guides'
type Listing = { slug: string; title?: string; name?: string; summary?: string; biography?: string; cover_image?: string; cover_alt?: string; image_url?: string; category?: string; starting_price?: string }
const titles: Record<Kind, string> = { destinations: 'Destinations', tours: 'Guided Tours', guides: 'Find Local Guides' }
const listingNouns: Record<Kind, string> = { destinations: 'destinations', tours: 'guided tours', guides: 'local guides' }
const subtitles: Record<Kind, string> = {
  destinations: 'Reviewed highland viewpoints, ranches, rivers, and trailheads across Impasug-ong.',
  tours: 'Published tours led by local guides across Impasug-ong.',
  guides: 'Independent Impasug-ong tour guides approved for platform participation.',
}

function safeImage(value?: string) {
  if (!value) return ''
  if (value.startsWith('/api/v1/media/')) return value
  try {
    const url = new URL(value)
    return url.protocol === 'https:' ? url.href : ''
  } catch {
    return ''
  }
}

export default function MarketplaceDirectory({ kind }: { kind: Kind }) {
  const [params, setParams] = useSearchParams()
  const search = params.get('search') || ''
  const destination = params.get('destination') || ''
  const specialty = params.get('specialty') || ''
  const service = params.get('service') || ''
  const page = Math.max(1, Math.min(100, Number(params.get('page')) || 1))
  const [items, setItems] = useState<Listing[]>([])
  const [more, setMore] = useState(false)
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading')

  useEffect(() => {
    const controller = new AbortController()
    setStatus('loading')
    const query = new URLSearchParams({ page: String(page), search })
    if (kind === 'guides') {
      if (destination) query.set('destination', destination)
      if (specialty) query.set('specialty', specialty)
      if (service) query.set('service', service)
    }
    fetch(`/api/v1/marketplace/${kind}?${query}`, { signal: controller.signal })
      .then(response => response.ok ? response.json() as Promise<{ data: Listing[]; has_more: boolean }> : Promise.reject(new Error('Unavailable')))
      .then(result => { if (controller.signal.aborted) return; setItems(result.data); setMore(result.has_more); setStatus('ready') })
      .catch(() => { if (!controller.signal.aborted) setStatus('error') })
    return () => controller.abort()
  }, [kind, page, search, destination, specialty, service])

  function setFilter(key: string, value: string) {
    const next = new URLSearchParams(params)
    if (value) next.set(key, value); else next.delete(key)
    next.delete('page')
    setParams(next)
  }
  function setPage(next: number) {
    const nextParams = new URLSearchParams(params)
    nextParams.set('page', String(next))
    setParams(nextParams)
  }

  const hasFilters = Boolean(search || destination || specialty || service)

  return (
    <div className="min-h-screen bg-paper text-slate-900">
      <a href="#content" className="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:rounded-lg focus:bg-white focus:p-3 focus:font-semibold focus:text-forest">Skip to content</a>
      <PublicHeader />
      <main id="content" className="site-container py-10 sm:py-14">
        <Breadcrumbs items={[{ label: 'Home', to: '/' }, { label: titles[kind] }]} />
        <h1 className="display-heading mt-4 text-4xl sm:text-5xl">{titles[kind]}</h1>
        <p className="mt-3 max-w-2xl text-base text-slate-700">{subtitles[kind]}</p>

        <div className="surface-card mt-8 p-5 sm:p-6">
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <label className={`field-label ${kind === 'guides' ? '' : 'sm:col-span-2 lg:col-span-3'}`}>
              Search {titles[kind].toLowerCase()}
              <input type="search" value={search} onChange={event => setFilter('search', event.target.value)} maxLength={100} placeholder="Name, category, or keyword" className="field-input" />
            </label>
            {kind === 'guides' && (
              <>
                <label className="field-label">
                  Destination
                  <input type="search" value={destination} maxLength={100} onChange={event => setFilter('destination', event.target.value)} placeholder="e.g. Communal Ranch" className="field-input" />
                </label>
                <label className="field-label">
                  Specialty
                  <input type="search" value={specialty} maxLength={100} onChange={event => setFilter('specialty', event.target.value)} placeholder="e.g. Ridge trekking" className="field-input" />
                </label>
                <label className="field-label">
                  Service
                  <input type="search" value={service} maxLength={100} onChange={event => setFilter('service', event.target.value)} placeholder="e.g. 4x4 pickup" className="field-input" />
                </label>
              </>
            )}
            {hasFilters && (
              <div className="flex items-end">
                <button type="button" onClick={() => setParams(new URLSearchParams())} className="btn-secondary w-full">Clear filters</button>
              </div>
            )}
          </div>
        </div>

        {status === 'loading' && <SkeletonGrid count={6} />}
        {status === 'error' && (
          <div className="mt-8">
            <EmptyState title="Listings are temporarily unavailable" description="Please check your connection or try reloading this directory in a moment." />
          </div>
        )}
        {status === 'ready' && (
          items.length ? (
            <>
              <div className="listing-card-grid mt-8">
                {items.map(item => {
                  const img = safeImage(item.cover_image || item.image_url)
                  const title = item.title || item.name || 'Listing'
                  return (
                    <article key={item.slug} className="interactive-card flex flex-col overflow-hidden">
                      <div className="aspect-[16/10] overflow-hidden bg-forest-soft">
                        {img ? (
                          <img src={img} alt={item.cover_alt || title} loading="lazy" className="card-media h-full w-full object-cover" />
                        ) : (
                          <div className="flex h-full w-full items-center justify-center text-forest/40">
                            <MountainIcon className="h-10 w-10" />
                          </div>
                        )}
                      </div>
                      <div className="flex flex-1 flex-col p-6">
                        {item.category && <span className="mb-2 w-fit rounded-full bg-forest-soft px-3 py-0.5 text-xs font-bold text-forest">{item.category}</span>}
                        <h2 className="text-xl font-bold text-forest">{title}</h2>
                        <p className="mt-2.5 line-clamp-3 flex-1 text-sm leading-relaxed text-slate-700">{item.summary || item.biography}</p>
                        <div className="mt-5 flex items-center justify-between gap-2 pt-2">
                          <Link to={`/${kind}/${encodeURIComponent(item.slug)}`} className="inline-flex items-center gap-1.5 text-sm font-bold text-forest hover:underline">
                            <span>View details</span>
                            <ArrowUpRightIcon className="h-4 w-4" />
                          </Link>
                          {item.starting_price && <span className="text-xs font-semibold text-slate-600 tabular-nums">From {item.starting_price}</span>}
                        </div>
                      </div>
                    </article>
                  )
                })}
              </div>
              <nav aria-label="Results pages" className="mt-9 flex flex-wrap items-center justify-between gap-4">
                <button type="button" disabled={page === 1} onClick={() => setPage(page - 1)} className="btn-secondary btn-sm">Previous page</button>
                <span className="text-sm font-semibold text-slate-700 tabular-nums">Page {page}</span>
                <button type="button" disabled={!more || page === 100} onClick={() => setPage(page + 1)} className="btn-secondary btn-sm">Next page</button>
              </nav>
            </>
          ) : (
            <div className="mt-8">
              <EmptyState
                title={hasFilters ? 'No listings match these filters' : `No published ${listingNouns[kind]} yet`}
                description={hasFilters ? 'Try clearing one or more search terms to broaden your results.' : 'Listings appear here once verified by ImpaExplore.'}
              />
            </div>
          )
        )}
      </main>
    </div>
  )
}
