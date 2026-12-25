import { useEffect, useRef, useState, type ReactNode } from 'react'
import ConfirmDialog from './ConfirmDialog'
import { authRequest, authUpload } from '../../lib/auth'
import { validateImage } from '../../lib/validation'

type Photo = { url: string; alt?: string | null } | null

type Props = {
  title: string
  uploadUrl: string
  uploadMethod?: 'POST' | 'PUT'
  currentPhoto?: Photo
  removeUrl?: string
  onUploaded?: () => void | Promise<void>
  onRemoved?: () => void | Promise<void>
  compact?: boolean
  disabled?: boolean
  showAlt?: boolean
  embedded?: boolean
  children?: ReactNode
}

export default function PhotoAttachmentEditor({
  title,
  uploadUrl,
  uploadMethod = 'POST',
  currentPhoto = null,
  removeUrl,
  onUploaded,
  onRemoved,
  compact = false,
  disabled = false,
  showAlt = true,
  embedded = false,
  children,
}: Props) {
  const [file, setFile] = useState<File | null>(null)
  const [alt, setAlt] = useState(currentPhoto?.alt || '')
  const [preview, setPreview] = useState('')
  const [progress, setProgress] = useState<number | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [confirmRemoval, setConfirmRemoval] = useState(false)
  const fileInput = useRef<HTMLInputElement>(null)

  useEffect(() => {
    setAlt(currentPhoto?.alt || '')
  }, [currentPhoto?.url, currentPhoto?.alt])

  useEffect(() => {
    if (!file) {
      setPreview('')
      return
    }
    const url = URL.createObjectURL(file)
    setPreview(url)
    return () => URL.revokeObjectURL(url)
  }, [file])

  async function upload() {
    if (!file) return
    setError('')
    setNotice('')
    const issue = await validateImage(file)
    if (issue) {
      setError(issue)
      return
    }
    if (showAlt && (alt.trim().length < 3 || alt.trim().length > 160)) {
      setError('Describe the photograph in 3 to 160 characters.')
      return
    }

    setBusy(true)
    setProgress(0)
    try {
      const data = new FormData()
      data.append('photo', file)
      if (showAlt) data.append('alt', alt.trim())
      const result = await authUpload<{
        cleanup_pending?: boolean
        photo?: { cleanup_pending?: boolean }
      }>(
        uploadUrl,
        data,
        uploadMethod,
        setProgress,
      )
      setFile(null)
      if (fileInput.current) fileInput.current.value = ''
      setNotice((result.cleanup_pending || result.photo?.cleanup_pending)
        ? 'Photo saved. Previous-file cleanup is pending.'
        : currentPhoto ? 'Photo replaced.' : 'Photo uploaded.')
      await onUploaded?.()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not upload the photo.')
    } finally {
      setBusy(false)
      setProgress(null)
    }
  }

  async function remove() {
    if (!removeUrl) return
    setBusy(true)
    setError('')
    setNotice('')
    try {
      await authRequest(removeUrl, {}, 'DELETE')
      setConfirmRemoval(false)
      setFile(null)
      if (fileInput.current) fileInput.current.value = ''
      setAlt('')
      setNotice('Photo removed.')
      await onRemoved?.()
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not remove the photo.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className={embedded ? 'space-y-3' : `rounded-xl border border-slate-200 bg-paper-subtle/60 ${compact ? 'p-4' : 'p-5'}`} aria-label={title}>
      <h3 className="text-sm font-bold text-forest">{title}</h3>
      {currentPhoto?.url && (
        <img
          src={currentPhoto.url}
          alt={currentPhoto.alt || ''}
          className={`mt-3 w-full rounded-xl object-cover ${compact ? 'aspect-[4/3]' : 'aspect-video'}`}
        />
      )}
      {preview && (
        <img
          src={preview}
          alt="Selected photo preview"
          className={`mt-3 w-full rounded-xl object-cover ${compact ? 'aspect-[4/3]' : 'aspect-video'}`}
        />
      )}
      <div className="mt-4 space-y-3">
        <label className="field-label">
          {currentPhoto ? 'Choose replacement photo' : 'Photo file'}
          <input
            ref={fileInput}
            type="file"
            accept="image/jpeg,image/png,image/webp"
            required={!currentPhoto}
            disabled={busy || disabled}
            onChange={event => {
              setFile(event.target.files?.[0] || null)
              setError('')
              setNotice('')
            }}
            className="mt-2 block w-full text-sm text-slate-700 file:mr-3 file:rounded-xl file:border-0 file:bg-forest-soft file:px-3.5 file:py-2.5 file:text-sm file:font-bold file:text-forest focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-forest"
          />
        </label>
        <p className="text-xs leading-relaxed text-slate-600">JPEG, PNG, or WebP · up to 5 MB per image</p>
        {showAlt && (
          <label className="field-label">
            Image description
            <input
              required
              minLength={3}
              maxLength={160}
              value={alt}
              disabled={busy || disabled}
              onChange={event => setAlt(event.target.value)}
              className="field-input"
            />
          </label>
        )}
        {progress !== null && (
          <div role="status" aria-live="polite">
            <p className="text-sm font-semibold text-forest tabular-nums">Uploading {progress}%</p>
            <progress className="mt-2 h-2 w-full accent-forest" max={100} value={progress}>
              {progress}%
            </progress>
          </div>
        )}
        {error && <p role="alert" className="rounded-xl border border-red-900/15 bg-red-50 p-3 text-sm text-red-800">{error}</p>}
        {notice && <p role="status" className="rounded-xl border border-green-900/15 bg-forest-soft p-3 text-sm font-semibold text-forest">{notice}</p>}
        <div className="flex flex-wrap gap-2">
          <button type="button" disabled={busy || disabled || !file} onClick={() => void upload()} className="btn-primary btn-sm">
            {busy ? 'Saving…' : currentPhoto ? 'Replace photo' : 'Upload photo'}
          </button>
          {children}
          {removeUrl && currentPhoto && (
            <button type="button" disabled={busy || disabled} onClick={() => setConfirmRemoval(true)} className="btn-danger btn-sm">
              Remove photo
            </button>
          )}
        </div>
      </div>
      <ConfirmDialog
        open={confirmRemoval}
        title="Remove photo"
        description="Remove this photo from the platform? This action cannot be undone."
        confirmLabel="Remove photo"
        tone="danger"
        busy={busy}
        onConfirm={() => void remove()}
        onCancel={() => setConfirmRemoval(false)}
      />
    </section>
  )
}
