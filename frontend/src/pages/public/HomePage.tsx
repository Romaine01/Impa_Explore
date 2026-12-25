import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { ArrowUpRightIcon, CompassIcon, EmptyState, MountainIcon, SkeletonGrid, UsersIcon } from '../../components/shared/DesignPrimitives'
import { PublicFooter, PublicHeader } from '../../components/public/PublicChrome'

type CatalogItem = {
  slug: string
  title: string
  summary: string
  location?: string
  cover_image?: string
  cover_alt?: string
}

const featuredSlugs = ['panimahawa-ridge', 'communal-ranch', 'cedar', 'mount-kulago', 'rotypeaks-ridge-camp']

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

function prioritizeDestinations(items: CatalogItem[]) {
  return items
    .map((item, index) => ({ item, index }))
    .sort((a, b) => {
      const priorityA = featuredSlugs.indexOf(a.item.slug)
      const priorityB = featuredSlugs.indexOf(b.item.slug)
      return (priorityA < 0 ? featuredSlugs.length : priorityA) - (priorityB < 0 ? featuredSlugs.length : priorityB) || a.index - b.index
    })
    .slice(0, 6)
    .map(({ item }) => item)
}

function DestinationCard({ item }: { item: CatalogItem }) {
  const image = safeImage(item.cover_image)
  const [imageAvailable, setImageAvailable] = useState(Boolean(image))

  return (
    <article className="interactive-card flex flex-col overflow-hidden">
      <div className="relative aspect-[16/10] overflow-hidden bg-forest-soft">
        {image && imageAvailable ? (
          <img
            src={image}
            alt={item.cover_alt || item.title}
            loading="lazy"
            className="card-media h-full w-full object-cover"
            onError={() => setImageAvailable(false)}
          />
        ) : (
          <div className="flex h-full flex-col items-center justify-center gap-2 text-forest/70" aria-label="Destination photo not available">
            <MountainIcon className="h-9 w-9" aria-hidden="true" />
            <span className="text-xs font-semibold">Photo not available</span>
          </div>
        )}
      </div>
      <div className="flex flex-1 flex-col p-5 sm:p-6">
        {item.location && <p className="text-xs font-semibold text-slate-600">{item.location}</p>}
        <h3 className="mt-1 text-xl font-bold text-forest">{item.title}</h3>
        <p className="mt-2.5 line-clamp-3 flex-1 text-sm leading-relaxed text-slate-700">{item.summary}</p>
        <Link to={`/destinations/${encodeURIComponent(item.slug)}`} className="mt-5 inline-flex min-h-11 items-center gap-1.5 text-sm font-bold text-forest hover:underline">
          <span>Explore {item.title}</span>
          <ArrowUpRightIcon className="h-4 w-4" />
        </Link>
      </div>
    </article>
  )
}

