import { useEffect, useState } from 'react'
import { useParams } from 'react-router-dom'
import { authRequest, currentAccount } from '../lib/auth'
import ConfirmDialog from './ConfirmDialog'
import { StarDisplay } from '../workspaces/TouristReviewsWorkspace'
import { manilaDateTime } from '../workspaces/booking/shared'

type PublicReview = {
  id?: string
  rating: number
  comment: string
  tourist_name?: string
  experience_title?: string
  experience_slug?: string
  created_at?: string
  edited?: boolean
}

type RatingSummary = {
  average_rating: number | null
  review_count: number
}

export default function VerifiedReviews() {
  const { slug } = useParams()
  const [reviews, setReviews] = useState<PublicReview[]>([])
  const [summary, setSummary] = useState<RatingSummary>({ average_rating: null, review_count: 0 })
  const [found, setFound] = useState(false)
  const [signedIn, setSignedIn] = useState(false)
  const [reporting, setReporting] = useState<PublicReview | null>(null)
  const [busy, setBusy] = useState(false)
  const [dialogError, setDialogError] = useState('')
  const [notice, setNotice] = useState('')

  useEffect(() => {
    currentAccount().then(acc => setSignedIn(!!acc && acc.email_verified)).catch(() => {})
  }, [])

  useEffect(() => {
    if (!slug) return
    const controller = new AbortController()
    setFound(false)
    fetch(`/api/v1/guides/${encodeURIComponent(slug)}`, { signal: controller.signal })
      .then(r => (r.ok ? r.json() : null))
      .then((result: { data?: unknown; reviews?: PublicReview[]; rating_summary?: RatingSummary } | null) => {
        if (!result) return
        setFound(true)
        if (result.reviews) setReviews(result.reviews)
        if (result.rating_summary) setSummary(result.rating_summary)
      })
      .catch(() => {})
    return () => controller.abort()
  }, [slug])

  async function reportReview(reason: string) {
    if (!reporting?.id) return
    setBusy(true); setDialogError('')
    try {
      await authRequest(`/api/v1/reviews/${encodeURIComponent(reporting.id)}/report`, { reason })
      setReporting(null)
      setNotice('Review report submitted for moderator review.')
    } catch (failure) {
      setDialogError(failure instanceof Error ? failure.message : 'Could not report review.')
    } finally {
      setBusy(false)
    }
  }

  if (!found) return null

  return (
    <section className="mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-14" aria-labelledby="client-experiences-heading">
      <div className="flex flex-wrap items-baseline justify-between gap-4">
        <div>
          <h2 id="client-experiences-heading" className="section-heading">Client experiences</h2>
          <p className="mt-2 text-sm text-slate-700">Verified reviews submitted by tourists after completed bookings.</p>
        </div>
        {summary.review_count > 0 && summary.average_rating !== null && (
          <div className="flex items-center gap-3 rounded-2xl border border-green-900/10 bg-white px-4 py-3">
            <StarDisplay rating={Math.round(summary.average_rating)} />
            <span className="font-bold text-forest tabular-nums">{summary.average_rating.toFixed(1)} / 5</span>
            <span className="text-xs text-slate-600 tabular-nums">({summary.review_count} verified {summary.review_count === 1 ? 'review' : 'reviews'})</span>
          </div>
        )}
      </div>

      {notice && <p role="status" aria-live="polite" className="mt-4 text-sm font-semibold text-forest">{notice}</p>}

      {reviews.length === 0 ? (
        <p className="surface-card mt-7 p-6 text-sm text-slate-700">No verified completed-booking reviews have been published for this guide yet.</p>
      ) : (
        <div className="mt-7 grid gap-5 md:grid-cols-2">
          {reviews.map((review, index) => (
            <blockquote key={review.id || index} className="surface-card p-6">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <StarDisplay rating={review.rating} />
                  <span className="text-sm font-bold text-forest tabular-nums">{review.rating} / 5</span>
                </div>
                {review.created_at && (
                  <span className="text-xs text-slate-600">{manilaDateTime(review.created_at)}{review.edited ? ' · Edited' : ''}</span>
                )}
              </div>
              <p className="mt-3 whitespace-pre-line text-sm text-slate-800">{review.comment}</p>
              <footer className="mt-4 flex flex-wrap items-center justify-between gap-2 text-xs text-slate-600">
                <span>
                  {review.tourist_name || 'Verified Traveler'}
                  {review.experience_title ? ` · ${review.experience_title}` : review.experience_slug ? ` · ${review.experience_slug}` : ''}
                </span>
                {signedIn && review.id && (
                  <button
                    type="button"
                    onClick={() => { setDialogError(''); setReporting(review) }}
                    className="font-semibold text-slate-700 underline"
                  >
                    Report review
                  </button>
                )}
              </footer>
            </blockquote>
          ))}
        </div>
      )}

      <ConfirmDialog
        open={!!reporting}
        title="Report inappropriate review"
        description="Explain why this review violates platform standards (for example, abusive content or personal data disclosure)."
        confirmLabel="Submit report"
        reasonLabel="Report details"
        minReasonLength={10}
        busy={busy}
        error={dialogError}
        onConfirm={reason => void reportReview(reason)}
        onCancel={() => setReporting(null)}
      />
    </section>
  )
}
