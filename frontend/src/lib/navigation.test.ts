import { describe, expect, it } from 'vitest'
import { safeReturnPath, workspaceNavigation } from './navigation'

describe('workspace navigation', () => {
  it('keeps the guide sidebar to exactly three pages', () => {
    expect(workspaceNavigation.guide.map(item => item.path)).toEqual(['dashboard', 'bookings', 'profile'])
  })

  it('returns only an existing page in the authenticated role', () => {
    expect(safeReturnPath('/tourist/bookings?tab=upcoming', 'tourist')).toBe('/tourist/bookings?tab=upcoming')
    expect(safeReturnPath('/admin/dashboard', 'tourist')).toBeNull()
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
