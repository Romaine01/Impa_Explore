import { useEffect, useState } from 'react'
import PhotoAttachmentEditor from '../../components/shared/PhotoAttachmentEditor'
import { authRequest } from '../../lib/auth'

type Photo = { id: string; url: string; alt: string }

export default function GuideGallery() {
  const [photos, setPhotos] = useState<Photo[]>([])
  const [profileImageUrl, setProfileImageUrl] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)

  async function load() {
    const response = await fetch('/api/v1/guide/gallery', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
    if (!response.ok) throw new Error('Could not load photos.')
    const result = await response.json() as { data: Photo[]; profile_image_url: string | null }
    setPhotos(result.data)
    setProfileImageUrl(result.profile_image_url || '')
  }

  useEffect(() => {
    load().catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load gallery.'))
  }, [])

  async function useAsProfile(id: string) {
    setBusy(true); setError('')
    try {
      const result = await authRequest<{ image_url: string }>(`/api/v1/guide/gallery/${encodeURIComponent(id)}/profile-picture`)
      setProfileImageUrl(result.image_url)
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

      {error && <p role="alert" className="mt-5 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}

      {photos.length > 0 ? (
        <ul className="listing-card-grid mt-7">
          {photos.map(photo => (
            <li key={photo.id}>
              <PhotoAttachmentEditor
                title="Gallery photograph"
                currentPhoto={photo}
                uploadUrl={`/api/v1/guide/gallery/${encodeURIComponent(photo.id)}`}
                uploadMethod="PUT"
                removeUrl={`/api/v1/guide/gallery/${encodeURIComponent(photo.id)}`}
                compact
                disabled={busy}
                onUploaded={load}
                onRemoved={load}
              >
                <button
                  type="button"
                  disabled={busy || profileImageUrl === photo.url}
                  aria-pressed={profileImageUrl === photo.url}
                  onClick={() => void useAsProfile(photo.id)}
                  className="btn-secondary btn-sm"
                >
                  {profileImageUrl === photo.url ? 'Current profile photo' : 'Set as profile photo'}
                </button>
              </PhotoAttachmentEditor>
            </li>
          ))}
        </ul>
      ) : (
        <p className="surface-card mt-7 max-w-xl p-6 text-sm text-slate-700">No gallery photographs have been added yet.</p>
      )}
      <div className="mt-7 max-w-xl">
        <PhotoAttachmentEditor
          title={`Add a gallery photograph (${photos.length} / 20)`}
          uploadUrl="/api/v1/guide/gallery"
          disabled={busy || photos.length >= 20}
          onUploaded={load}
        />
      </div>
    </section>
  )
}
