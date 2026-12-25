import type { Role } from './auth'
import { ADMIN_PATHS, adminPages } from './adminRoutes'

type WorkspaceRole = Exclude<Role, 'admin'>

export const TOURIST_PATHS = {
  dashboard: '/tourist/dashboard',
  bookings: '/tourist/bookings',
  experiences: '/tourist/experiences',
  createExperience: '/tourist/experiences/create',
  tours: '/tourist/tours',
  guides: '/tourist/guides',
  favorites: '/tourist/favorites',
  reviews: '/tourist/reviews',
  settings: '/tourist/settings',
  applyAsGuide: '/apply-as-guide',
} as const

export const workspaceNavigation: Record<WorkspaceRole, { label: string; path: string }[]> = {
  tourist: [
    { label: 'Dashboard', path: 'dashboard' },
    { label: 'My Bookings', path: 'bookings' },
    { label: 'Experiences', path: 'experiences' },
    { label: 'Favorites', path: 'favorites' },
    { label: 'My Reviews', path: 'reviews' },
    { label: 'Account Settings', path: 'settings' },
  ],
  guide: [
    { label: 'Dashboard', path: 'dashboard' },
    { label: 'Bookings', path: 'bookings' },
    { label: 'My Profile', path: 'profile' },
  ],
}

export function safeReturnPath(next: string | null, role: Role): string | null {
  if (!next || next.startsWith('//') || /[\\\r\n#]/.test(next)) return null
  const path = next.split(/[?#]/, 1)[0]
  if (role === 'admin') {
    if (path === ADMIN_PATHS.root) return `${ADMIN_PATHS.dashboard}${next.slice(path.length)}`
    if (path === ADMIN_PATHS.system) return `${ADMIN_PATHS.users}${next.slice(path.length)}`
    return adminPages.some(page => path === `${ADMIN_PATHS.root}/${page.path}`) ? next : null
  }
  if (role === 'tourist') {
    if (path === TOURIST_PATHS.guides) return next
    if (/^\/tourist\/guides\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(path)) return next
    if (path === TOURIST_PATHS.applyAsGuide) return next
    if (new RegExp(`^${TOURIST_PATHS.tours}(?:/[a-z0-9]+(?:-[a-z0-9]+)*(?:/book)?)?$`).test(path)) return next
    if (path === '/experiences') return `/tourist/experiences${next.slice(path.length)}`
    if (
      path === '/tourist/experiences/create'
      || /^\/tourist\/experiences\/[a-zA-Z0-9-]{1,64}$/.test(path)
    ) {
      return next
    }
    if (/^\/book\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(path)) {
      if (!next.includes('?')) return next
      const query = new URLSearchParams(next.slice(next.indexOf('?') + 1))
      const guide = query.getAll('guide')
      return [...query.keys()].every(key => key === 'guide') && guide.length === 1 && /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(guide[0]) ? next : null
    }
  }
  if (!next.startsWith(`/${role}/`)) return null
  return workspaceNavigation[role].some(item => path === `/${role}/${item.path}`) ? next : null
}
