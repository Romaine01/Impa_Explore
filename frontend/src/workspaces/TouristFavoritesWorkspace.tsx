import { useState } from 'react'
import { Link } from 'react-router-dom'
import { ArrowUpRightIcon, BookmarkIcon, EmptyState } from '../components/DesignPrimitives'
import { readFavorites, toggleFavorite, type FavoriteItem } from '../lib/favorites'

const kindLabels: Record<FavoriteItem['kind'], string> = {
  destinations: 'Destination',
  experiences: 'Experience',
  guides: 'Local Guide',
}

export default function TouristFavoritesWorkspace() {
  const [items, setItems] = useState<FavoriteItem[]>(() => readFavorites())
  const [filter, setFilter] = useState<'all' | FavoriteItem['kind']>('all')

  function remove(entry: FavoriteItem) {
    setItems(toggleFavorite(entry))
  }

  const visible = filter === 'all' ? items : items.filter(item => item.kind === filter)

  if (items.length === 0) {
    return (
      <div className="mt-8 space-y-6">
        <EmptyState
          title="No saved places or guides yet"
          description="Tap the Save button on any destination, experience, or local guide profile to keep a shortlist here on this device."
          actionLabel="Explore destinations"
          actionTo="/destinations"
        />
        <div className="flex flex-wrap justify-center gap-3">
          <Link to="/experiences" className="btn-secondary btn-sm">Browse experiences</Link>
          <Link to="/guides" className="btn-secondary btn-sm">Find local guides</Link>
        </div>
      </div>
    )
  }

  return (
    <div className="mt-8 space-y-6">
      <div className="surface-card flex flex-wrap items-center justify-between gap-3 p-4 sm:p-5">
        <p className="text-sm text-slate-700">
          <strong className="font-bold text-forest tabular-nums">{items.length}</strong> saved {items.length === 1 ? 'listing' : 'listings'} in your trip shortlist.
        </p>
        <div className="flex flex-wrap gap-2" role="group" aria-label="Filter saved items">
          {(['all', 'destinations', 'experiences', 'guides'] as const).map(kind => (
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
          actionTo={`/${filter}`}
        />
      ) : (
        <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
          {visible.map(item => (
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
                <Link to={`/${item.kind}/${encodeURIComponent(item.slug)}`} className="inline-flex items-center gap-1.5 text-sm font-bold text-forest hover:underline">
                  <span>Open {kindLabels[item.kind].toLowerCase()}</span>
                  <ArrowUpRightIcon />
                </Link>
              </div>
            </article>
          ))}
        </div>
      )}
    </div>
  )
}
