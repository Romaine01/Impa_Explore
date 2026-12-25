export const ADMIN_PATHS = {
  root: '/admin',
  login: '/admin/login',
  mfaSetup: '/admin/mfa/setup',
  mfaChallenge: '/admin/mfa/challenge',
  forgotPassword: '/admin/forgot-password',
  resetPassword: '/admin/reset-password',
  verifyEmail: '/admin/verify-email',
  dashboard: '/admin/dashboard',
  guideApplications: '/admin/guide-applications',
  guides: '/admin/guides',
  destinations: '/admin/destinations',
  reports: '/admin/reports',
  system: '/admin/system',
  users: '/admin/system/users',
  settings: '/admin/system/settings',
  unauthorized: '/admin/unauthorized',
  notFound: '/admin/not-found',
} as const

export const adminPages = [
  { id: 'dashboard', path: 'dashboard', label: 'Dashboard', title: 'Dashboard', icon: 'dashboard' },
  { id: 'guideApplications', path: 'guide-applications', label: 'Guide Applications', title: 'Guide Applications', icon: 'applications' },
  { id: 'guides', path: 'guides', label: 'Manage Guides', title: 'Manage Guides', icon: 'guides' },
  { id: 'destinations', path: 'destinations', label: 'Manage Destinations', title: 'Manage Destinations', icon: 'destinations' },
  { id: 'reports', path: 'reports', label: 'Reports', title: 'Reports', icon: 'reports' },
  { id: 'users', path: 'system/users', label: 'Users', title: 'Users', icon: 'users' },
  { id: 'settings', path: 'system/settings', label: 'System Settings', title: 'System Settings', icon: 'settings' },
] as const

export type AdminPageId = (typeof adminPages)[number]['id']
export type AdminIconName = (typeof adminPages)[number]['icon']

export const adminNavigationGroups: { label: string; pageIds: AdminPageId[] }[] = [
  { label: 'Workspace', pageIds: ['dashboard'] },
  { label: 'Marketplace', pageIds: ['guideApplications', 'guides', 'destinations', 'reports'] },
  { label: 'System Management', pageIds: ['users', 'settings'] },
]

export function adminPagePath(pageId: AdminPageId): string {
  const page = adminPages.find(item => item.id === pageId)
  if (!page) throw new Error(`Unknown Admin page: ${pageId}`)
  return `${ADMIN_PATHS.root}/${page.path}`
}

export function adminPageForPath(pathname: string) {
  return adminPages.find(page => adminPagePath(page.id) === pathname)
}
