export type FavoriteItem = {
  kind: 'destinations' | 'tours' | 'guides'
  slug: string
  title: string
  summary: string
}

const STORAGE_KEY = 'impaexplore:favorites:v1'

export function readFavorites(): FavoriteItem[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return []
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    return parsed
      .map(item => {
        if (!item || typeof item !== 'object') return null
        const normalizedKind = item.kind === 'experiences' ? 'tours' : item.kind
        if (!['destinations', 'tours', 'guides'].includes(normalizedKind)) return null
        if (typeof item.slug !== 'string' || typeof item.title !== 'string' || typeof item.summary !== 'string') return null
        return { kind: normalizedKind as FavoriteItem['kind'], slug: item.slug, title: item.title, summary: item.summary }
      })
      .filter((item): item is FavoriteItem => item !== null)
  } catch {
    return []
  }
}

export function isFavorite(kind: FavoriteItem['kind'], slug: string): boolean {
  return readFavorites().some(item => item.kind === kind && item.slug === slug)
}

export function toggleFavorite(entry: FavoriteItem): FavoriteItem[] {
  const current = readFavorites()
  const exists = current.some(item => item.kind === entry.kind && item.slug === entry.slug)
  const next = exists
    ? current.filter(item => !(item.kind === entry.kind && item.slug === entry.slug))
    : [entry, ...current].slice(0, 50)
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(next))
  } catch {
    // Ignore storage quota errors
  }
  return next
}
