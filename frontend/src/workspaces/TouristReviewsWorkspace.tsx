import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { authRequest } from '../lib/auth'
import { manilaDateTime, read } from './booking/shared'

type ReviewItem = {
  id: string
  booking_id: string
  guide_slug: string
  guide_name: string
  experience_slug: string
  experience_title: string
  rating: number
  comment: string
  status: string
  edit_count: number
  can_edit: boolean
  editable_until?: string
  created_at?: string
}

type EligibleBooking = {
  booking_id: string
  experience_title: string
  guide_name: string
  date: string
}

export function StarDisplay({ rating }: { rating: number }) {
  return (
    <span className="inline-flex items-center gap-0.5 text-forest" aria-label={`${rating} out of 5 stars`}>
      {[1, 2, 3, 4, 5].map(star => (
        <svg key={star} width="16" height="16" viewBox="0 0 24 24" fill={star <= rating ? '#CA8A04' : 'none'} stroke={star <= rating ? '#CA8A04' : '#94a3b8'} strokeWidth="2" aria-hidden="true">
          <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
        </svg>
      ))}
    </span>
  )
}

function StarPicker({ value, onChange }: { value: number; onChange: (rating: number) => void }) {
  return (
    <div className="mt-2 flex gap-1" role="radiogroup" aria-label="Star rating">
      {[1, 2, 3, 4, 5].map(star => (
        <button
          key={star}
          type="button"
          role="radio"
          aria-checked={value === star}
          aria-label={`${star} star${star > 1 ? 's' : ''}`}
          onClick={() => onChange(star)}
          className={`inline-flex h-11 w-11 items-center justify-center rounded-xl border ${value >= star ? 'border-forest bg-green-50' : 'border-slate-300 bg-white'}`}
        >
          <svg width="20" height="20" viewBox="0 0 24 24" fill={value >= star ? '#CA8A04' : 'none'} stroke={value >= star ? '#CA8A04' : '#64748b'} strokeWidth="2" aria-hidden="true">
            <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
          </svg>
        </button>
      ))}
    </div>
  )
}

