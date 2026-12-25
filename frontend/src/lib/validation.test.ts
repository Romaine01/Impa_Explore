import { describe, expect, it, vi } from 'vitest'
import { MAX_IMAGE_BYTES, normalizePhilippineMobile, validateField, validateImage, validateMarketplacePriceRange } from './validation'

describe('shared form rules', () => {
  it('normalizes Philippine mobile numbers and rejects wrong prefixes', () => {
    expect(normalizePhilippineMobile('0917 123 4567')).toBe('+639171234567')
    expect(normalizePhilippineMobile('+63 917 123 4567')).toBe('+639171234567')
    expect(normalizePhilippineMobile('08171234567')).toBeNull()
  })

  it('validates auth fields and rejects malicious input', () => {
    expect(validateField('name', 'María Dela Cruz')).toBeUndefined()
    expect(validateField('name', '<script>alert(1)</script>')).toBeDefined()
    expect(validateField('email', 'visitor@example.com')).toBeUndefined()
    expect(validateField('email', 'bad\n@example.com')).toBeDefined()
    expect(validateField('password', 'StrongPassword1!')).toBeUndefined()
    expect(validateField('password', 'password')).toBeDefined()
    expect(validateField('password_confirmation', 'Mismatch', { password: 'StrongPassword1!' })).toBeDefined()
  })

  it('checks future booking, pricing, and URL fields', () => {
    expect(validateField('participants', '3')).toBeUndefined()
    expect(validateField('participants', '0')).toBeDefined()
    expect(validateField('price', '124.50')).toBeUndefined()
    expect(validateField('price', '-1')).toBeDefined()
    expect(validateField('booking_date', '2024-02-30')).toBeDefined()
    expect(validateField('url', 'javascript:alert(1)')).toBeDefined()
    expect(validateField('special_requests', 'Hello\0world')).toBeDefined()
  })

  it('validates marketplace price ranges without accepting negative or nonnumeric values', () => {
    expect(validateMarketplacePriceRange('100', '500')).toEqual({})
    expect(validateMarketplacePriceRange('500', '500')).toEqual({})
    expect(validateMarketplacePriceRange('500', '100')).toEqual({ max: 'Maximum price must be greater than or equal to the minimum price.' })
    expect(validateMarketplacePriceRange('-1', '')).toEqual({ min: 'Enter a whole number from 0 to ₱10,000,000.' })
    expect(validateMarketplacePriceRange('1.5', 'abc')).toEqual({ min: 'Enter a whole number from 0 to ₱10,000,000.', max: 'Enter a whole number from 0 to ₱10,000,000.' })
    expect(validateMarketplacePriceRange('', '')).toEqual({})
  })

  it('matches booking request limits and rejects an exclusive tour today', () => {
    const today = new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Manila' }).format(new Date())
    expect(validateField('booking_date', today, { kind: 'exclusive' })).toBeDefined()
    expect(validateField('special_requests', 'x'.repeat(501), { kind: 'booking' })).toBeDefined()
    expect(validateField('special_requests', 'x'.repeat(500), { kind: 'booking' })).toBeUndefined()
  })

  it('checks image bytes and the five megabyte limit', async () => {
    const png = new File([new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])], 'image.png')
    expect(await validateImage(png)).toBeUndefined()
    expect(await validateImage(new File(['<svg onload="alert(1)"/>'], 'photo.png'))).toBeDefined()
    expect(await validateImage(new File(['GIF89a'], 'photo.gif', { type: 'image/gif' }))).toContain('JPEG, PNG, or WebP')
    expect(await validateImage(new File([new Uint8Array(MAX_IMAGE_BYTES + 1)], 'large.png'))).toContain('5 MB')
  })

  it('rejects image data the browser cannot decode', async () => {
    vi.stubGlobal('window', {})
    vi.stubGlobal('createImageBitmap', vi.fn().mockRejectedValue(new Error('decode failed')))
    try {
      const png = new File([new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])], 'broken.png')
      expect(await validateImage(png)).toContain('not a readable image')
    } finally {
      vi.unstubAllGlobals()
    }
  })
})
