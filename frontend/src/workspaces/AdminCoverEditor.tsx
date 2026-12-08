import { FormEvent, useEffect, useState } from 'react'
import { validateImage } from '../lib/validation'

export default function AdminCoverEditor({ kind }: { kind: 'destinations' | 'experiences' }) {
  const [items, setItems] = useState<{ slug: string; title: string; archived?: boolean }[]>([])
  const [slug, setSlug] = useState('')
  const [file, setFile] = useState<File | null>(null)
  const [alt, setAlt] = useState('')
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    fetch(`/api/v1/admin/marketplace/${kind}`, { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(r => (r.ok ? r.json() : Promise.reject(new Error('Could not load listings.'))))
      .then((result: { data: typeof items }) => setItems(result.data))
      .catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load listings.'))
  }, [kind])

  async function submit(event: FormEvent) {
    event.preventDefault(); setError(''); setMessage('')
    if (!file || !slug) return
    const invalid = await validateImage(file)
    if (invalid || !['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
      setError(invalid || 'Use a JPEG, PNG, or WebP image.')
      return
    }
    setBusy(true)
    try {
      const csrf = await fetch('/api/v1/auth/csrf', { credentials: 'same-origin' })
      if (!csrf.ok) throw new Error('Could not start a secure session.')
      const { token } = await csrf.json() as { token: string }
      const data = new FormData()
      data.append('photo', file)
      data.append('alt', alt)
      const response = await fetch(`/api/v1/admin/marketplace/${kind}/${encodeURIComponent(slug)}/cover`, {
        method: 'POST',
        credentials: 'same-origin',
        headers: { Accept: 'application/json', 'X-CSRF-TOKEN': token },
        body: data,
      })
      if (!response.ok) throw new Error('Could not upload. Check the file and storage configuration.')
      setMessage('Cover uploaded. The listing is now a draft pending publication.')
      setFile(null); setAlt('')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not upload.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="surface-card mt-8 max-w-xl p-6 sm:p-7">
      <h2 className="text-xl font-bold text-forest">Listing cover photograph</h2>
      <p className="mt-2 text-sm text-slate-700">JPEG, PNG, or WebP up to 5 MB. Uploading returns a published listing to draft review.</p>
      <form onSubmit={submit} className="mt-5 space-y-4">
        <label className="field-label">
          Listing
          <select required className="field-input" value={slug} onChange={e => setSlug(e.target.value)}>
            <option value="">Select a listing</option>
            {items.filter(item => !item.archived).map(item => <option key={item.slug} value={item.slug}>{item.title}</option>)}
          </select>
        </label>
        <label className="field-label">
          Photograph
          <input
            required
            type="file"
            accept="image/jpeg,image/png,image/webp"
            onChange={e => setFile(e.target.files?.[0] || null)}
            className="mt-2 block w-full text-sm text-slate-700 file:mr-4 file:rounded-xl file:border-0 file:bg-forest-soft file:px-4 file:py-2.5 file:text-sm file:font-bold file:text-forest"
          />
        </label>
        <label className="field-label">
          Image description (3 to 160 characters)
          <input required minLength={3} maxLength={160} value={alt} onChange={e => setAlt(e.target.value)} className="field-input" />
        </label>
        <button disabled={busy} className="btn-primary">
          {busy ? 'Uploading…' : 'Upload cover'}
        </button>
      </form>
      {error && <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
      {message && <p role="status" className="mt-4 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">{message}</p>}
    </section>
  )
}
