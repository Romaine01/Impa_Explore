import { useEffect, useRef, useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { Breadcrumbs, EmptyState, MountainIcon, SkeletonGrid } from '../shared/DesignPrimitives'
import { listGuideFavorites, removeGuideFavorite, saveGuideFavorite } from '../../lib/guideFavorites'
import { TOURIST_PATHS } from '../../lib/navigation'
import { validateMarketplacePriceRange } from '../../lib/validation'
import { PublicHeader } from './PublicChrome'

type Guide = {
  slug: string; name: string; summary?: string; biography?: string; image_url?: string; cover_image?: string; cover_alt?: string; photo_url?: string; photo_alt?: string
  specialties?: string[] | string; destinations?: string[] | string; messenger_url?: string
  average_rating?: number | null; review_count?: number; published_tour_count?: number; starting_price_cents?: number | null
}
type Result = { data: Guide[]; total: number; page: number; has_more: boolean }
const keys = ['destination', 'activity', 'tour_type', 'transportation', 'min_price', 'max_price', 'min_rating', 'departure_date', 'sort'] as const
const transportLabels: Record<string, string> = { '4x4': '4×4', van: 'Van', habal_habal: 'Habal-habal' }
const money = new Intl.NumberFormat('en-PH', { style: 'currency', currency: 'PHP', maximumFractionDigits: 0 })

function imageUrl(value?: string) {
  if (value?.startsWith('/api/v1/media/')) return value
  try { const url = new URL(value || ''); return url.protocol === 'https:' ? url.href : '' } catch { return '' }
}
function messengerUrl(value?: string) {
  try {
    const url = new URL(value || '')
    return url.protocol === 'https:' && ['m.me', 'messenger.com', 'www.messenger.com', 'facebook.com', 'www.facebook.com'].includes(url.hostname) ? url.href : ''
  } catch { return '' }
}
function terms(value?: string[] | string) { return Array.isArray(value) ? value.filter(Boolean) : value ? value.split(',').map(v => v.trim()).filter(Boolean) : [] }

export default function GuideMarketplace({ workspace = false }: { workspace?: boolean }) {
  const [params, setParams] = useSearchParams()
  const [searchDraft, setSearchDraft] = useState(params.get('search') || '')
  const [drawerOpen, setDrawerOpen] = useState(false)
  const [filtersOpen, setFiltersOpen] = useState(true)
  const [view, setView] = useState<'grid' | 'list'>('grid')
  const drawerClose = useRef<HTMLButtonElement>(null)
  const drawerTrigger = useRef<HTMLButtonElement>(null)
  const drawerPanel = useRef<HTMLElement>(null)
  const [result, setResult] = useState<Result | null>(null)
  const [status, setStatus] = useState<'loading' | 'ready' | 'validation_error' | 'network_error' | 'server_error' | 'rate_limited'>('loading')
  const [saved, setSaved] = useState<string[]>([])
  const [favoriteBusy, setFavoriteBusy] = useState<string | null>(null)
  const [favoriteError, setFavoriteError] = useState('')
  const page = Math.max(1, Math.min(100, Number(params.get('page')) || 1))
  const appliedSearch = params.get('search') || ''
  const queryString = params.toString()
  const priceErrors = validateMarketplacePriceRange(params.get('min_price') || '', params.get('max_price') || '')

  useEffect(() => { setSearchDraft(appliedSearch) }, [appliedSearch])
  useEffect(() => {
    const timer = window.setTimeout(() => {
      if (searchDraft === appliedSearch) return
      const next = new URLSearchParams(params)
      if (searchDraft.trim()) next.set('search', searchDraft.trim()); else next.delete('search')
      next.delete('page')
      setParams(next, { replace: true })
    }, 350)
    return () => window.clearTimeout(timer)
  }, [searchDraft, appliedSearch, params, setParams])
  useEffect(() => {
    const controller = new AbortController()
    if (Object.keys(priceErrors).length > 0) {
      setResult(null)
      setStatus('validation_error')
      return () => controller.abort()
    }
    setStatus('loading')
    const query = new URLSearchParams(params)
    query.set('page', String(page))
    fetch(`/api/v1/marketplace/guides?${query}`, { signal: controller.signal })
      .then(async response => {
        if (response.ok) return response.json() as Promise<Result>
        if (response.status === 422) { setStatus('validation_error'); return null }
        if (response.status === 429) { setStatus('rate_limited'); return null }
        setStatus('server_error')
        return null
      })
      .then(data => { if (!controller.signal.aborted && data) { setResult(data); setStatus('ready') } })
      .catch(() => { if (!controller.signal.aborted) setStatus('network_error') })
    return () => controller.abort()
  }, [queryString, page, priceErrors.max, priceErrors.min])
  useEffect(() => {
    if (!workspace) return
    listGuideFavorites().then(items => setSaved(items.map(item => item.slug)))
      .catch(() => setFavoriteError('Saved guides could not be loaded. Please try again.'))
  }, [workspace])
  useEffect(() => {
    if (!drawerOpen) return
    drawerClose.current?.focus()
    const close = (event: KeyboardEvent) => {
      if (event.key === 'Escape') { setDrawerOpen(false); drawerTrigger.current?.focus() }
      if (event.key === 'Tab') {
        const focusable = drawerPanel.current?.querySelectorAll<HTMLElement>('button, input, select, a[href]')
        if (!focusable?.length) return
        const first = focusable[0], last = focusable[focusable.length - 1]
        if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus() }
        else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus() }
      }
    }
    document.addEventListener('keydown', close)
    return () => document.removeEventListener('keydown', close)
  }, [drawerOpen])

  function update(key: string, value: string) {
    const next = new URLSearchParams(params)
    if (value) next.set(key, value); else next.delete(key)
    next.delete('page')
    setParams(next)
  }
  function changePage(value: number) { const next = new URLSearchParams(params); next.set('page', String(value)); setParams(next) }
  async function changeFavorite(guide: Guide) {
    setFavoriteBusy(guide.slug); setFavoriteError('')
    try {
      if (saved.includes(guide.slug)) { await removeGuideFavorite(guide.slug); setSaved(current => current.filter(slug => slug !== guide.slug)) }
      else { await saveGuideFavorite(guide.slug); setSaved(current => [...current, guide.slug]) }
    } catch { setFavoriteError('Could not update saved guides. Please try again.') }
    finally { setFavoriteBusy(null) }
  }
  const hasFilters = Boolean(params.get('search') || keys.some(key => key !== 'sort' && params.has(key)))
  const filters = (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-3">
        <h2 className="text-sm font-bold text-forest">Filter guides</h2>
        {hasFilters && <button type="button" className="text-xs font-semibold text-forest underline underline-offset-2" onClick={() => { setSearchDraft(''); setParams(new URLSearchParams(params.get('sort') ? { sort: params.get('sort')! } : {})) }}>Clear all</button>}
      </div>
      <label className="field-label">Destination
        <input className="field-input" value={params.get('destination') || ''} maxLength={100} onChange={e => update('destination', e.target.value)} placeholder="Place or destination" />
      </label>
      <label className="field-label">Activity
        <input className="field-input" value={params.get('activity') || ''} maxLength={100} onChange={e => update('activity', e.target.value)} placeholder="e.g. trekking" />
      </label>
      <details open={undefined} className="group border-t border-green-950/10 pt-3"><summary className="cursor-pointer text-[13px] font-bold text-forest">Tour options</summary><div className="mt-3 space-y-3"><label className="field-label">Tour type
        <select className="field-input" value={params.get('tour_type') || ''} onChange={e => update('tour_type', e.target.value)}>
          <option value="">Any tour type</option><option value="exclusive">Exclusive</option><option value="joiners">Joiners</option>
        </select>
      </label>
      <label className="field-label">Transportation
        <select className="field-input" value={params.get('transportation') || ''} onChange={e => update('transportation', e.target.value)}>
          <option value="">Any transportation</option>{Object.entries(transportLabels).map(([value, label]) => <option key={value} value={value}>{label}</option>)}
        </select>
      </label>
      </div></details>
      <details className="group border-t border-green-950/10 pt-3" open={Boolean(params.get('min_price') || params.get('max_price') || params.get('min_rating') || params.get('departure_date')) || undefined}><summary className="cursor-pointer text-[13px] font-bold text-forest">Price, ratings & availability</summary><div className="mt-3 space-y-3"><fieldset className="space-y-2"><legend className="text-[13px] font-semibold text-slate-800">Published starting price (₱)</legend>
        <div className="grid grid-cols-2 gap-2">
          <label className="text-xs text-slate-700">Minimum<input aria-invalid={Boolean(priceErrors.min)} aria-describedby={priceErrors.min ? 'minimum-price-error' : undefined} type="number" min="0" max="10000000" className="field-input" value={params.get('min_price') || ''} onChange={e => update('min_price', e.target.value)} />{priceErrors.min && <span id="minimum-price-error" role="alert" className="mt-1 block text-xs font-semibold text-red-800">{priceErrors.min}</span>}</label>
          <label className="text-xs text-slate-700">Maximum<input aria-invalid={Boolean(priceErrors.max)} aria-describedby={priceErrors.max ? 'maximum-price-error' : undefined} type="number" min="0" max="10000000" className="field-input" value={params.get('max_price') || ''} onChange={e => update('max_price', e.target.value)} />{priceErrors.max && <span id="maximum-price-error" role="alert" className="mt-1 block text-xs font-semibold text-red-800">{priceErrors.max}</span>}</label>
        </div>
      </fieldset>
      <label className="field-label">Client rating
        <select className="field-input" value={params.get('min_rating') || ''} onChange={e => update('min_rating', e.target.value)}>
          <option value="">Any rating</option>{[5, 4, 3, 2, 1].map(value => <option key={value} value={value}>{value}+ stars</option>)}
        </select>
      </label>
      <label className="field-label">Open departure date
        <input type="date" className="field-input" min={new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Manila', year: 'numeric', month: '2-digit', day: '2-digit' }).format(new Date())} value={params.get('departure_date') || ''} onChange={e => update('departure_date', e.target.value)} />
      </label>
      </div></details>
    </div>
  )

  return (
    <div className={`guide-marketplace ${workspace ? 'text-slate-900' : 'min-h-screen bg-paper text-slate-900'}`}>
      {!workspace && <PublicHeader />}
      <main id="guide-marketplace" className={workspace ? 'space-y-4' : 'site-container py-6 sm:py-8'}>
        <Breadcrumbs items={workspace ? [{ label: 'Dashboard', to: TOURIST_PATHS.dashboard }, { label: 'Find Guides' }] : [{ label: 'Home', to: '/' }, { label: 'Find Guides' }]} />
        <div className="mt-3 flex flex-wrap items-end justify-between gap-3">
          <div><h1 className="font-sans text-2xl font-extrabold tracking-tight text-forest sm:text-[28px]">Find Local Guides</h1><p className="mt-1 max-w-2xl text-sm leading-6 text-slate-700">Discover independent guides approved for ImpaExplore participation in Impasug-ong.</p></div>
          {workspace && <Link to={TOURIST_PATHS.tours} className="btn-secondary btn-sm">Explore guided tours</Link>}
        </div>
        <div className="mt-5 flex flex-col gap-3 sm:flex-row sm:items-end">
          <label className="field-label flex-1">Search guides and specialties
            <input type="search" className="field-input" value={searchDraft} onChange={e => setSearchDraft(e.target.value)} maxLength={100} placeholder="Guide name or specialty" />
          </label>
          <label className="field-label sm:w-48">Sort by
            <select className="field-input" value={params.get('sort') || 'name'} onChange={e => update('sort', e.target.value)}>
              <option value="name">Name</option><option value="price_asc">Price: low to high</option><option value="price_desc">Price: high to low</option><option value="rating">Client rating</option><option value="tours">Published tours</option>
            </select>
          </label>
          <button ref={drawerTrigger} type="button" className="btn-secondary lg:hidden" aria-expanded={drawerOpen} aria-controls="mobile-guide-filters" onClick={() => setDrawerOpen(!drawerOpen)}>{drawerOpen ? 'Close filters' : 'Filters'}</button>
          <button type="button" className="btn-secondary btn-sm hidden lg:inline-flex" aria-expanded={filtersOpen} aria-controls="desktop-guide-filters" onClick={() => setFiltersOpen(value => !value)}>{filtersOpen ? 'Hide filters' : 'Show filters'}</button>
        </div>
        {drawerOpen && <div className="fixed inset-0 z-50 lg:hidden">
          <button type="button" aria-label="Close filters" className="absolute inset-0 bg-slate-950/50" onClick={() => setDrawerOpen(false)} />
          <aside ref={drawerPanel} id="mobile-guide-filters" role="dialog" aria-modal="true" aria-label="Guide filters" className="absolute inset-y-0 right-0 w-[min(22rem,90vw)] overflow-y-auto bg-paper p-5 shadow-2xl">
            <button ref={drawerClose} type="button" className="btn-secondary btn-sm mb-5 w-full" onClick={() => { setDrawerOpen(false); drawerTrigger.current?.focus() }}>Show results</button>
            {filters}
          </aside>
        </div>}
        <div className={`mt-5 grid items-start gap-4 ${filtersOpen ? 'lg:grid-cols-[minmax(15rem,15.5rem)_minmax(0,1fr)]' : ''}`}>
          {filtersOpen && <aside id="desktop-guide-filters" aria-label="Guide filters" className="surface-card hidden p-4 lg:block">{filters}</aside>}
          <section aria-label="Guide results" aria-live="polite" className="min-w-0">
            <div className="mb-3 flex justify-end gap-1" role="group" aria-label="Guide results view"><button type="button" aria-pressed={view === 'grid'} onClick={() => setView('grid')} className={`btn-secondary btn-sm ${view === 'grid' ? 'bg-forest-soft' : ''}`}>Grid</button><button type="button" aria-pressed={view === 'list'} onClick={() => setView('list')} className={`btn-secondary btn-sm ${view === 'list' ? 'bg-forest-soft' : ''}`}>List</button></div>
            {favoriteError && <p role="alert" className="mb-3 text-sm font-semibold text-red-800">{favoriteError}</p>}
            <p className="mb-4 text-sm font-semibold text-slate-700 tabular-nums">{status === 'ready' && result ? `${result.total} ${result.total === 1 ? 'guide' : 'guides'} found` : status === 'loading' ? 'Searching guides…' : status === 'validation_error' ? 'Fix the highlighted filters to search' : status === 'rate_limited' ? 'Too many searches' : 'Guide results unavailable'}</p>
            {status === 'loading' && <SkeletonGrid count={6} />}
            {status === 'validation_error' && !Object.keys(priceErrors).length && <EmptyState title="Some filters need attention" description="Check the filter values and try again." />}
            {status === 'network_error' && <EmptyState title="Could not reach the guide marketplace" description="Check your connection and try again." actionLabel="Retry" actionTo={`${workspace ? TOURIST_PATHS.guides : '/guides'}?${queryString}`} />}
            {status === 'server_error' && <EmptyState title="The guide marketplace is temporarily unavailable" description="Please try reloading this page in a moment." actionLabel="Retry" actionTo={`${workspace ? TOURIST_PATHS.guides : '/guides'}?${queryString}`} />}
            {status === 'rate_limited' && <EmptyState title="Search limit reached" description="Please wait a moment before trying again." />}
            {status === 'ready' && result?.data.length === 0 && <EmptyState title={hasFilters ? 'No guides match these filters' : 'No published guides yet'} description={hasFilters ? 'Clear a filter or try another search.' : 'Approved guide profiles will appear here when published.'} />}
            {status === 'ready' && !!result?.data.length && <>
              <div className={view === 'list' ? 'grid gap-4' : 'grid gap-4 sm:grid-cols-2 xl:grid-cols-3 min-[2200px]:grid-cols-4'}>
                {result.data.map(guide => {
                  const image = imageUrl(guide.cover_image) || imageUrl(guide.image_url) || imageUrl(guide.photo_url)
                  const message = messengerUrl(guide.messenger_url)
                  return <article key={guide.slug} className={`interactive-card min-w-0 overflow-hidden ${view === 'list' ? 'flex flex-col sm:flex-row' : 'flex flex-col'}`}>
                    <div className={`aspect-[16/10] bg-forest-soft ${view === 'list' ? 'sm:w-52 sm:shrink-0 sm:aspect-auto' : ''}`}>{image ? <img src={image} alt={guide.cover_image ? guide.cover_alt || `${guide.name} profile` : guide.photo_alt || `${guide.name} profile`} loading="lazy" className="h-full w-full object-cover" /> : <div className="flex h-full items-center justify-center text-forest/50"><MountainIcon className="h-12 w-12" /></div>}</div>
                    <div className="flex flex-1 flex-col p-4">
                      <div className="flex items-start justify-between gap-2"><h2 className="text-base font-bold leading-snug text-forest">{guide.name}</h2>{workspace && <button type="button" disabled={favoriteBusy === guide.slug} aria-label={`${saved.includes(guide.slug) ? 'Remove' : 'Save'} ${guide.name} ${saved.includes(guide.slug) ? 'from' : 'to'} favorites`} aria-pressed={saved.includes(guide.slug)} className="min-h-11 rounded-lg px-2 text-xs font-bold text-forest hover:bg-forest-soft focus-visible:outline-2 focus-visible:outline-forest" onClick={() => void changeFavorite(guide)}>{favoriteBusy === guide.slug ? 'Saving…' : saved.includes(guide.slug) ? 'Saved' : 'Save'}</button>}</div>
                      {!!terms(guide.specialties).length && <div className="mt-2 flex flex-wrap gap-1">{terms(guide.specialties).slice(0, 3).map(specialty => <span key={specialty} className="rounded-md bg-forest-soft px-2 py-1 text-xs font-medium text-forest">{specialty}</span>)}</div>}
                      {!!terms(guide.destinations).length && <p className="mt-2 line-clamp-1 text-xs font-semibold text-slate-600">Destinations: {terms(guide.destinations).join(', ')}</p>}
                      <div className="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-xs font-semibold text-slate-700 tabular-nums">
                        {guide.review_count ? <span>{guide.average_rating?.toFixed(1)} / 5 · {guide.review_count} {guide.review_count === 1 ? 'review' : 'reviews'}</span> : <span>No client reviews yet</span>}
                        <span>{guide.published_tour_count || 0} published {guide.published_tour_count === 1 ? 'tour' : 'tours'}</span>
                      </div>
                      {guide.starting_price_cents != null && <p className="mt-2 text-sm font-bold text-forest tabular-nums">From {money.format(guide.starting_price_cents / 100)}</p>}
                      <div className="mt-auto flex flex-wrap gap-2 pt-3">
                        <Link to={`${workspace ? TOURIST_PATHS.guides : '/guides'}/${encodeURIComponent(guide.slug)}`} className="btn-primary btn-sm flex-1">View profile</Link>
                        {message && <a href={message} target="_blank" rel="noopener noreferrer" className="btn-secondary btn-sm flex-1 text-center">Message on Messenger</a>}
                      </div>
                    </div>
                  </article>
                })}
              </div>
              <nav aria-label="Guide result pages" className="mt-7 flex items-center justify-between gap-4">
                <button type="button" className="btn-secondary btn-sm" disabled={page <= 1} onClick={() => changePage(page - 1)}>Previous</button>
                <span className="text-sm font-semibold text-slate-700 tabular-nums">Page {page} of {Math.max(1, Math.ceil(result.total / 12))}</span>
                <button type="button" className="btn-secondary btn-sm" disabled={!result.has_more || page >= 100} onClick={() => changePage(page + 1)}>Next</button>
              </nav>
            </>}
          </section>
        </div>
      </main>
    </div>
  )
}