export default function HomePage() {
  const [destinations, setDestinations] = useState<CatalogItem[]>([])
  const [catalogStatus, setCatalogStatus] = useState<'loading' | 'ready' | 'unavailable'>('loading')

  useEffect(() => {
    const controller = new AbortController()
    fetch('/api/v1/marketplace/destinations?page=1', { signal: controller.signal })
      .then(response => {
        if (!response.ok) throw new Error('Destination catalog unavailable')
        return response.json() as Promise<{ data: CatalogItem[] }>
      })
      .then(result => {
        if (controller.signal.aborted) return
        setDestinations(Array.isArray(result.data) ? result.data : [])
        setCatalogStatus('ready')
      })
      .catch(() => {
        if (!controller.signal.aborted) setCatalogStatus('unavailable')
      })
    return () => controller.abort()
  }, [])

  const featuredDestinations = prioritizeDestinations(destinations)

  return (
    <div className="min-h-screen bg-paper text-slate-900">
      <a href="#main" className="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:rounded-lg focus:bg-white focus:p-3 focus:font-semibold focus:text-forest">Skip to content</a>
      <PublicHeader />
      <main id="main">
        <section className="bg-forest-deep text-white">
          <div className="site-container grid items-center gap-8 py-12 sm:py-16 lg:grid-cols-[minmax(0,1.2fr)_minmax(20rem,0.8fr)] lg:gap-12 lg:py-20">
            <div className="max-w-3xl">
              <h1 className="font-display text-4xl font-extrabold leading-[1.04] tracking-[-0.025em] text-white sm:text-5xl lg:text-6xl">
                Explore Bukidnon&apos;s <span className="text-amber-300">Mountain Tourism Capital.</span>
              </h1>
              <p className="mt-4 text-xs font-extrabold uppercase tracking-[0.18em] text-amber-200">IMPASUG-ONG, BUKIDNON</p>
              <p className="mt-4 max-w-[60ch] text-base leading-relaxed text-slate-100 sm:text-lg">
                Discover scenic ridges, the Communal Ranch, and local adventures with Impasug-ong guides.
              </p>
              <div className="mt-7 flex flex-wrap gap-3">
                <Link to="/destinations" className="btn-gold">
                  <span>Explore Destinations</span>
                  <ArrowUpRightIcon />
                </Link>
                <Link to="/guides" className="btn-secondary">
                  Find Local Guides
                </Link>
              </div>
            </div>

            <aside aria-labelledby="discover-title" className="rounded-2xl border border-white/15 bg-paper p-6 text-slate-900 sm:p-7">
              <h2 id="discover-title" className="font-display text-2xl font-bold text-forest">Discover Impasug-ong</h2>
              <ul className="mt-5 space-y-4">
                <li className="flex items-start gap-3">
                  <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-forest-soft text-forest">
                    <MountainIcon className="h-5 w-5" aria-hidden="true" />
                  </span>
                  <span>
                    <strong className="block text-sm font-bold text-slate-900">Mountain Adventures</strong>
                    <span className="mt-0.5 block text-sm leading-relaxed text-slate-700">Explore scenic ridges and trails.</span>
                  </span>
                </li>
                <li className="flex items-start gap-3">
                  <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-amber-100 text-gold-ink">
                    <CompassIcon className="h-5 w-5" aria-hidden="true" />
                  </span>
                  <span>
                    <strong className="block text-sm font-bold text-slate-900">Cowboy Heritage</strong>
                    <span className="mt-0.5 block text-sm leading-relaxed text-slate-700">Visit the famous Communal Ranch.</span>
                  </span>
                </li>
                <li className="flex items-start gap-3">
                  <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-forest-soft text-forest">
                    <UsersIcon className="h-5 w-5" aria-hidden="true" />
                  </span>
                  <span>
                    <strong className="block text-sm font-bold text-slate-900">Tribal Capital</strong>
                    <span className="mt-0.5 block text-sm leading-relaxed text-slate-700">Discover Bukidnon&apos;s cultural heritage.</span>
                  </span>
                </li>
              </ul>
            </aside>
          </div>
        </section>

        <section id="destinations" className="site-container scroll-mt-20 py-14 sm:py-18">
          <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
            <div>
              <h2 className="section-heading">Discover Impasug-ong</h2>
              <p className="mt-2 text-sm text-slate-700 sm:text-base">Explore mountains, nature, and local landmarks.</p>
            </div>
            <Link to="/destinations" className="inline-flex min-h-11 items-center gap-1.5 text-sm font-bold text-forest underline underline-offset-4">
              <span>View All Destinations</span>
              <ArrowUpRightIcon className="h-4 w-4" />
            </Link>
          </div>

          <div className="mt-7">
            {catalogStatus === 'loading' && <SkeletonGrid count={3} />}
            {catalogStatus === 'unavailable' && (
              <EmptyState
                title="Destinations are temporarily unavailable"
                description="The destination catalog could not be reached. You can still open the full directory or try again later."
                actionLabel="Open Destinations"
                actionTo="/destinations"
              />
            )}
            {catalogStatus === 'ready' && featuredDestinations.length > 0 && (
              <div className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4">
                {featuredDestinations.map(item => <DestinationCard key={item.slug} item={item} />)}
              </div>
            )}
            {catalogStatus === 'ready' && featuredDestinations.length === 0 && (
              <EmptyState
                title="No published destinations yet"
                description="Published listings will appear here when available."
                actionLabel="Open Destinations"
                actionTo="/destinations"
              />
            )}
          </div>
        </section>

        <section className="border-y border-green-950/10 bg-paper-subtle py-12 sm:py-16">
          <div className="site-container grid gap-8 lg:grid-cols-2 lg:gap-12">
            <div>
              <h2 className="section-heading">Tribal Capital of Bukidnon</h2>
              <p className="mt-3 max-w-prose text-sm leading-relaxed text-slate-700 sm:text-base">
                Impasug-ong is home to living Indigenous communities. Cultural knowledge belongs to its people; learn through community-led voices, follow local protocols, and ask permission before recording or sharing.
              </p>
            </div>
            <div className="surface-card p-6 sm:p-8">
              <h2 className="font-display text-2xl font-bold text-forest">Home of the Country&apos;s Finest Cowboys</h2>
              <p className="mt-3 text-sm leading-relaxed text-slate-700 sm:text-base">
                The Communal Ranch is a documented attraction in Impasug-ong. Confirm local access arrangements before setting out.
              </p>
            </div>
          </div>
        </section>

        <section className="site-container py-14 sm:py-18">
          <div className="flex flex-col gap-6 rounded-2xl bg-forest p-6 text-white sm:p-9 lg:flex-row lg:items-center lg:justify-between">
            <div>
              <h2 className="font-display text-3xl font-bold tracking-[-0.02em]">Meet the people who know these ridges.</h2>
              <p className="mt-2 max-w-2xl text-sm leading-relaxed text-green-50 sm:text-base">
                Find local guides, explore published tours, or share your knowledge of Impasug-ong.
              </p>
            </div>
            <div className="flex flex-wrap gap-3">
              <Link to="/guides" className="btn-gold">Find Local Guides</Link>
              <Link to="/tours" className="btn-secondary">Guided Tours</Link>
              <Link to="/apply-as-guide" className="inline-flex min-h-11 items-center px-2 text-sm font-bold text-white underline underline-offset-4 hover:text-amber-200">
                Apply as a Guide
              </Link>
            </div>
          </div>
        </section>
      </main>
      <PublicFooter />
    </div>
  )
}
