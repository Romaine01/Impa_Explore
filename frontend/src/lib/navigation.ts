import type { Role } from './auth'

export const workspaceNavigation: Record<Role, { label: string; path: string }[]> = {
  tourist: [
    { label: 'Dashboard', path: 'dashboard' }, { label: 'My Bookings', path: 'bookings' },
    { label: 'Favorites', path: 'favorites' }, { label: 'My Reviews', path: 'reviews' },
    { label: 'Account Settings', path: 'settings' },
  ],
  guide: [
    { label: 'Dashboard', path: 'dashboard' }, { label: 'Bookings', path: 'bookings' },
    { label: 'My Profile', path: 'profile' },
  ],
  admin: [
    { label: 'Dashboard', path: 'dashboard' }, { label: 'Guide Applications', path: 'applications' },
    { label: 'Manage Guides', path: 'guides' }, { label: 'Manage Destinations', path: 'destinations' },
    { label: 'Manage Experiences', path: 'experiences' }, { label: 'Reports', path: 'reports' },
    { label: 'Users', path: 'users' }, { label: 'System Settings', path: 'settings' },
  ],
}

export function safeReturnPath(next: string | null, role: Role): string | null {
  if (!next || next.startsWith('//') || /[\\\r\n#]/.test(next)) return null
  const path = next.split(/[?#]/, 1)[0]
  if (role === 'tourist' && /^\/book\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(path)) {
    if (!next.includes('?')) return next
    const query = new URLSearchParams(next.slice(next.indexOf('?') + 1))
    const guide = query.getAll('guide')
    return [...query.keys()].every(key => key === 'guide') && guide.length === 1 && /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(guide[0]) ? next : null
  }
  if (!next.startsWith(`/${role}/`)) return null
  return workspaceNavigation[role].some(item => path === `/${role}/${item.path}`) ? next : null
}
