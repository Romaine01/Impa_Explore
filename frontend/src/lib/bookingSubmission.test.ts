import { describe, expect, it } from 'vitest'
import { idempotencyFor } from './bookingSubmission'

describe('booking submission retries', () => {
  it('reuses the same request key after a lost response and rotates it only for changed details', () => {
    let count = 0
    const createKey = () => `request-${++count}`
    const first = idempotencyFor(null, 'offer:a,date:2026-12-08', createKey)
    const retry = idempotencyFor(first, 'offer:a,date:2026-12-08', createKey)
    const edited = idempotencyFor(retry, 'offer:a,date:2026-12-09', createKey)

    expect(retry).toBe(first)
    expect(edited.key).not.toBe(first.key)
    expect(count).toBe(2)
  })
})
