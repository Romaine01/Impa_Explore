import { FormEvent, useEffect, useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router-dom'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import { ArrowUpRightIcon, Breadcrumbs, EmptyState, MountainIcon, SkeletonGrid } from '../../components/shared/DesignPrimitives'
import PhotoAttachmentEditor from '../../components/shared/PhotoAttachmentEditor'
import { ApiValidationError, authRequest, authUpload } from '../../lib/auth'
import { validateImage } from '../../lib/validation'

type ExperiencePhoto = {
  id: string
  url: string
  alt: string
}

type TouristExperiencePost = {
  id: string
  tourist_name: string
  destination_slug: string
  destination_title: string
  title: string
  description: string
  travel_date: string
  photos: ExperiencePhoto[]
  created_at: string
  updated_at: string
  is_owner: boolean
}

type DestinationOption = {
  slug: string
  title: string
  location: string
}

function safeMediaUrl(value?: string): string {
  if (!value) return ''
  if (value.startsWith('/api/v1/media/')) return value
  try {
    const parsed = new URL(value)
    return parsed.protocol === 'https:' ? parsed.href : ''
  } catch {
    return ''
  }
}

function manilaToday(): string {
  return new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Manila' }).format(new Date())
}

export function TouristExperiencesListPage() {
  const [params, setParams] = useSearchParams()
  const search = params.get('search') || ''
  const destination = params.get('destination') || ''
  const mine = params.get('mine') === 'true'
  const page = Math.max(1, Math.min(100, Number(params.get('page')) || 1))

  const [posts, setPosts] = useState<TouristExperiencePost[]>([])
  const [destinations, setDestinations] = useState<DestinationOption[]>([])
  const [hasMore, setHasMore] = useState(false)
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading')

  useEffect(() => {
    const controller = new AbortController()
    setStatus('loading')
    const query = new URLSearchParams({ page: String(page) })
    if (search) query.set('search', search)
    if (destination) query.set('destination', destination)
    if (mine) query.set('mine', 'true')

    fetch(`/api/v1/tourist/experiences?${query}`, {
      credentials: 'same-origin',
      signal: controller.signal,
      headers: { Accept: 'application/json' },
    })
      .then(res => (res.ok ? (res.json() as Promise<{ data: TouristExperiencePost[]; has_more: boolean; destinations: DestinationOption[] }>) : Promise.reject(new Error('Unavailable'))))
      .then(result => {
        if (controller.signal.aborted) return
        setPosts(result.data)
        setHasMore(result.has_more)
        setDestinations(result.destinations || [])
        setStatus('ready')
      })
      .catch(() => {
        if (!controller.signal.aborted) setStatus('error')
      })
    return () => controller.abort()
  }, [page, search, destination, mine])

  function updateFilter(key: string, value: string) {
    const next = new URLSearchParams(params)
    if (value) next.set(key, value)
    else next.delete(key)
    next.delete('page')
    setParams(next)
  }

  function changePage(nextPage: number) {
    const next = new URLSearchParams(params)
    next.set('page', String(nextPage))
    setParams(next)
  }

  const hasFilters = Boolean(search || destination || mine)

  return (
    <section>
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <h1 className="display-heading text-3xl sm:text-4xl">Tourist Experiences</h1>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-slate-700">
            Read and share first-hand travel stories from Impasug-ong destinations. Travel posts are community journals separate from completed-booking guide reviews.
          </p>
        </div>
        <Link to="/tourist/experiences/create" className="btn-primary">
          Share an experience
        </Link>
      </div>

      <div className="surface-card mt-7 p-5 sm:p-6">
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <label className="field-label sm:col-span-2">
            Search travel posts
            <input
              type="search"
              maxLength={120}
              value={search}
              onChange={e => updateFilter('search', e.target.value)}
              placeholder="Trail notes, ridge name, or story keyword"
              className="field-input"
            />
          </label>
          <label className="field-label">
            Destination
            <select value={destination} onChange={e => updateFilter('destination', e.target.value)} className="field-input">
              <option value="">All destinations</option>
              {destinations.map(dest => (
                <option key={dest.slug} value={dest.slug}>{dest.title}</option>
              ))}
            </select>
          </label>
          <div className="flex flex-col justify-end gap-2">
            <div className="flex gap-2" role="group" aria-label="Post author filter">
              <button
                type="button"
                onClick={() => updateFilter('mine', '')}
                className={`min-h-11 flex-1 rounded-xl px-3 py-2 text-xs font-bold sm:text-sm ${
                  !mine ? 'bg-forest text-white' : 'border border-green-950/15 bg-white text-slate-700 hover:bg-forest-soft'
                }`}
              >
                All posts
              </button>
              <button
                type="button"
                onClick={() => updateFilter('mine', 'true')}
                className={`min-h-11 flex-1 rounded-xl px-3 py-2 text-xs font-bold sm:text-sm ${
                  mine ? 'bg-forest text-white' : 'border border-green-950/15 bg-white text-slate-700 hover:bg-forest-soft'
                }`}
              >
                My posts
              </button>
            </div>
          </div>
        </div>
        {hasFilters && (
          <div className="mt-4 flex justify-end">
            <button type="button" onClick={() => setParams(new URLSearchParams())} className="btn-secondary btn-sm">
              Clear filters
            </button>
          </div>
        )}
      </div>

      {status === 'loading' && <SkeletonGrid count={3} />}
      {status === 'error' && (
        <div className="mt-8">
          <EmptyState
            title="Could not load tourist experiences"
            description="Please refresh or try again in a moment."
          />
        </div>
      )}
      {status === 'ready' && (
        posts.length === 0 ? (
          <div className="mt-8">
            <EmptyState
              title={hasFilters ? 'No travel posts match these filters' : 'No travel experiences shared yet'}
              description={
                hasFilters
                  ? 'Clear your active filters to view all tourist travel posts.'
                  : 'Be the first traveler to document a visit to an Impasug-ong ridge, ranch, or waterfall.'
              }
              actionLabel="Share your travel experience"
              actionTo="/tourist/experiences/create"
            />
          </div>
        ) : (
          <>
            <div className="listing-card-grid mt-8">
              {posts.map(post => {
                const cover = safeMediaUrl(post.photos[0]?.url)
                return (
                  <article key={post.id} className="interactive-card flex flex-col overflow-hidden">
                    <div className="aspect-[16/10] overflow-hidden bg-forest-soft">
                      {cover ? (
                        <img src={cover} alt={post.photos[0]?.alt || post.title} loading="lazy" className="card-media h-full w-full object-cover" />
                      ) : (
                        <div className="flex h-full w-full items-center justify-center text-forest/40">
                          <MountainIcon className="h-10 w-10" />
                        </div>
                      )}
                    </div>
                    <div className="flex flex-1 flex-col p-6">
                      <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
                        <span className="rounded-full bg-forest-soft px-3 py-0.5 font-bold text-forest">
                          {post.destination_title || post.destination_slug}
                        </span>
                        <span className="font-medium text-slate-600 tabular-nums">{post.travel_date}</span>
                      </div>
                      <h2 className="mt-3 text-xl font-bold text-forest">{post.title}</h2>
                      <p className="mt-2 line-clamp-3 flex-1 text-sm leading-relaxed text-slate-700">{post.description}</p>
                      <div className="mt-5 flex items-center justify-between gap-2 border-t border-slate-100 pt-4 text-xs text-slate-600">
                        <span>By {post.tourist_name}{post.is_owner ? ' (You)' : ''}</span>
                        <Link to={`/tourist/experiences/${encodeURIComponent(post.id)}`} className="inline-flex items-center gap-1 text-sm font-bold text-forest hover:underline">
                          <span>Read story</span>
                          <ArrowUpRightIcon className="h-3.5 w-3.5" />
                        </Link>
                      </div>
                    </div>
                  </article>
                )
              })}
            </div>

            <nav aria-label="Experience pages" className="mt-8 flex flex-wrap items-center justify-between gap-4">
              <button type="button" disabled={page === 1} onClick={() => changePage(page - 1)} className="btn-secondary btn-sm">
                Previous page
              </button>
              <span className="text-sm font-semibold text-slate-700 tabular-nums">Page {page}</span>
              <button type="button" disabled={!hasMore || page >= 100} onClick={() => changePage(page + 1)} className="btn-secondary btn-sm">
                Next page
              </button>
            </nav>
          </>
        )
      )}
    </section>
  )
}

export function TouristExperienceCreatePage() {
  const navigate = useNavigate()
  const [destinations, setDestinations] = useState<DestinationOption[]>([])
  const [loadingDestinations, setLoadingDestinations] = useState(true)
  const [form, setForm] = useState({
    destination_slug: '',
    title: '',
    travel_date: manilaToday(),
    description: '',
  })
  const [photo, setPhoto] = useState<File | null>(null)
  const [photoAlt, setPhotoAlt] = useState('')
  const [preview, setPreview] = useState('')
  const [busy, setBusy] = useState(false)
  const [uploadProgress, setUploadProgress] = useState<number | null>(null)
  const [error, setError] = useState('')

  useEffect(() => {
    fetch('/api/v1/tourist/experiences?page=1', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(res => (res.ok ? (res.json() as Promise<{ destinations: DestinationOption[] }>) : Promise.reject(new Error('Could not load destinations.'))))
      .then(result => {
        setDestinations(result.destinations || [])
        if (result.destinations?.length) {
          setForm(prev => ({ ...prev, destination_slug: prev.destination_slug || result.destinations[0].slug }))
        }
      })
      .catch(() => setError('Could not load published Impasug-ong destinations.'))
      .finally(() => setLoadingDestinations(false))
  }, [])

  useEffect(() => {
    if (!photo) { setPreview(''); return }
    const url = URL.createObjectURL(photo)
    setPreview(url)
    return () => URL.revokeObjectURL(url)
  }, [photo])

  async function submit(event: FormEvent) {
    event.preventDefault()
    setError('')
    if (photo) {
      const imageIssue = await validateImage(photo)
      if (imageIssue) { setError(imageIssue); return }
      if (photoAlt.trim().length < 3 || photoAlt.trim().length > 160) {
        setError('Describe your photograph in 3 to 160 characters.')
        return
      }
    }
    setBusy(true)
    try {
      const created = await authRequest<{ data: TouristExperiencePost }>('/api/v1/tourist/experiences', form)
      const postId = created.data.id
      if (photo) {
        const data = new FormData()
        data.append('photo', photo)
        data.append('alt', photoAlt.trim())
        setUploadProgress(0)
        await authUpload(`/api/v1/tourist/experiences/${encodeURIComponent(postId)}/photos`, data, 'POST', setUploadProgress)
      }
      navigate(`/tourist/experiences/${encodeURIComponent(postId)}`)
    } catch (cause) {
      if (cause instanceof ApiValidationError) {
        setError(Object.values(cause.fields).flat()[0] || cause.message)
      } else {
        setError(cause instanceof Error ? cause.message : 'Could not publish your experience.')
      }
    } finally {
      setBusy(false)
      setUploadProgress(null)
    }
  }

  return (
    <section>
      <Breadcrumbs items={[
        { label: 'Experiences', to: '/tourist/experiences' },
        { label: 'Share an Experience' },
      ]} />
      <h1 className="display-heading mt-4 text-3xl sm:text-4xl">Share your travel experience</h1>
      <p className="mt-2 max-w-2xl text-sm text-slate-700">
        Document a destination you visited in Impasug-ong with accurate trail notes, travel date, and your own photographs (up to 5 MB per image).
      </p>

      <div className="surface-card mt-7 max-w-2xl p-6 sm:p-8">
        {error && (
          <p role="alert" className="mb-5 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">
            {error}
          </p>
        )}

        <form onSubmit={submit} className="space-y-5">
          <div className="grid gap-4 sm:grid-cols-2">
            <label className="field-label">
              Destination visited
              <select
                required
                disabled={loadingDestinations}
                value={form.destination_slug}
                onChange={e => setForm({ ...form, destination_slug: e.target.value })}
                className="field-input"
              >
                {destinations.length === 0 && <option value="">Select destination</option>}
                {destinations.map(dest => (
                  <option key={dest.slug} value={dest.slug}>{dest.title}</option>
                ))}
              </select>
            </label>
            <label className="field-label">
              Travel date
              <input
                required
                type="date"
                max={manilaToday()}
                value={form.travel_date}
                onChange={e => setForm({ ...form, travel_date: e.target.value })}
                className="field-input"
              />
            </label>
          </div>

          <label className="field-label">
            Story title (3 to 120 characters)
            <input
              required
              minLength={3}
              maxLength={120}
              value={form.title}
              onChange={e => setForm({ ...form, title: e.target.value })}
              placeholder="e.g. Early morning mist across Capitan Bayong"
              className="field-input"
            />
          </label>

          <label className="field-label">
            Your experience (20 to 4,000 characters)
            <textarea
              required
              minLength={20}
              maxLength={4000}
              rows={6}
              value={form.description}
              onChange={e => setForm({ ...form, description: e.target.value })}
              placeholder="Describe trail conditions, scenery, weather, and helpful tips for fellow travelers."
              className="field-input"
            />
          </label>

          <div className="rounded-xl border border-slate-200 bg-paper-subtle/60 p-4">
            <label className="field-label">
              Photograph <span className="font-normal text-slate-600">(optional · JPEG, PNG, or WebP up to 5 MB)</span>
              <input
                type="file"
                accept="image/jpeg,image/png,image/webp"
                onChange={e => setPhoto(e.target.files?.[0] || null)}
                className="mt-2 block w-full text-sm text-slate-700 file:mr-4 file:rounded-xl file:border-0 file:bg-forest-soft file:px-4 file:py-2.5 file:text-sm file:font-bold file:text-forest"
              />
            </label>
            {preview && (
              <img src={preview} alt="Selected upload preview" className="mt-3 aspect-video w-full rounded-xl object-cover" />
            )}
            {uploadProgress !== null && (
              <p role="status" aria-live="polite" className="mt-2 text-sm font-semibold text-forest tabular-nums">
                Uploading photograph {uploadProgress}%
              </p>
            )}
            {photo && (
              <label className="field-label mt-3">
                Image description (3 to 160 characters)
                <input
                  required
                  minLength={3}
                  maxLength={160}
                  value={photoAlt}
                  onChange={e => setPhotoAlt(e.target.value)}
                  placeholder="Describe what is shown in the photograph"
                  className="field-input"
                />
              </label>
            )}
          </div>

          <div className="flex flex-wrap gap-3 pt-2">
            <Link to="/tourist/experiences" className="btn-secondary">Cancel</Link>
            <button disabled={busy || loadingDestinations || destinations.length === 0} className="btn-primary">
              {busy ? 'Publishing…' : 'Publish experience'}
            </button>
          </div>
        </form>
      </div>
    </section>
  )
}

export function TouristExperienceDetailPage() {
  const { id = '' } = useParams()
  const navigate = useNavigate()
  const [post, setPost] = useState<TouristExperiencePost | null>(null)
  const [destinations, setDestinations] = useState<DestinationOption[]>([])
  const [status, setStatus] = useState<'loading' | 'ready' | 'missing' | 'error'>('loading')
  const [editing, setEditing] = useState(false)
  const [form, setForm] = useState({ destination_slug: '', title: '', travel_date: '', description: '' })
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [confirmDeletePost, setConfirmDeletePost] = useState(false)

  async function load() {
    const [postRes, listRes] = await Promise.all([
      fetch(`/api/v1/tourist/experiences/${encodeURIComponent(id)}`, {
        credentials: 'same-origin',
        headers: { Accept: 'application/json' },
      }),
      fetch('/api/v1/tourist/experiences?page=1', {
        credentials: 'same-origin',
        headers: { Accept: 'application/json' },
      }),
    ])
    if (postRes.status === 404) {
      setStatus('missing')
      return
    }
    if (!postRes.ok) throw new Error('Could not load travel post.')
    const postJson = (await postRes.json()) as { data: TouristExperiencePost }
    setPost(postJson.data)
    setForm({
      destination_slug: postJson.data.destination_slug,
      title: postJson.data.title,
      travel_date: postJson.data.travel_date,
      description: postJson.data.description,
    })
    if (listRes.ok) {
      const listJson = (await listRes.json()) as { destinations?: DestinationOption[] }
      setDestinations(listJson.destinations || [])
    }
    setStatus('ready')
  }

  useEffect(() => {
    setStatus('loading')
    load().catch(() => setStatus('error'))
  }, [id])

  async function saveEdit(event: FormEvent) {
    event.preventDefault()
    if (!post) return
    setBusy(true); setError(''); setNotice('')
    try {
      const res = await authRequest<{ data: TouristExperiencePost }>(`/api/v1/tourist/experiences/${encodeURIComponent(post.id)}`, form, 'PUT')
      setPost(res.data)
      setEditing(false)
      setNotice('Your travel experience has been updated.')
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not update travel post.')
    } finally {
      setBusy(false)
    }
  }

  async function deletePost() {
    if (!post) return
    setBusy(true); setError('')
    try {
      await authRequest(`/api/v1/tourist/experiences/${encodeURIComponent(post.id)}`, {}, 'DELETE')
      navigate('/tourist/experiences', { replace: true })
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not delete travel post.')
      setBusy(false)
    }
  }

  if (status === 'loading') {
    return (
      <div role="status" className="surface-card space-y-4 p-6">
        <div className="skeleton-block h-8 w-1/2" />
        <div className="skeleton-block h-44 w-full" />
      </div>
    )
  }

  if (status === 'missing') {
    return (
      <EmptyState
        asHeading="h1"
        title="Travel experience not found"
        description="This travel post may have been deleted by its author."
        actionLabel="Back to Tourist Experiences"
        actionTo="/tourist/experiences"
      />
    )
  }

  if (status === 'error' || !post) {
    return (
      <EmptyState
        asHeading="h1"
        title="Travel experience unavailable"
        description="We could not load this travel post right now."
        actionLabel="Back to Tourist Experiences"
        actionTo="/tourist/experiences"
      />
    )
  }

  return (
    <section className="space-y-6">
      <Breadcrumbs items={[
        { label: 'Experiences', to: '/tourist/experiences' },
        { label: post.title },
      ]} />

      {error && <p role="alert" className="rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">{error}</p>}
      {notice && <p role="status" className="rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-semibold text-forest">{notice}</p>}

      <article className="surface-card p-6 sm:p-8">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div>
            <div className="flex flex-wrap items-center gap-2 text-xs">
              <Link to={`/destinations/${encodeURIComponent(post.destination_slug)}`} className="rounded-full bg-forest-soft px-3 py-1 font-bold text-forest hover:underline">
                {post.destination_title || post.destination_slug}
              </Link>
              <span className="font-semibold text-slate-600 tabular-nums">Visited {post.travel_date}</span>
            </div>
            <h1 className="display-heading mt-3 text-3xl sm:text-4xl">{post.title}</h1>
            <p className="mt-2 text-sm text-slate-600">Shared by <strong className="text-slate-800">{post.tourist_name}</strong></p>
          </div>

          {post.is_owner && !editing && (
            <div className="flex flex-wrap gap-2">
              <button type="button" onClick={() => setEditing(true)} className="btn-secondary btn-sm">Edit post</button>
              <button type="button" onClick={() => setConfirmDeletePost(true)} className="btn-danger btn-sm">Delete post</button>
            </div>
          )}
        </div>

        {editing ? (
          <form onSubmit={saveEdit} className="mt-6 space-y-4 border-t border-slate-100 pt-6">
            <div className="grid gap-4 sm:grid-cols-2">
              <label className="field-label">
                Destination
                <select
                  required
                  value={form.destination_slug}
                  onChange={e => setForm({ ...form, destination_slug: e.target.value })}
                  className="field-input"
                >
                  {destinations.map(dest => (
                    <option key={dest.slug} value={dest.slug}>{dest.title}</option>
                  ))}
                </select>
              </label>
              <label className="field-label">
                Travel date
                <input
                  required
                  type="date"
                  max={manilaToday()}
                  value={form.travel_date}
                  onChange={e => setForm({ ...form, travel_date: e.target.value })}
                  className="field-input"
                />
              </label>
            </div>
            <label className="field-label">
              Title
              <input
                required
                minLength={3}
                maxLength={120}
                value={form.title}
                onChange={e => setForm({ ...form, title: e.target.value })}
                className="field-input"
              />
            </label>
            <label className="field-label">
              Description
              <textarea
                required
                minLength={20}
                maxLength={4000}
                rows={6}
                value={form.description}
                onChange={e => setForm({ ...form, description: e.target.value })}
                className="field-input"
              />
            </label>
            <div className="flex flex-wrap gap-3">
              <button type="button" onClick={() => setEditing(false)} className="btn-secondary btn-sm">Cancel</button>
              <button disabled={busy} className="btn-primary btn-sm">{busy ? 'Saving…' : 'Save changes'}</button>
            </div>
          </form>
        ) : (
          <p className="mt-6 max-w-prose whitespace-pre-line text-base leading-8 text-slate-800">
            {post.description}
          </p>
        )}

        {post.photos.length > 0 && (
          <div className="mt-8 border-t border-slate-100 pt-6">
            <h2 className="text-lg font-bold text-forest">Photographs</h2>
            <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
              {post.photos.map(photo => {
                const src = safeMediaUrl(photo.url)
                return (
                  post.is_owner && src ? (
                    <PhotoAttachmentEditor
                      key={photo.id}
                      title="Experience photo"
                      currentPhoto={{ url: src, alt: photo.alt }}
                      uploadUrl={`/api/v1/tourist/experiences/${encodeURIComponent(post.id)}/photos/${encodeURIComponent(photo.id)}`}
                      uploadMethod="PUT"
                      removeUrl={`/api/v1/tourist/experiences/${encodeURIComponent(post.id)}/photos/${encodeURIComponent(photo.id)}`}
                      compact
                      embedded
                      disabled={busy}
                      onUploaded={load}
                      onRemoved={load}
                    />
                  ) : (
                    <figure key={photo.id} className="rounded-2xl border border-green-950/10 bg-paper-subtle/50 p-3">
                      {src && <img src={src} alt={photo.alt} loading="lazy" className="aspect-[4/3] w-full rounded-xl object-cover" />}
                      <figcaption className="mt-2 text-xs text-slate-700">{photo.alt}</figcaption>
                    </figure>
                  )
                )
              })}
            </div>
          </div>
        )}

        {post.is_owner && post.photos.length < 6 && !editing && (
          <div className="mt-8">
            <PhotoAttachmentEditor
              title={`Add an experience photo (${post.photos.length} / 6)`}
              uploadUrl={`/api/v1/tourist/experiences/${encodeURIComponent(post.id)}/photos`}
              disabled={busy}
              embedded
              onUploaded={load}
            />
          </div>
        )}
      </article>

      <ConfirmDialog
        open={confirmDeletePost}
        title="Delete travel experience"
        description="Permanently delete this travel post and its attached photographs? This cannot be undone."
        confirmLabel="Delete experience"
        tone="danger"
        busy={busy}
        onConfirm={() => void deletePost()}
        onCancel={() => setConfirmDeletePost(false)}
      />

    </section>
  )
}
