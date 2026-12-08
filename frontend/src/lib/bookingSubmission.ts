export type SubmissionKey = { signature: string; key: string }

export function idempotencyFor(previous: SubmissionKey | null, signature: string, createKey: () => string): SubmissionKey {
  if (previous?.signature === signature) return previous
  return { signature, key: createKey() }
}
