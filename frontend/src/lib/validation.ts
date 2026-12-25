export const MAX_IMAGE_BYTES = 5 * 1024 * 1024

export type MarketplacePriceErrors = { min?: string; max?: string }

export function validateMarketplacePriceRange(minimum: string, maximum: string): MarketplacePriceErrors {
  const errors: MarketplacePriceErrors = {}
  const validPrice = (value: string) => /^(?:0|[1-9]\d{0,6})$/.test(value) && Number(value) <= 10_000_000

  if (minimum && !validPrice(minimum)) errors.min = 'Enter a whole number from 0 to ₱10,000,000.'
  if (maximum && !validPrice(maximum)) errors.max = 'Enter a whole number from 0 to ₱10,000,000.'
  if (!errors.min && !errors.max && minimum && maximum && Number(maximum) < Number(minimum)) {
    errors.max = 'Maximum price must be greater than or equal to the minimum price.'
  }
  return errors
}

export function normalizePhilippineMobile(value: string): string | null {
  const compact = value.replace(/[ ()-]/g, '')
  const national = compact.startsWith('+63') ? compact.slice(3)
    : compact.startsWith('63') ? compact.slice(2)
      : compact.startsWith('0') ? compact.slice(1) : compact
  return /^9\d{9}$/.test(national) ? `+63${national}` : null
}

export function validateField(field: string, value: string, context: Record<string, string> = {}): string | undefined {
  switch (field) {
    case 'name':
      if (Array.from(value.trim()).length < 2 || Array.from(value.trim()).length > 100) return 'Enter a name between 2 and 100 characters.'
      if (!/^[\p{L}][\p{L} .'-]*$/u.test(value.trim())) return 'Use letters and ordinary name punctuation only.'
      return undefined
    case 'email':
      if (value.length > 255 || !/^[^\s@\x00-\x1f]+@[^\s@\x00-\x1f]+\.[^\s@\x00-\x1f]+$/.test(value.trim())) return 'Enter a valid email address.'
      return undefined
    case 'mobile':
      return normalizePhilippineMobile(value) ? undefined : 'Enter a Philippine mobile number, such as 09171234567.'
    case 'password':
      if (context.kind === 'login') return value ? undefined : 'Enter your password.'
      return value.length >= 12 && value.length <= 128 && /[a-z]/.test(value) && /[A-Z]/.test(value) && /\d/.test(value) && /[^A-Za-z0-9]/.test(value)
        ? undefined : 'Use 12–128 characters with upper and lower case letters, a number, and a symbol.'
    case 'password_confirmation':
      return value === context.password && value.length > 0 ? undefined : 'Passwords must match.'
    case 'address':
      return Array.from(value.trim()).length >= 5 && Array.from(value.trim()).length <= 255 && !/[\x00-\x1f]/.test(value) ? undefined : 'Enter an address between 5 and 255 characters.'
    case 'url': {
      try { const parsed = new URL(value); return parsed.protocol === 'https:' && parsed.hostname && !parsed.username && !parsed.password ? undefined : 'Enter a valid HTTPS URL.' }
      catch { return 'Enter a valid HTTPS URL.' }
    }
    case 'booking_date': {
      if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return 'Choose a valid date.'
      const date = new Date(`${value}T00:00:00Z`)
      if (Number.isNaN(date.valueOf()) || date.toISOString().slice(0, 10) !== value) return 'Choose a valid date.'
      const parts = new Intl.DateTimeFormat('en-US', { timeZone: 'Asia/Manila', year: 'numeric', month: '2-digit', day: '2-digit' }).formatToParts(new Date())
      const part = (type: string) => parts.find(item => item.type === type)?.value || ''
      const today = `${part('year')}-${part('month')}-${part('day')}`
      if (context.kind === 'exclusive' && value <= today) return 'Choose a date after today for an exclusive tour.'
      if (value < today) return 'Choose today or a future date.'
      return undefined
    }
    case 'participants':
      return /^\d+$/.test(value) && Number(value) >= 1 && Number(value) <= 100 ? undefined : 'Enter 1 to 100 participants.'
    case 'price':
      return /^(?:0|[1-9]\d{0,6})(?:\.\d{1,2})?$/.test(value) ? undefined : 'Enter a nonnegative price with up to two decimal places.'
    case 'special_requests':
      if (context.kind === 'booking') return value.length <= 500 && !/[\x00-\x08\x0b\x0c\x0e-\x1f]/.test(value) ? undefined : 'Keep requests under 500 characters and remove control characters.'
      return value.length <= 1000 && !/[\x00-\x08\x0b\x0c\x0e-\x1f]/.test(value) ? undefined : 'Keep requests under 1,000 characters and remove control characters.'
    default:
      return undefined
  }
}

export async function validateImage(file: File): Promise<string | undefined> {
  if (file.size > MAX_IMAGE_BYTES) return 'Each image must be 5 MB or smaller.'
  if (file.type && !['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
    return 'Upload a JPEG, PNG, or WebP image.'
  }
  const bytes = new Uint8Array(await file.slice(0, 12).arrayBuffer())
  const jpeg = bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff
  const png = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a].every((byte, index) => bytes[index] === byte)
  const webp = String.fromCharCode(...bytes.slice(0, 4)) === 'RIFF' && String.fromCharCode(...bytes.slice(8, 12)) === 'WEBP'
  if (!jpeg && !png && !webp) return 'Upload a JPEG, PNG, or WebP image.'
  if (typeof window !== 'undefined') {
    try {
      if (typeof createImageBitmap === 'function') {
        const image = await createImageBitmap(file)
        image.close()
      } else {
        const url = URL.createObjectURL(file)
        const image = new Image()
        try {
          image.src = url
          if (typeof image.decode === 'function') await image.decode()
          else await new Promise<void>((resolve, reject) => {
            image.onload = () => resolve()
            image.onerror = () => reject(new Error('Invalid image'))
          })
        } finally {
          URL.revokeObjectURL(url)
        }
      }
    } catch {
      return 'This file is not a readable image. Choose a valid JPEG, PNG, or WebP photo.'
    }
  }
  return undefined
}
