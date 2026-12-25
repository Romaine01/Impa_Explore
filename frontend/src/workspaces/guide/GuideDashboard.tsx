import { useEffect, useMemo, useState } from 'react'
import { Link, useOutletContext } from 'react-router-dom'
import type { Account } from '../../lib/auth'
import { GuideCalendar, type CalendarScheduleItem } from '../booking/GuideCalendar'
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
import { label, manilaToday, read, type Booking, type Departure } from '../booking/shared'

type UpcomingItem =
  | { kind: 'booking'; id: string; date: string; time: string; title: string; detail: string; status: string }
  | { kind: 'departure'; id: string; date: string; time: string; title: string; detail: string; status: string }

const activeStatuses = new Set(['pending', 'accepted_awaiting_payment', 'confirmed'])
const experienceName = (slug: string) => label(slug.replaceAll('-', '_'))

function statusTone(status: string): DashboardTone {
  if (status === 'confirmed' || status === 'completed' || status === 'open') return 'success'
  if (status === 'pending' || status === 'accepted_awaiting_payment' || status === 'full') return 'warning'
  if (status === 'declined' || status === 'cancelled') return 'danger'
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

function makeCalendarSchedules(bookings: Booking[], departures: Departure[], today: string): CalendarScheduleItem[] {
  const departureIds = new Set(departures.map(item => item.id))
  const bookingItems = bookings
    .filter(item => item.date >= today && activeStatuses.has(item.status) && (!item.departure_id || !departureIds.has(item.departure_id)))
    .map(item => ({
      id: `booking-${item.id}`,
      date: item.date,
      time: item.time,
      title: item.experience_title,
      kind: item.tour_type === 'exclusive' ? 'exclusive' : 'joiners',
      status: item.status,
      detail: `${item.participants} participant${item.participants === 1 ? '' : 's'}`,
    }))
  const departureItems = departures
    .filter(item => item.date >= today && ['open', 'full'].includes(item.status))
    .map(item => ({
      id: `departure-${item.id}`,
      date: item.date,
      time: item.time,
      title: experienceName(item.experience_slug),
      kind: 'joiners',
      status: item.status,
      detail: `${item.confirmed_seats} confirmed · ${item.held_seats} held · ${item.remaining_seats} remaining of ${item.maximum_participants}`,
    }))
  return [...bookingItems, ...departureItems]
}

function upcomingItems(bookings: Booking[], departures: Departure[], today: string): UpcomingItem[] {
  const departureIds = new Set(departures.map(item => item.id))
  const bookingItems: UpcomingItem[] = bookings
    .filter(item => item.date >= today && item.status === 'confirmed' && (!item.departure_id || !departureIds.has(item.departure_id)))
    .map(item => ({
      kind: 'booking',
      id: item.id,
      date: item.date,
      time: item.time,
      title: item.experience_title,
      detail: `${label(item.tour_type)} tour · ${item.participants} participant${item.participants === 1 ? '' : 's'}`,
      status: item.status,
    }))
  const departureItems: UpcomingItem[] = departures
    .filter(item => item.date >= today && ['open', 'full'].includes(item.status))
    .map(item => ({
      kind: 'departure',
      id: item.id,
      date: item.date,
      time: item.time,
      title: experienceName(item.experience_slug),
      detail: `${item.confirmed_seats} confirmed · ${item.held_seats} held · ${item.remaining_seats} remaining of ${item.maximum_participants}`,
      status: item.status,
    }))
  return [...bookingItems, ...departureItems]
    .sort((a, b) => `${a.date} ${a.time}`.localeCompare(`${b.date} ${b.time}`))
}

function RequestRow({ item }: { item: Booking }) {
  return (
    <DashboardRow>
      <div className="min-w-0">
        <p className="font-semibold text-slate-900">{item.experience_title}</p>
        <p className="mt-1 text-sm text-slate-600">
          {scheduleLabel(item.date, item.time)} · {label(item.tour_type)} · {item.participants} participant{item.participants === 1 ? '' : 's'}
        </p>
      </div>
      <DashboardStatus tone="warning">Pending request</DashboardStatus>
    </DashboardRow>
  )
}

export default function GuideDashboard() {
  const account = useOutletContext<Account>()
  const [bookings, setBookings] = useState<Booking[]>([])
  const [departures, setDepartures] = useState<Departure[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [refreshKey, setRefreshKey] = useState(0)

  useEffect(() => {
    let active = true
    setLoading(true)
    Promise.all([
      read<{ data: Booking[] }>('/api/v1/guide/bookings'),
      read<{ data: Departure[] }>('/api/v1/guide/departures'),
    ])
      .then(([bookingResult, departureResult]) => {
        if (!active) return
        setBookings(bookingResult.data)
        setDepartures(departureResult.data)
        setError('')
      })
      .catch(cause => {
        if (active) setError(cause instanceof Error ? cause.message : 'Could not load guide bookings and departures.')
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => { active = false }
  }, [refreshKey])

  const today = manilaToday()
  const pending = useMemo(() => bookings.filter(item => item.status === 'pending'), [bookings])
  const paymentChecks = useMemo(
    () => bookings.filter(item => item.external_payments?.some(payment => payment.verification_status === 'awaiting_guide_verification')),
    [bookings],
  )
  const schedule = useMemo(() => makeCalendarSchedules(bookings, departures, today), [bookings, departures, today])
  const upcoming = useMemo(() => upcomingItems(bookings, departures, today), [bookings, departures, today])
  const visibleUpcoming = upcoming.slice(0, 5)
  const completedCount = bookings.filter(item => item.status === 'completed').length
  const firstName = account.name.trim().split(/\s+/)[0] || 'guide'

  return (
    <section className="space-y-6">
      <DashboardHeading
        title={`Good day, ${firstName}`}
        description="Review booking requests, upcoming departures, and your availability."
        actions={
          <>
            <Link to="/guide/bookings" className="btn-primary btn-sm">Open bookings</Link>
            <Link to="/guide/profile" className="btn-secondary btn-sm">My profile</Link>
          </>
        }
      />

      {error && <DashboardError message={error} onRetry={() => setRefreshKey(value => value + 1)} />}

      {loading ? (
        <DashboardLoading label="Loading guide booking summaries" />
      ) : (
        <DashboardMetricGrid>
          <DashboardMetric label="Pending requests" value={error ? 'Not loaded' : pending.length} />
          <DashboardMetric label="Confirmed bookings" value={error ? 'Not loaded' : bookings.filter(item => item.status === 'confirmed').length} />
          <DashboardMetric label="Upcoming tours" value={error ? 'Not loaded' : upcoming.length} />
          <DashboardMetric label="Completed tours" value={error ? 'Not loaded' : completedCount} />
        </DashboardMetricGrid>
      )}

      <div className="grid gap-5 xl:grid-cols-[minmax(0,1.35fr)_minmax(18rem,0.85fr)]">
        <GuideCalendar schedules={schedule} className="self-start" />

        <div className="space-y-5">
          <DashboardPanel
            title="Requests needing action"
            description="Review new requests before their response deadlines."
            action={<Link to="/guide/bookings" className="text-sm font-bold text-forest underline underline-offset-2">All bookings</Link>}
          >
            {loading ? (
              <div role="status" aria-label="Loading booking requests" className="space-y-3">
                <div className="skeleton-block h-14 w-full" />
                <div className="skeleton-block h-14 w-full" />
              </div>
            ) : error ? (
              <p className="text-sm text-slate-700">Booking requests are unavailable until the request succeeds.</p>
            ) : pending.length ? (
              <div>
                {pending.slice(0, 4).map(item => <RequestRow key={item.id} item={item} />)}
              </div>
            ) : (
              <DashboardEmpty title="No pending requests" description="New tourist booking requests will appear here." />
            )}
          </DashboardPanel>

          <DashboardPanel
            title="Payment checks"
            description="Tourists report external payments; review the reported details in Bookings."
            action={<Link to="/guide/bookings" className="text-sm font-bold text-forest underline underline-offset-2">Open bookings</Link>}
          >
            {loading ? (
              <div role="status" aria-label="Loading payment checks" className="skeleton-block h-12 w-full" />
            ) : error ? (
              <p className="text-sm text-slate-700">Payment checks are unavailable until the request succeeds.</p>
            ) : paymentChecks.length ? (
              <div>
                {paymentChecks.slice(0, 3).map(item => (
                  <DashboardRow key={item.id}>
                    <div className="min-w-0">
                      <p className="font-semibold text-slate-900">{item.experience_title}</p>
                      <p className="mt-1 text-sm text-slate-600">{scheduleLabel(item.date, item.time)}</p>
                    </div>
                    <DashboardStatus tone="warning">Verify reported payment</DashboardStatus>
                  </DashboardRow>
                ))}
              </div>
            ) : (
              <DashboardEmpty title="No payment checks" description="Payments reported by tourists and awaiting your verification will appear here." />
            )}
          </DashboardPanel>

          <DashboardPanel title="Recent notifications">
            <NotificationsFeed compact limit={3} workspaceRole="guide" />
          </DashboardPanel>
        </div>
      </div>

      <DashboardPanel
        title="Upcoming schedule"
        description="Confirmed tours and open Joiners departures, ordered by date."
        action={<Link to="/guide/bookings" className="text-sm font-bold text-forest underline underline-offset-2">Manage schedule</Link>}
      >
        {loading ? (
          <div role="status" aria-label="Loading upcoming schedule" className="space-y-3">
            <div className="skeleton-block h-14 w-full" />
            <div className="skeleton-block h-14 w-full" />
          </div>
        ) : error ? (
          <p className="text-sm text-slate-700">Your upcoming schedule is unavailable until the request succeeds.</p>
        ) : visibleUpcoming.length ? (
          <div>
            {visibleUpcoming.map(item => (
              <DashboardRow key={`${item.kind}-${item.id}`}>
                <div className="min-w-0">
                  <p className="font-semibold text-slate-900">{item.title}</p>
                  <p className="mt-1 text-sm text-slate-600">{scheduleLabel(item.date, item.time)} · {item.kind === 'departure' ? 'Joiners departure' : item.detail}</p>
                  {item.kind === 'departure' && <p className="mt-1 text-sm text-slate-600">{item.detail}</p>}
                </div>
                <DashboardStatus tone={statusTone(item.status)}>{label(item.status)}</DashboardStatus>
              </DashboardRow>
            ))}
          </div>
        ) : (
          <DashboardEmpty title="No upcoming tours" description="Confirmed bookings and open Joiners departures will appear here." />
        )}
      </DashboardPanel>
    </section>
  )
}
