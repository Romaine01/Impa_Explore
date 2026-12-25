import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { ArrowUpRightIcon, BookmarkIcon, EmptyState } from '../../components/shared/DesignPrimitives'
import { readFavorites, toggleFavorite, type FavoriteItem } from '../../lib/favorites'
import { TOURIST_PATHS } from '../../lib/navigation'
import { listGuideFavorites, removeGuideFavorite } from '../../lib/guideFavorites'

const kindLabels: Record<FavoriteItem['kind'], string> = {
  destinations: 'Destination',
  tours: 'Guided Tour',
  guides: 'Local Guide',
}

export default function TouristFavoritesWorkspace() {
  const [items, setItems] = useState<FavoriteItem[]>(() => readFavorites().filter(item => item.kind !== 'guides'))
  const [filter, setFilter] = useState<'all' | FavoriteItem['kind']>('all')
  const [error, setError] = useState('')

  useEffect(() => {
    listGuideFavorites().then(guides => setItems(current => [
      ...guides.map(guide => ({ kind: 'guides' as const, slug: guide.slug, title: guide.name, summary: guide.summary || guide.biography || '' })),
      ...current.filter(item => item.kind !== 'guides'),
    ])).catch(() => setError('Saved guides could not be loaded.'))
  }, [])

  async function remove(entry: FavoriteItem) {
    if (entry.kind === 'guides') {
      try { await removeGuideFavorite(entry.slug); setItems(current => current.filter(item => !(item.kind === 'guides' && item.slug === entry.slug))) }
      catch { setError('Could not remove this guide. Please try again.') }
    } else setItems(toggleFavorite(entry).filter(item => item.kind !== 'guides'))
  }

  const visible = filter === 'all' ? items : items.filter(item => item.kind === filter)

  if (items.length === 0) {
    return (
      <div className="mt-8 space-y-6">
        {error && <p role="alert" className="text-sm font-semibold text-red-800">{error}</p>}
        <EmptyState
          title="No saved places or guides yet"
          description="Save destinations, guided tours, and local guides to keep them close while planning."
          actionLabel="Explore destinations"
          actionTo="/destinations"
        />
        <div className="flex flex-wrap justify-center gap-3">
          <Link to={TOURIST_PATHS.tours} className="btn-secondary btn-sm">Browse guided tours</Link>
          <Link to={TOURIST_PATHS.experiences} className="btn-secondary btn-sm">Tourist experiences</Link>
          <Link to={TOURIST_PATHS.guides} className="btn-secondary btn-sm">Find local guides</Link>
        </div>
      </div>
    )
  }

  return (
    <div className="mt-8 space-y-6">
      {error && <p role="alert" className="text-sm font-semibold text-red-800">{error}</p>}
      <div className="surface-card flex flex-wrap items-center justify-between gap-3 p-4 sm:p-5">
        <p className="text-sm text-slate-700">
          <strong className="font-bold text-forest tabular-nums">{items.length}</strong> saved {items.length === 1 ? 'listing' : 'listings'} in your trip shortlist.
        </p>
        <div className="flex flex-wrap gap-2" role="group" aria-label="Filter saved items">
          {(['all', 'destinations', 'tours', 'guides'] as const).map(kind => (
            <button
              key={kind}
              type="button"
              onClick={() => setFilter(kind)}
              className={`min-h-11 rounded-xl px-3.5 py-2 text-xs font-bold capitalize sm:text-sm ${
                filter === kind ? 'bg-forest text-white' : 'border border-green-950/15 bg-white text-slate-700 hover:bg-forest-soft'
              }`}
            >
              {kind === 'all' ? 'All' : kind}
            </button>
          ))}
        </div>
      </div>

      {visible.length === 0 ? (
        <EmptyState
          title={`No saved ${filter}`}
          description="You do not have any saved items in this category yet."
          actionLabel={`Browse ${filter}`}
          actionTo={filter === 'tours' ? TOURIST_PATHS.tours : filter === 'guides' ? TOURIST_PATHS.guides : `/${filter}`}
        />
      ) : (
        <div className="listing-card-grid">
          {visible.map(item => {
            const destination = item.kind === 'tours' ? `${TOURIST_PATHS.tours}/${encodeURIComponent(item.slug)}` : `/${item.kind}/${encodeURIComponent(item.slug)}`
            return (
              <article key={`${item.kind}-${item.slug}`} className="interactive-card flex flex-col justify-between p-5">
                <div>
                  <div className="flex items-start justify-between gap-3">
                    <span className="rounded-full bg-forest-soft px-3 py-1 text-xs font-bold text-forest">
                      {kindLabels[item.kind]}
                    </span>
                    <button
                      type="button"
                      onClick={() => remove(item)}
                      aria-label={`Remove ${item.title} from favorites`}
                      className="icon-btn"
                    >
                      <BookmarkIcon filled className="h-4 w-4" />
                    </button>
                  </div>
                  <h2 className="mt-4 text-lg font-bold text-forest">{item.title}</h2>
                  <p className="mt-2 line-clamp-3 text-sm leading-relaxed text-slate-700">{item.summary}</p>
                </div>
                <div className="mt-5 border-t border-slate-100 pt-4">
                  <Link to={destination} className="inline-flex items-center gap-1.5 text-sm font-bold text-forest hover:underline">
                    <span>Open {kindLabels[item.kind].toLowerCase()}</span>
                    <ArrowUpRightIcon />
                  </Link>
                </div>
              </article>
            )
          })}
        </div>
      )}
    </div>
  )
}
