import { useEffect, useMemo, useState } from 'react'
import { Link, useOutletContext } from 'react-router-dom'
import type { Account } from '../../lib/auth'
import { readFavorites } from '../../lib/favorites'
import { TOURIST_PATHS } from '../../lib/navigation'
import { listGuideFavorites } from '../../lib/guideFavorites'
import { NotificationsFeed } from '../shared/NotificationsFeed'
import {
  DashboardEmpty,
  DashboardError,
  DashboardHeading,
  DashboardLoading,
  DashboardMetric,
  DashboardMetricGrid,
  DashboardPanel,
  DashboardRow,
  DashboardStatus,
  type DashboardTone,
} from '../shared/DashboardPrimitives'
import { label, manilaToday, read, type Booking } from '../booking/shared'

const activeStatuses = new Set(['pending', 'accepted_awaiting_payment', 'confirmed'])
const recentStatuses = new Set(['completed', 'declined', 'cancelled', 'expired'])

function statusTone(status: string): DashboardTone {
  if (status === 'confirmed' || status === 'completed') return 'success'
  if (status === 'pending' || status === 'accepted_awaiting_payment') return 'warning'
  if (status === 'declined') return 'danger'
  return 'neutral'
}

function scheduleLabel(date: string, time: string) {
  const [year, month, day] = date.split('-').map(Number)
  if (!year || !month || !day) return `${date} ${time}`.trim()
  const formattedDate = new Date(year, month - 1, day, 12).toLocaleDateString('en-PH', {
    month: 'short',
    day: 'numeric',
    year: 'numeric',
  })
  return `${formattedDate}${time ? ` · ${time}` : ''}`
}

function BookingRow({ item }: { item: Booking }) {
  return (
    <DashboardRow>
      <div className="min-w-0">
        <p className="font-semibold text-slate-900">{item.experience_title}</p>
        <p className="mt-1 text-sm text-slate-600">
          {scheduleLabel(item.date, item.time)} · {label(item.tour_type)} tour · Guide: {item.guide_name}
        </p>
      </div>
      <DashboardStatus tone={statusTone(item.status)}>{label(item.status)}</DashboardStatus>
    </DashboardRow>
  )
}

