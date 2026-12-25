import { describe, expect, it } from 'vitest'
import { ADMIN_PATHS, adminNavigationGroups, adminPagePath, adminPages } from './adminRoutes'

describe('Admin route configuration', () => {
  it('keeps implemented Admin pages under the Admin prefix', () => {
    const paths = adminPages.map(page => adminPagePath(page.id))

    expect(paths).toEqual([
      ADMIN_PATHS.dashboard,
      ADMIN_PATHS.guideApplications,
      ADMIN_PATHS.guides,
      ADMIN_PATHS.destinations,
      ADMIN_PATHS.reports,
      ADMIN_PATHS.users,
      ADMIN_PATHS.settings,
    ])
    expect(paths.every(path => path.startsWith('/admin/'))).toBe(true)
    expect(new Set(paths).size).toBe(paths.length)
  })

  it('does not expose tourist-authored Experiences, Administrator, Roles, Logs, or Booking Oversight pages', () => {
    const pageIds = adminPages.map(page => page.id) as string[]
    const navigationLabels = adminNavigationGroups.flatMap(group => group.pageIds) as string[]

    expect(pageIds).not.toContain('experiences')
    expect(navigationLabels).not.toContain('experiences')
    expect(pageIds).not.toContain('administrators')
    expect(pageIds).not.toContain('roles')
    expect(pageIds).not.toContain('logs')
    expect(navigationLabels).not.toContain('bookings')
  })
})
