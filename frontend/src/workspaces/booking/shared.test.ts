import { describe, expect, it } from 'vitest'
import { safeMessengerUrl } from './shared'

describe('safeMessengerUrl', () => {
  it('allows only https Messenger and Facebook links without embedded credentials', () => {
    expect(safeMessengerUrl('https://m.me/impaguide')).toBe('https://m.me/impaguide')
    expect(safeMessengerUrl('https://www.messenger.com/t/impaguide')).toBe('https://www.messenger.com/t/impaguide')
    expect(safeMessengerUrl('http://m.me/impaguide')).toBe('')
    expect(safeMessengerUrl('javascript:alert(1)')).toBe('')
    expect(safeMessengerUrl('https://m.me.attacker.example/impaguide')).toBe('')
    expect(safeMessengerUrl('https://user:pass@m.me/impaguide')).toBe('')
  })
})