export default function TouristDashboard() {
  const account = useOutletContext<Account>()
  const [bookings, setBookings] = useState<Booking[]>([])
  const [favorites, setFavorites] = useState(() => readFavorites())
  const [savedGuides, setSavedGuides] = useState<number | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [refreshKey, setRefreshKey] = useState(0)

  useEffect(() => {
    let active = true
    setLoading(true)
    read<{ data: Booking[] }>('/api/v1/tourist/bookings')
      .then(result => {
        if (active) {
          setBookings(result.data)
          setError('')
        }
      })
      .catch(cause => {
        if (active) setError(cause instanceof Error ? cause.message : 'Could not load your bookings.')
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => { active = false }
  }, [refreshKey])

  useEffect(() => {
    function syncFavorites() {
      setFavorites(readFavorites())
    }
    window.addEventListener('storage', syncFavorites)
    return () => window.removeEventListener('storage', syncFavorites)
  }, [])

  useEffect(() => {
    listGuideFavorites().then(items => setSavedGuides(items.length)).catch(() => setSavedGuides(null))
  }, [])

  const today = manilaToday()
  const upcoming = useMemo(
    () => bookings
      .filter(item => item.date >= today && activeStatuses.has(item.status))
      .sort((a, b) => `${a.date} ${a.time}`.localeCompare(`${b.date} ${b.time}`)),
    [bookings, today],
  )
  const visibleUpcoming = upcoming.slice(0, 3)
  const recent = useMemo(
    () => bookings
      .filter(item => item.date < today || recentStatuses.has(item.status))
      .sort((a, b) => `${b.date} ${b.time}`.localeCompare(`${a.date} ${a.time}`))
      .slice(0, 2),
    [bookings, today],
  )
  const pendingCount = bookings.filter(item => item.status === 'pending').length
  const savedDestinations = favorites.filter(item => item.kind === 'destinations').length
  const firstName = account.name.trim().split(/\s+/)[0] || 'traveler'

  return (
    <section className="space-y-6">
      <DashboardHeading
        title={`Welcome back, ${firstName}`}
        description="Plan your next visit and keep your bookings close."
        actions={<Link to={TOURIST_PATHS.bookings} className="btn-secondary btn-sm">My bookings</Link>}
      />

      {error && <DashboardError message={error} onRetry={() => setRefreshKey(value => value + 1)} />}

      {loading ? (
        <DashboardLoading label="Loading your booking summaries" />
      ) : (
        <DashboardMetricGrid>
          <DashboardMetric label="Upcoming bookings" value={error ? 'Not loaded' : upcoming.length} />
          <DashboardMetric label="Pending requests" value={error ? 'Not loaded' : pendingCount} />
          <DashboardMetric label="Saved destinations" value={savedDestinations} />
          <DashboardMetric label="Favorite guides" value={savedGuides ?? 'Not loaded'} />
        </DashboardMetricGrid>
      )}

      <div className="grid gap-5 xl:grid-cols-[minmax(0,1.35fr)_minmax(18rem,0.85fr)]">
        <div className="space-y-5">
          <DashboardPanel
            title="Upcoming bookings"
            description="Check the date, guide, and current status of your next tours."
            action={<Link to={TOURIST_PATHS.bookings} className="text-sm font-bold text-forest underline underline-offset-2">View all</Link>}
          >
            {loading ? (
              <div role="status" aria-label="Loading upcoming bookings" className="space-y-3">
                <div className="skeleton-block h-14 w-full" />
                <div className="skeleton-block h-14 w-full" />
              </div>
            ) : error ? (
              <p className="text-sm text-slate-700">Your bookings are unavailable until the request succeeds.</p>
            ) : upcoming.length ? (
              <div>{visibleUpcoming.map(item => <BookingRow key={item.id} item={item} />)}</div>
            ) : (
              <DashboardEmpty
                title="No upcoming bookings"
                description="Explore published guided tours when you are ready to plan a visit."
                action={<Link to={TOURIST_PATHS.tours} className="btn-primary btn-sm">Explore guided tours</Link>}
              />
            )}
          </DashboardPanel>

          <DashboardPanel
            title="Recent bookings"
            description="Past and recently updated bookings remain easy to find."
            action={<Link to={TOURIST_PATHS.bookings} className="text-sm font-bold text-forest underline underline-offset-2">Open bookings</Link>}
          >
            {loading ? (
              <div role="status" aria-label="Loading recent bookings" className="skeleton-block h-14 w-full" />
            ) : error ? (
              <p className="text-sm text-slate-700">Recent bookings could not be loaded.</p>
            ) : recent.length ? (
              <div>{recent.map(item => <BookingRow key={item.id} item={item} />)}</div>
            ) : (
              <DashboardEmpty title="No recent bookings" description="Completed or past tour records will appear here." />
            )}
          </DashboardPanel>
        </div>

        <div className="space-y-5">
          <DashboardPanel title="Plan your visit" description="Open a Tourist Workspace destination for each next step.">
            <div className="grid gap-2">
              <Link to={TOURIST_PATHS.guides} className="btn-primary w-full">Find guides</Link>
              <Link to={TOURIST_PATHS.tours} className="btn-primary w-full">Explore guided tours</Link>
              <Link to={TOURIST_PATHS.experiences} className="btn-secondary w-full">Browse experiences</Link>
              <Link to={TOURIST_PATHS.createExperience} className="btn-secondary w-full">Share an experience</Link>
            </div>
          </DashboardPanel>

          <DashboardPanel
            title="Saved listings"
            description="Your saved destinations and guides stay together for trip planning."
            action={<Link to={TOURIST_PATHS.favorites} className="text-sm font-bold text-forest underline underline-offset-2">Open favorites</Link>}
          >
            <dl className="grid grid-cols-2 gap-3">
              <div className="rounded-lg bg-paper-subtle p-3">
                <dt className="text-xs font-semibold text-slate-600">Destinations</dt>
                <dd className="mt-1 font-bold tabular-nums text-forest">{savedDestinations}</dd>
              </div>
              <div className="rounded-lg bg-paper-subtle p-3">
                <dt className="text-xs font-semibold text-slate-600">Guides</dt>
                <dd className="mt-1 font-bold tabular-nums text-forest">{savedGuides ?? 'Not loaded'}</dd>
              </div>
            </dl>
          </DashboardPanel>

          <DashboardPanel title="Recent notifications">
            <NotificationsFeed compact limit={3} workspaceRole="tourist" />
          </DashboardPanel>
        </div>
      </div>
    </section>
  )
}
