import { FormEvent, useEffect, useState } from 'react'
import ConfirmDialog from '../components/ConfirmDialog'
import { authRequest } from '../lib/auth'
import { validateImage } from '../lib/validation'

type Photo = { id: string; url: string; alt: string }

export default function GuideGallery() {
  const [photos, setPhotos] = useState<Photo[]>([])
  const [file, setFile] = useState<File | null>(null)
  const [preview, setPreview] = useState('')
  const [alt, setAlt] = useState('')
  const [progress, setProgress] = useState<number | null>(null)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [removing, setRemoving] = useState<Photo | null>(null)

  async function load() {
    const response = await fetch('/api/v1/guide/gallery', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
    if (!response.ok) throw new Error('Could not load photos.')
    setPhotos((await response.json() as { data: Photo[] }).data)
  }

  useEffect(() => {
    load().catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load gallery.'))
  }, [])

  useEffect(() => {
    if (!file) { setPreview(''); return }
    const url = URL.createObjectURL(file)
    setPreview(url)
    return () => URL.revokeObjectURL(url)
  }, [file])

  async function csrf() {
    const response = await fetch('/api/v1/auth/csrf', { credentials: 'same-origin' })
    if (!response.ok) throw new Error('Could not start a secure session.')
    return (await response.json() as { token: string }).token
  }

  async function upload(event: FormEvent) {
    event.preventDefault()
    if (!file) return
    setError('')
    const issue = await validateImage(file)
    if (issue) { setError(issue); return }
    if (!alt.trim() || alt.length > 160) { setError('Describe the photograph in 3 to 160 characters.'); return }
    setBusy(true); setProgress(0)
    try {
      const token = await csrf()
      const data = new FormData()
      data.append('photo', file)
      data.append('alt', alt.trim())
      await new Promise<void>((resolve, reject) => {
        const request = new XMLHttpRequest()
        request.open('POST', '/api/v1/guide/gallery')
        request.withCredentials = true
        request.setRequestHeader('Accept', 'application/json')
        request.setRequestHeader('X-CSRF-TOKEN', token)
        request.upload.onprogress = evt => { if (evt.lengthComputable) setProgress(Math.round((evt.loaded / evt.total) * 100)) }
        request.onload = () => (request.status >= 200 && request.status < 300 ? resolve() : reject(new Error('Upload failed. Check the file and storage configuration.')))
        request.onerror = () => reject(new Error('Could not reach the upload service.'))
        request.send(data)
      })
      setFile(null); setAlt(''); await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Upload failed.')
    } finally {
      setBusy(false); setProgress(null)
    }
  }

  async function confirmRemove() {
    if (!removing) return
    setBusy(true); setError('')
    try {
      const token = await csrf()
      const response = await fetch(`/api/v1/guide/gallery/${encodeURIComponent(removing.id)}`, {
        method: 'DELETE',
        credentials: 'same-origin',
        headers: { Accept: 'application/json', 'X-CSRF-TOKEN': token },
      })
      if (!response.ok) throw new Error('Could not remove the photo.')
      setRemoving(null)
      await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not remove the photo.')
    } finally {
      setBusy(false)
    }
  }

  async function useAsProfile(id: string) {
    setBusy(true); setError('')
    try {
      await authRequest(`/api/v1/guide/gallery/${encodeURIComponent(id)}/profile-picture`)
      await load()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not set profile picture.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="mt-8">
      <h2 className="text-xl font-bold text-forest">Photo gallery</h2>
      <p className="mt-2 text-sm text-slate-700">Upload authentic JPEG, PNG, or WebP photographs up to 5 MB ({photos.length} / 20 images used).</p>

      <form onSubmit={upload} className="surface-card mt-6 max-w-xl space-y-4 p-6">
        <label className="field-label">
          Photograph
          <input
            type="file"
            accept="image/jpeg,image/png,image/webp"
            required
            onChange={event => setFile(event.target.files?.[0] || null)}
            className="mt-2 block w-full text-sm text-slate-700 file:mr-4 file:rounded-xl file:border-0 file:bg-forest-soft file:px-4 file:py-2.5 file:text-sm file:font-bold file:text-forest"
          />
        </label>
        {preview && <img src={preview} alt="Selected upload preview" className="aspect-video w-full rounded-xl object-cover" />}
        <label className="field-label">
          Describe this image (3 to 160 characters)
          <input required minLength={3} maxLength={160} value={alt} onChange={event => setAlt(event.target.value)} className="field-input" />
        </label>
        {progress !== null && <p role="status" className="text-sm font-semibold text-forest tabular-nums">Uploading {progress}%…</p>}
        <button disabled={busy || !file || photos.length >= 20} className="btn-primary">
          {busy ? 'Uploading…' : 'Add photo'}
        </button>
      </form>

      {error && <p role="alert" className="mt-5 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}

      {photos.length > 0 ? (
        <ul className="mt-7 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
          {photos.map(photo => (
            <li key={photo.id} className="surface-card flex flex-col justify-between p-4">
              <div>
                <img src={photo.url} alt={photo.alt} loading="lazy" className="aspect-[4/3] w-full rounded-xl object-cover" />
                <p className="mt-3 text-sm text-slate-700">{photo.alt}</p>
              </div>
              <div className="mt-4 flex flex-wrap gap-2 border-t border-slate-100 pt-3">
                <button type="button" disabled={busy} onClick={() => void useAsProfile(photo.id)} className="btn-secondary btn-sm">
                  Set as avatar
                </button>
                <button type="button" disabled={busy} onClick={() => setRemoving(photo)} className="btn-danger btn-sm">
                  Remove
                </button>
              </div>
            </li>
          ))}
        </ul>
      ) : (
        <p className="surface-card mt-7 max-w-xl p-6 text-sm text-slate-700">No gallery photographs have been added yet.</p>
      )}

      <ConfirmDialog
        open={!!removing}
        title="Remove gallery photograph"
        description={removing ? `Permanently delete “${removing.alt}” from your public gallery?` : ''}
        confirmLabel="Remove photo"
        tone="danger"
        busy={busy}
        onConfirm={() => void confirmRemove()}
        onCancel={() => setRemoving(null)}
      />
    </section>
  )
}
