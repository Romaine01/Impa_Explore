export type Role = 'tourist' | 'guide' | 'admin'
export type Account = { id: string; name: string; email: string; role: Role; email_verified: boolean }

export class ApiValidationError extends Error {
  constructor(message: string, public fields: Record<string, string[]>) { super(message) }
}

async function fetchCsrfToken(): Promise<string> {
  const csrf = await fetch('/api/v1/auth/csrf', { credentials: 'same-origin' })
  if (!csrf.ok) throw new Error('Could not start a secure session. Please try again.')
  const { token } = (await csrf.json()) as { token: string }
  return token
}

export async function authRequest<T>(
  path: string,
  body: Record<string, unknown> = {},
  method: 'POST' | 'PUT' | 'DELETE' = 'POST',
): Promise<T> {
  const token = await fetchCsrfToken()
  const response = await fetch(path, {
    method,
    credentials: 'same-origin',
    headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-TOKEN': token },
    body: JSON.stringify(body),
  })
  const result = (await response.json().catch(() => ({}))) as T & { message?: string; errors?: Record<string, string[]> }
  if (!response.ok) {
    const firstError = result.errors && Object.values(result.errors).flat()[0]
    if (result.errors) throw new ApiValidationError(firstError || result.message || 'Please check the form.', result.errors)
    throw new Error(result.message || 'Request failed. Please try again.')
  }
  return result
}

export async function authUpload<T>(
  path: string,
  formData: FormData,
  method: 'POST' | 'PUT' = 'POST',
  onProgress?: (percentage: number) => void,
): Promise<T> {
  const token = await fetchCsrfToken()
  return new Promise<T>((resolve, reject) => {
    const request = new XMLHttpRequest()
    request.open(method, path)
    request.withCredentials = true
    request.timeout = 120_000
    request.setRequestHeader('Accept', 'application/json')
    request.setRequestHeader('X-CSRF-TOKEN', token)
    request.upload.onprogress = event => {
      if (event.lengthComputable) onProgress?.(Math.round((event.loaded / event.total) * 100))
    }
    request.onload = () => {
      let result: T & { message?: string; errors?: Record<string, string[]> }
      try {
        result = JSON.parse(request.responseText) as T & { message?: string; errors?: Record<string, string[]> }
      } catch {
        result = {} as T & { message?: string; errors?: Record<string, string[]> }
      }
      if (request.status < 200 || request.status >= 300) {
        const firstError = result.errors && Object.values(result.errors).flat()[0]
        if (result.errors) {
          reject(new ApiValidationError(firstError || result.message || 'Please check the image upload.', result.errors))
        } else {
          reject(new Error(result.message || 'Upload failed. Please try again.'))
        }
        return
      }
      onProgress?.(100)
      resolve(result)
    }
    request.onerror = () => reject(new Error('Could not reach the upload service.'))
    request.ontimeout = () => reject(new Error('The photo upload timed out. Please try again.'))
    request.onabort = () => reject(new Error('The photo upload was cancelled.'))
    request.send(formData)
  })
}

export async function currentAccount(): Promise<Account | null> {
  const response = await fetch('/api/v1/auth/me', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
  if (response.status === 401) return null
  if (!response.ok) throw new Error('Could not load your account.')
  return ((await response.json()) as { user: Account }).user
}

export const homeFor = (role: Role) => `/${role}/dashboard`