export default function TouristReviewsWorkspace() {
  const [reviews, setReviews] = useState<ReviewItem[]>([])
  const [eligible, setEligible] = useState<EligibleBooking[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [busy, setBusy] = useState(false)

  const [selectedBooking, setSelectedBooking] = useState('')
  const [editingId, setEditingId] = useState('')
  const [rating, setRating] = useState(5)
  const [comment, setComment] = useState('')

  async function load() {
    try {
      const res = await read<{ reviews: ReviewItem[]; eligible_bookings: EligibleBooking[] }>('/api/v1/tourist/reviews')
      setReviews(res.reviews)
      setEligible(res.eligible_bookings)
      if (res.eligible_bookings.length && !selectedBooking) {
        setSelectedBooking(res.eligible_bookings[0].booking_id)
      }
      setError('')
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not load your reviews.')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { void load() }, [])

  async function submitNew(event: React.FormEvent) {
    event.preventDefault()
    if (!selectedBooking) return
    setBusy(true); setError(''); setNotice('')
    try {
      await authRequest('/api/v1/tourist/reviews', { booking_id: selectedBooking, rating, comment })
      setComment('')
      setRating(5)
      setSelectedBooking('')
      setNotice('Your verified review is now published on the guide’s profile.')
      await load()
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not submit review.')
    } finally {
      setBusy(false)
    }
  }

  async function submitEdit(event: React.FormEvent) {
    event.preventDefault()
    if (!editingId) return
    setBusy(true); setError(''); setNotice('')
    try {
      await authRequest(`/api/v1/tourist/reviews/${encodeURIComponent(editingId)}`, { rating, comment }, 'PUT')
      setEditingId('')
      setComment('')
      setNotice('Your review was updated.')
      await load()
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : 'Could not update review.')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="mt-8 space-y-8">
      {error && <p role="alert" className="rounded-xl bg-white p-4 text-sm text-red-800">{error}</p>}
      {notice && <p role="status" aria-live="polite" className="rounded-xl bg-white p-4 text-sm font-semibold text-forest">{notice}</p>}
      {loading && <p role="status" className="rounded-2xl bg-white p-6 text-slate-700">Loading your completed tours and reviews…</p>}

      {!loading && eligible.length > 0 && !editingId && (
        <section className="rounded-2xl bg-white p-6">
          <h2 className="text-2xl font-bold text-forest">Write a review for a completed tour</h2>
          <p className="mt-2 text-sm text-slate-700">Only completed bookings verified by your guide are eligible for one review.</p>
          <form onSubmit={submitNew} className="mt-5 space-y-4">
            <label className="field-label">
              Completed tour
              <select required value={selectedBooking} onChange={e => setSelectedBooking(e.target.value)} className="field-input">
                {eligible.map(b => (
                  <option key={b.booking_id} value={b.booking_id}>
                    {b.experience_title} · Guide: {b.guide_name} ({b.date})
                  </option>
                ))}
              </select>
            </label>
            <div>
              <span className="field-label">Your rating ({rating} / 5)</span>
              <StarPicker value={rating} onChange={setRating} />
            </div>
            <label className="field-label">
              Your experience (10 to 1,500 characters)
              <textarea required minLength={10} maxLength={1500} rows={4} value={comment} onChange={e => setComment(e.target.value)} className="field-input" placeholder="Share accurate details about the trail, guide coordination, and experience." />
            </label>
            <button disabled={busy} className="btn-primary">{busy ? 'Publishing…' : 'Publish verified review'}</button>
          </form>
        </section>
      )}

      {editingId && (
        <section className="rounded-2xl bg-white p-6">
          <h2 className="text-2xl font-bold text-forest">Edit your review</h2>
          <form onSubmit={submitEdit} className="mt-5 space-y-4">
            <div>
              <span className="field-label">Updated rating ({rating} / 5)</span>
              <StarPicker value={rating} onChange={setRating} />
            </div>
            <label className="field-label">
              Updated feedback (10 to 1,500 characters)
              <textarea required minLength={10} maxLength={1500} rows={4} value={comment} onChange={e => setComment(e.target.value)} className="field-input" />
            </label>
            <div className="flex flex-wrap gap-3">
              <button type="button" onClick={() => { setEditingId(''); setComment('') }} className="btn-secondary">Cancel</button>
              <button disabled={busy} className="btn-primary">{busy ? 'Saving…' : 'Save review'}</button>
            </div>
          </form>
        </section>
      )}

      {!loading && eligible.length === 0 && reviews.length === 0 && (
        <div className="rounded-2xl bg-white p-8 text-slate-700">
          <p>You don’t have any completed tours ready to review yet. Once a guide marks your confirmed tour completed, you can share your rating here.</p>
          <Link to="/tourist/bookings" className="mt-4 inline-block font-semibold text-forest underline">View My Bookings</Link>
        </div>
      )}

      {reviews.length > 0 && (
        <section className="space-y-4">
          <h2 className="text-2xl font-bold text-forest">Your submitted reviews</h2>
          <div className="grid gap-4">
            {reviews.map(item => (
              <article key={item.id} className="rounded-2xl border border-green-900/10 bg-white p-6">
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div>
                    <h3 className="text-lg font-bold text-forest">{item.experience_title}</h3>
                    <p className="mt-1 text-sm text-slate-700">
                      Guide: <Link to={`/guides/${encodeURIComponent(item.guide_slug)}`} className="font-semibold text-forest underline">{item.guide_name}</Link>
                      {item.created_at ? ` · Submitted ${manilaDateTime(item.created_at)}` : ''}
                      {item.edit_count > 0 ? ' · Edited' : ''}
                    </p>
                  </div>
                  <div className="flex items-center gap-3">
                    <StarDisplay rating={item.rating} />
                    <span className="rounded-full bg-green-50 px-3 py-1 text-xs font-bold text-forest">{item.status}</span>
                  </div>
                </div>
                <p className="mt-3 whitespace-pre-line text-sm text-slate-800">{item.comment}</p>
                {item.can_edit && !editingId && (
                  <button
                    type="button"
                    onClick={() => {
                      setEditingId(item.id)
                      setRating(item.rating)
                      setComment(item.comment)
                    }}
                    className="btn-secondary btn-sm mt-4"
                  >
                    Edit review
                  </button>
                )}
              </article>
            ))}
          </div>
        </section>
      )}
    </div>
  )
}
