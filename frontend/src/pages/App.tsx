import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { ArrowUpRightIcon, CompassIcon, EmptyState, MountainIcon, SkeletonGrid, UsersIcon } from '../components/DesignPrimitives'
import { PublicFooter, PublicHeader } from '../components/PublicChrome'

const sections = ['Destinations', 'Experiences', 'Find Guides'] as const
type Section = (typeof sections)[number]
type CatalogItem = { slug: string; title: string; summary: string; cover_image?: string }

function safeImage(value?: string) {
  try {
    const url = new URL(value || '')
    return url.protocol === 'https:' ? url.href : ''
  } catch {
    return ''
  }
}

export default function App() {
  const [section, setSection] = useState<Section>('Destinations')
  const [destinations, setDestinations] = useState<CatalogItem[]>([])
  const [catalogStatus, setCatalogStatus] = useState<'loading' | 'ready' | 'unavailable'>('loading')
  const [otherItems, setOtherItems] = useState<CatalogItem[]>([])
  const [otherStatus, setOtherStatus] = useState<'loading' | 'ready' | 'unavailable'>('loading')

  useEffect(() => {
    const controller = new AbortController()
    fetch('/api/v1/marketplace/destinations?page=1', { signal: controller.signal })
      .then(response => {
        if (!response.ok) throw new Error('Catalog unavailable')
        return response.json() as Promise<{ data: CatalogItem[] }>
      })
      .then(result => { setDestinations(result.data); setCatalogStatus('ready') })
      .catch(() => { if (!controller.signal.aborted) setCatalogStatus('unavailable') })
    return () => controller.abort()
  }, [])

  useEffect(() => {
    if (section === 'Destinations') return
    const controller = new AbortController()
    setOtherStatus('loading')
    const path = section === 'Experiences' ? 'experiences' : 'guides'
    fetch(`/api/v1/marketplace/${path}?page=1`, { signal: controller.signal })
      .then(response => { if (!response.ok) throw new Error('Catalog unavailable'); return response.json() })
      .then((result: { data: (CatalogItem & { name?: string; biography?: string; image_url?: string })[] }) => {
        setOtherItems(result.data.map(item => ({
          slug: item.slug,
          title: item.name || item.title,
          summary: item.biography || item.summary,
          cover_image: item.cover_image || item.image_url,
        })))
        setOtherStatus('ready')
      })
      .catch(() => { if (!controller.signal.aborted) setOtherStatus('unavailable') })
    return () => controller.abort()
  }, [section])

  const activeStatus = section === 'Destinations' ? catalogStatus : otherStatus
  const activeItems = section === 'Destinations' ? destinations : otherItems
  const routePrefix = section === 'Destinations' ? 'destinations' : section === 'Experiences' ? 'experiences' : 'guides'

  return (
    <div className="min-h-screen bg-paper text-slate-900">
      <a href="#main" className="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:rounded-lg focus:bg-white focus:p-3 focus:font-semibold focus:text-forest">Skip to content</a>
      <PublicHeader />
      <main id="main">
        <section className="relative overflow-hidden bg-forest-deep text-white">
          <svg className="pointer-events-none absolute inset-0 h-full w-full opacity-15" viewBox="0 0 1200 600" fill="none" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
            <path d="M0 460 C 260 360, 460 520, 740 390 C 940 295, 1080 350, 1200 300 L 1200 600 L 0 600 Z" fill="#1B5E20" />
            <path d="M0 520 C 310 430, 580 560, 880 450 C 1030 395, 1130 430, 1200 400" stroke="#FDE68A" strokeWidth="1.5" />
          </svg>
          <div className="relative mx-auto grid max-w-6xl items-center gap-10 px-4 py-16 sm:px-6 sm:py-24 lg:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)]">
            <div>
              <h1 className="font-display text-4xl font-extrabold leading-[1.08] tracking-[-0.025em] text-white sm:text-6xl">
                Ridges, ranches, and local guides in <span className="text-amber-300">Impasug-ong.</span>
              </h1>
              <p className="mt-6 max-w-xl text-base leading-relaxed text-slate-200 sm:text-lg">
                Browse reviewed Bukidnon destinations, compare transparent guide itineraries and vehicle options, and request private Exclusive or scheduled Joiners tours directly with local guides.
              </p>
              <div className="mt-8 flex flex-wrap gap-3">
                <Link to="/destinations" className="btn-gold">
                  <span>Explore destinations</span>
                  <ArrowUpRightIcon />
                </Link>
                <Link to="/guides" className="inline-flex min-h-11 items-center justify-center gap-2 rounded-xl border border-white/25 bg-white/10 px-5 py-3 text-sm font-bold text-white hover:bg-white/20">
                  Meet approved guides
                </Link>
              </div>
            </div>

            <div className="rounded-2xl border border-white/15 bg-white/10 p-6 backdrop-blur-sm">
              <h2 className="text-lg font-bold text-white">Plan with clear expectations</h2>
              <ul className="mt-4 space-y-3.5 text-sm text-slate-100">
                <li className="flex items-start gap-3">
                  <span className="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-amber-300/20 text-amber-200"><CompassIcon className="h-4 w-4" /></span>
                  <span><strong>Published itineraries & safety advisories</strong> reviewed before appearing in the catalog.</span>
                </li>
                <li className="flex items-start gap-3">
                  <span className="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-amber-300/20 text-amber-200"><UsersIcon className="h-4 w-4" /></span>
                  <span><strong>Exclusive or Joiners capacity locks</strong> preventing conflicting tours or overbooked seats.</span>
                </li>
                <li className="flex items-start gap-3">
                  <span className="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-amber-300/20 text-amber-200"><MountainIcon className="h-4 w-4" /></span>
                  <span><strong>Direct guide coordination</strong> for 4×4, van, or habal-habal pickup and external reservation fees.</span>
                </li>
              </ul>
            </div>
          </div>
        </section>

        <section id="explore" className="mx-auto max-w-6xl scroll-mt-16 px-4 py-14 sm:px-6 sm:py-20">
          <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
            <div>
              <h2 className="section-heading">Explore Impasug-ong</h2>
              <p className="mt-2 max-w-xl text-sm text-slate-700 sm:text-base">Switch between reviewed highland destinations, guided trail experiences, and approved local guides.</p>
            </div>
            <Link to={`/${routePrefix}`} className="text-sm font-bold text-forest underline underline-offset-4">
              View full {section.toLowerCase()} directory →
            </Link>
          </div>

          <div className="mt-6 flex flex-wrap gap-2 border-b border-slate-200 pb-3" role="group" aria-label="Explore categories">
            {sections.map(item => (
              <button
                key={item}
                type="button"
                aria-pressed={section === item}
                aria-controls="explore-panel"
                onClick={() => setSection(item)}
                className={`min-h-11 rounded-full px-4 py-2.5 text-sm font-bold transition-colors sm:px-5 ${section === item ? 'bg-forest text-white' : 'border border-green-950/15 bg-white text-slate-700 hover:bg-forest-soft'}`}
              >
                {item}
              </button>
            ))}
          </div>

          <div id="explore-panel" role="region" aria-label={section} className="mt-6">
            {activeStatus === 'loading' && <SkeletonGrid count={3} />}
            {activeStatus === 'unavailable' && (
              <EmptyState
                title={`${section} are temporarily unavailable`}
                description="We could not reach the marketplace catalog right now. Please refresh or browse directly from the directory."
                actionLabel={`Open ${section.toLowerCase()}`}
                actionTo={`/${routePrefix}`}
              />
            )}
            {activeStatus === 'ready' && activeItems.length > 0 && (
              <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
                {activeItems.slice(0, 6).map(item => {
                  const img = safeImage(item.cover_image)
                  return (
                    <article key={item.slug} className="interactive-card flex flex-col overflow-hidden">
                      <div className="aspect-[16/10] overflow-hidden bg-forest-soft">
                        {img ? (
                          <img src={img} alt={item.title} loading="lazy" className="card-media h-full w-full object-cover" />
                        ) : (
                          <div className="flex h-full w-full items-center justify-center text-forest/40">
                            <MountainIcon className="h-10 w-10" />
                          </div>
                        )}
                      </div>
                      <div className="flex flex-1 flex-col p-6">
                        <h3 className="text-xl font-bold text-forest">{item.title}</h3>
                        <p className="mt-2.5 line-clamp-3 flex-1 text-sm leading-relaxed text-slate-700">{item.summary}</p>
                        <Link to={`/${routePrefix}/${encodeURIComponent(item.slug)}`} className="mt-5 inline-flex items-center gap-1.5 text-sm font-bold text-forest hover:underline">
                          <span>View details</span>
                          <ArrowUpRightIcon className="h-4 w-4" />
                        </Link>
                      </div>
                    </article>
                  )
                })}
              </div>
            )}
            {activeStatus === 'ready' && activeItems.length === 0 && (
              <EmptyState
                title={`Verified ${section.toLowerCase()} will appear here`}
                description="Local details, permissions, and guide profiles are reviewed before publication so travelers only see verified listings."
                actionLabel="Learn how ImpaExplore works"
                actionTo="/about"
              />
            )}
          </div>
        </section>

        <section className="border-y border-green-950/10 bg-paper-subtle py-16">
          <div className="mx-auto grid max-w-6xl gap-6 px-4 sm:px-6 md:grid-cols-3">
            <div className="flex flex-col justify-center">
              <h2 className="section-heading">Two ways to book a local guide</h2>
              <p className="mt-3 text-sm leading-relaxed text-slate-700">
                Every tour stores a snapshot of your accepted itinerary, itemized PHP pricing, and cancellation terms.
              </p>
            </div>
            <article className="surface-card p-6 sm:p-7">
              <div className="flex h-11 w-11 items-center justify-center rounded-xl bg-forest-soft text-forest">
                <CompassIcon />
              </div>
              <h3 className="mt-4 text-xl font-bold text-forest">Exclusive private tours</h3>
              <p className="mt-2.5 text-sm leading-relaxed text-slate-700">
                Choose your preferred date, group size, and 4×4, van, habal-habal, or own transportation. Your guide reviews availability and confirms arrangements directly.
              </p>
            </article>
            <article className="surface-card p-6 sm:p-7">
              <div className="flex h-11 w-11 items-center justify-center rounded-xl bg-amber-100 text-gold-ink">
                <UsersIcon />
              </div>
              <h3 className="mt-4 text-xl font-bold text-forest">Scheduled Joiners departures</h3>
              <p className="mt-2.5 text-sm leading-relaxed text-slate-700">
                Reserve seats on a guide’s scheduled departure with transparent per-person rates, live remaining-slot counts, and automatic overbooking protection.
              </p>
            </article>
          </div>
        </section>

        <section id="about" className="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
          <div className="surface-card grid gap-6 p-6 sm:p-10 lg:grid-cols-[minmax(0,1.5fr)_auto] lg:items-center">
            <div>
              <h2 className="section-heading">Independent & rooted in Bukidnon</h2>
              <p className="mt-3 max-w-2xl text-sm leading-relaxed text-slate-700 sm:text-base">
                ImpaExplore connects travelers with approved local guides in Impasug-ong. Guides set their own rates, transportation offerings, and policies. ImpaExplore is not a government tourism agency or online payment processor.
              </p>
            </div>
            <div className="flex flex-wrap gap-3">
              <Link to="/apply-as-guide" className="btn-secondary">Apply as a guide</Link>
              <Link to="/experiences" className="btn-primary">Browse experiences</Link>
            </div>
          </div>
        </section>
      </main>
      <PublicFooter />
    </div>
  )
}
