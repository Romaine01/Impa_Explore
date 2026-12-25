import { authRequest } from './auth'

export type SavedGuide = { slug: string; name: string; summary?: string; biography?: string }

export async function listGuideFavorites(): Promise<SavedGuide[]> {
  const response = await fetch('/api/v1/tourist/guide-favorites', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
  if (!response.ok) throw new Error('Could not load saved guides.')
  const result = await response.json() as { data: SavedGuide[] }
  return result.data
}

export async function saveGuideFavorite(slug: string): Promise<void> {
  await authRequest(`/api/v1/tourist/guide-favorites/${encodeURIComponent(slug)}`)
}

export async function removeGuideFavorite(slug: string): Promise<void> {
  await authRequest(`/api/v1/tourist/guide-favorites/${encodeURIComponent(slug)}`, {}, 'DELETE')
}
