import { useEffect, useState } from 'react'
import PhotoAttachmentEditor from '../../components/shared/PhotoAttachmentEditor'

type Listing = {
  slug: string
  title: string
  archived?: boolean
  cover_image?: string
  cover_alt?: string
}

export default function AdminCoverEditor({ kind = 'destinations' }: { kind?: 'destinations' }) {
  const [items, setItems] = useState<Listing[]>([])
  const [slug, setSlug] = useState('')
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')

  async function load() {
    const response = await fetch(`/api/v1/admin/marketplace/${kind}`, {
      credentials: 'same-origin',
      headers: { Accept: 'application/json' },
    })
    if (!response.ok) throw new Error('Could not load listings.')
    const result = await response.json() as { data: Listing[] }
    setItems(result.data || [])
  }

  useEffect(() => {
    load().catch(cause => setError(cause instanceof Error ? cause.message : 'Could not load listings.'))
  }, [kind])

  const selected = items.find(item => item.slug === slug)
  const coverUrl = selected?.cover_image || ''

  async function handleUpload() {
    await load()
    setMessage('Cover saved. The listing is now a draft pending publication.')
    setError('')
  }

  async function handleRemoval() {
    await load()
    setMessage('Cover photo removed.')
    setError('')
  }

  return (
    <section className="surface-card mt-8 max-w-2xl p-6 sm:p-7">
      <h2 className="text-xl font-bold text-forest">Listing cover photograph</h2>
      <p className="mt-2 text-sm text-slate-700">JPEG, PNG, or WebP up to 5 MB per image. Replacing a cover returns the listing to draft review.</p>
      <label className="field-label mt-5 block">
        Listing
        <select required className="field-input" value={slug} onChange={event => {
          setSlug(event.target.value)
          setMessage('')
          setError('')
        }}>
          <option value="">Select a listing</option>
          {items.filter(item => !item.archived).map(item => (
            <option key={item.slug} value={item.slug}>{item.title}</option>
          ))}
        </select>
      </label>
      {error && <p role="alert" className="mt-4 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
      {message && <p role="status" className="mt-4 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">{message}</p>}
      {selected && (
        <div className="mt-5">
          <PhotoAttachmentEditor
            title="Cover photo"
            currentPhoto={coverUrl ? { url: coverUrl, alt: selected.cover_alt } : null}
            uploadUrl={`/api/v1/admin/marketplace/${kind}/${encodeURIComponent(selected.slug)}/cover`}
            removeUrl={`/api/v1/admin/marketplace/${kind}/${encodeURIComponent(selected.slug)}/cover`}
            embedded
            onUploaded={handleUpload}
            onRemoved={handleRemoval}
          />
        </div>
      )}
    </section>
  )
}
