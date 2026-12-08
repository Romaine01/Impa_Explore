export type Role = 'tourist' | 'guide' | 'admin'
export type Account = { id: string; name: string; email: string; role: Role; email_verified: boolean }

export class ApiValidationError extends Error {
  constructor(message: string, public fields: Record<string, string[]>) { super(message) }
}

export async function authRequest<T>(path: string, body: Record<string, unknown> = {}, method: 'POST' | 'PUT' = 'POST'): Promise<T> {
  const csrf = await fetch('/api/v1/auth/csrf', { credentials: 'same-origin' })
  if (!csrf.ok) throw new Error('Could not start a secure session. Please try again.')
  const { token } = await csrf.json() as { token: string }
  const response = await fetch(path, {
    method, credentials: 'same-origin',
    headers: { 'Content-Type': 'application/json', 'Accept': 'application/json', 'X-CSRF-TOKEN': token },
    body: JSON.stringify(body),
  })
  const result = await response.json().catch(() => ({})) as T & { message?: string; errors?: Record<string, string[]> }
  if (!response.ok) {
    const firstError = result.errors && Object.values(result.errors).flat()[0]
    if (result.errors) throw new ApiValidationError(firstError || result.message || 'Please check the form.', result.errors)
    throw new Error(result.message || 'Request failed. Please try again.')
  }
  return result
}

export async function currentAccount(): Promise<Account | null> {
  const response = await fetch('/api/v1/auth/me', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
  if (response.status === 401) return null
  if (!response.ok) throw new Error('Could not load your account.')
  return ((await response.json()) as { user: Account }).user
}

export const homeFor = (role: Role) => `/${role}/dashboard`
