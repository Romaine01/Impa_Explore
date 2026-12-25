import { describe, expect, it } from 'vitest'
import { safeReturnPath, TOURIST_PATHS, workspaceNavigation } from './navigation'

describe('workspace navigation', () => {
  it('keeps the guide sidebar to exactly three pages and adds Tourist Experiences', () => {
    expect(workspaceNavigation.guide.map(item => item.path)).toEqual(['dashboard', 'bookings', 'profile'])
    expect(workspaceNavigation.tourist.map(item => item.path)).toEqual([
      'dashboard',
      'bookings',
      'experiences',
      'favorites',
      'reviews',
      'settings',
    ])
  })

  it('returns only an existing page in the authenticated role and maps /experiences for tourists', () => {
    expect(safeReturnPath('/tourist/bookings?tab=upcoming', 'tourist')).toBe('/tourist/bookings?tab=upcoming')
    expect(safeReturnPath('/tourist/experiences', 'tourist')).toBe('/tourist/experiences')
    expect(safeReturnPath('/tourist/experiences/create', 'tourist')).toBe('/tourist/experiences/create')
    expect(safeReturnPath('/tourist/experiences/67a1b2c3d4e5f60123456789', 'tourist')).toBe('/tourist/experiences/67a1b2c3d4e5f60123456789')
    expect(safeReturnPath(TOURIST_PATHS.tours, 'tourist')).toBe(TOURIST_PATHS.tours)
    expect(safeReturnPath(TOURIST_PATHS.guides, 'tourist')).toBe(TOURIST_PATHS.guides)
    expect(safeReturnPath(TOURIST_PATHS.guides, 'guide')).toBeNull()
    expect(safeReturnPath(`${TOURIST_PATHS.tours}/sunrise-ridge-trek`, 'tourist')).toBe(`${TOURIST_PATHS.tours}/sunrise-ridge-trek`)
    expect(safeReturnPath(`${TOURIST_PATHS.tours}/sunrise-ridge-trek/book?guide=local-guide`, 'tourist')).toBe(`${TOURIST_PATHS.tours}/sunrise-ridge-trek/book?guide=local-guide`)
    expect(safeReturnPath(TOURIST_PATHS.applyAsGuide, 'tourist')).toBe(TOURIST_PATHS.applyAsGuide)
    expect(safeReturnPath(TOURIST_PATHS.tours, 'guide')).toBeNull()
    expect(safeReturnPath(TOURIST_PATHS.applyAsGuide, 'admin')).toBeNull()
    expect(safeReturnPath('/experiences', 'tourist')).toBe('/tourist/experiences')
    expect(safeReturnPath('/experiences', 'guide')).toBeNull()
    expect(safeReturnPath('/experiences', 'admin')).toBeNull()
    expect(safeReturnPath('/admin/experiences', 'admin')).toBeNull()
    expect(safeReturnPath('/admin/dashboard', 'tourist')).toBeNull()
    expect(safeReturnPath('/admin/dashboard', 'admin')).toBe('/admin/dashboard')
    expect(safeReturnPath('/admin/system/users', 'admin')).toBe('/admin/system/users')
    expect(safeReturnPath('/admin', 'admin')).toBe('/admin/dashboard')
    expect(safeReturnPath('/admin/system', 'admin')).toBe('/admin/system/users')
    expect(safeReturnPath('/admin/login', 'admin')).toBeNull()
    expect(safeReturnPath('/admin/system/roles', 'admin')).toBeNull()
    expect(safeReturnPath('/tourist/dashboard', 'admin')).toBeNull()
    expect(safeReturnPath('//evil.example/admin/dashboard', 'admin')).toBeNull()
    expect(safeReturnPath('//evil.example/tourist/bookings', 'tourist')).toBeNull()
    expect(safeReturnPath('/tourist/not-a-page', 'tourist')).toBeNull()
    expect(safeReturnPath('/tourist/bookings\\evil', 'tourist')).toBeNull()
  })

  it('returns tourists to the selected booking after login', () => {
    expect(safeReturnPath('/book/cedar-trail?guide=local-guide', 'tourist')).toBe('/book/cedar-trail?guide=local-guide')
    expect(safeReturnPath('/book/cedar-trail', 'guide')).toBeNull()
    expect(safeReturnPath('/book/cedar-trail', 'admin')).toBeNull()
  })

  it('rejects unsafe or unrelated booking return paths', () => {
    for (const path of ['//evil.example/book/cedar-trail', '/book/../admin/dashboard', '/book/cedar-trail/extra', '/book/cedar-trail\\evil', '/book/cedar-trail?next=https://evil.example', '/book/%2F%2Fevil.example']) {
      expect(safeReturnPath(path, 'tourist')).toBeNull()
    }
  })
})
