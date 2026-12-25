import { useEffect, useState } from 'react'
import { authRequest } from '../../lib/auth'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import { manilaToday, read } from './shared'

type Day = { date: string; kind: string; tour_id?: string }
export type CalendarScheduleItem = {
  id: string
  date: string
  time: string
  title: string
  kind: string
  status: string
  detail: string
}
const kinds: Record<string, { name: string; cell: string; swatch: string }> = {
  available: { name: 'Available', cell: 'border-slate-300 bg-white hover:bg-green-50', swatch: 'border-slate-300 bg-white' },
  exclusive: { name: 'Exclusive tour', cell: 'border-forest bg-green-50 text-forest', swatch: 'border-forest bg-green-100' },
  joiners: { name: 'Joiners departure', cell: 'border-amber-700 bg-amber-50 text-amber-950', swatch: 'border-amber-700 bg-amber-100' },
  pending: { name: 'Pending request', cell: 'border-dashed border-amber-700 bg-white text-amber-950', swatch: 'border-dashed border-amber-700 bg-white' },
  blocked: { name: 'Blocked', cell: 'border-red-700 bg-red-50 text-red-900', swatch: 'border-red-700 bg-red-100' },
}
const kindOf = (value?: string) => (value && kinds[value] ? value : 'available')

function Chevron({ direction }: { direction: 'left' | 'right' }) {
  return <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={direction === 'left' ? 'M15 5l-7 7 7 7' : 'M9 5l7 7-7 7'} /></svg>
}

export function GuideCalendar({
  schedules = [],
  className = 'mt-8',
}: {
  schedules?: CalendarScheduleItem[]
  className?: string
}) {
  const today = manilaToday()
  const [month, setMonth] = useState(today.slice(0, 7))
  const [selectedDate, setSelectedDate] = useState(today)
  const [days, setDays] = useState<Day[]>([])
  const [loading, setLoading] = useState(true)
  const [message, setMessage] = useState('')
  const [failed, setFailed] = useState(false)
  const [refreshKey, setRefreshKey] = useState(0)
  const [target, setTarget] = useState<{ date: string; blocked: boolean } | null>(null)
  const [busy, setBusy] = useState(false)
  const [dialogError, setDialogError] = useState('')

  async function refresh() {
    setLoading(true)
    try {
      setDays((await read<{ days: Day[] }>(`/api/v1/guide/calendar/${month}`)).days)
      setFailed(false)
      setMessage('')
      return true
    } catch {
      setFailed(true)
      setMessage('Could not load availability.')
      return false
    } finally { setLoading(false) }
  }
  useEffect(() => { setLoading(true); void refresh() }, [month, refreshKey])

  const count = new Date(Number(month.slice(0, 4)), Number(month.slice(5)), 0).getDate()
  const offset = new Date(`${month}-01T12:00:00`).getDay()
  const monthName = new Date(`${month}-01T12:00:00`).toLocaleString('en-PH', { month: 'long', year: 'numeric' })
  const kindFor = (date: string) => kindOf((days.find(item => item.date === date && item.kind !== 'pending') || days.find(item => item.date === date))?.kind)
  const selectedKind = kindFor(selectedDate)
  const selectedSchedules = schedules
    .filter(item => item.date === selectedDate)
    .sort((a, b) => a.time.localeCompare(b.time))

  function move(delta: number) {
    const next = new Date(Number(month.slice(0, 4)), Number(month.slice(5)) - 1 + delta, 1)
    const nextMonth = `${next.getFullYear()}-${String(next.getMonth() + 1).padStart(2, '0')}`
    setMonth(nextMonth)
    setSelectedDate(`${nextMonth}-01`)
  }
  async function confirm() {
    if (!target) return
    setBusy(true); setDialogError('')
    try {
      await authRequest(`/api/v1/guide/calendar/${target.date}/${target.blocked ? 'unblock' : 'block'}`)
      const notice = `${target.date} is now ${target.blocked ? 'available' : 'blocked'}.`
      setTarget(null)
      if (await refresh()) setMessage(notice)
    } catch (error) { setDialogError(error instanceof Error ? error.message : 'Could not update availability.') }
    finally { setBusy(false) }
  }

  return (
    <section className={`surface-card p-3 sm:p-5 ${className}`} aria-labelledby="calendar-heading">
      <div className="flex items-center justify-between gap-3">
        <div>
          <h2 id="calendar-heading" className="text-lg font-bold text-forest">Availability calendar</h2>
          <p className="mt-1 text-sm text-slate-700">Select a date to review its schedule or update availability. Dates use Philippine time.</p>
        </div>
        <div className="flex gap-2">
          <button type="button" onClick={() => move(-1)} aria-label="Previous month" className="icon-btn"><Chevron direction="left" /></button>
          <button type="button" onClick={() => move(1)} aria-label="Next month" className="icon-btn"><Chevron direction="right" /></button>
        </div>
      </div>
      <p aria-live="polite" className="mt-5 font-bold text-forest">{monthName}</p>
      {message && <p role={failed ? 'alert' : 'status'} aria-live="polite" className={`mt-2 text-sm ${failed ? 'text-red-800' : 'text-forest'}`}>{message}</p>}
      {loading && <p role="status" className="mt-2 text-sm text-slate-700">Loading availability…</p>}
      {failed && (
        <button type="button" onClick={() => setRefreshKey(value => value + 1)} className="mt-2 text-sm font-bold text-red-800 underline underline-offset-2">
          Retry loading availability
        </button>
      )}
      <div className="mt-3 grid grid-cols-7 gap-1 text-center sm:gap-2">
        {['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'].map(day => <span key={day} className="py-2 text-xs font-bold text-slate-700">{day}</span>)}
        {Array.from({ length: offset }, (_, i) => <span key={`offset-${i}`} />)}
        {Array.from({ length: count }, (_, i) => {
          const date = `${month}-${String(i + 1).padStart(2, '0')}`
          const kind = kindFor(date)
          const actionable = date >= today && (kind === 'available' || kind === 'blocked')
          const selected = date === selectedDate
          return (
            <button
              key={date}
              type="button"
              disabled={date < today}
              onClick={() => {
                setSelectedDate(date)
                if (actionable) {
                  setDialogError('')
                  setTarget({ date, blocked: kind === 'blocked' })
                }
              }}
              aria-label={`${date}: ${kinds[kind].name}`}
              aria-pressed={selected}
              className={`relative min-h-11 min-w-0 rounded-lg border p-1 font-semibold tabular-nums disabled:cursor-default ${date < today ? 'opacity-50' : ''} ${selected ? 'ring-2 ring-amber-700 ring-offset-1' : ''} ${kinds[kind].cell}`}
            >
              <span className="block">{i + 1}</span>
              {kind !== 'available' && <span aria-hidden="true" className={`mx-auto mt-1 block h-1.5 w-1.5 rounded-full ${kind === 'blocked' ? 'bg-red-700' : kind === 'joiners' ? 'bg-amber-700' : kind === 'pending' ? 'border border-amber-700 bg-white' : 'bg-forest'}`} />}
            </button>
          )
        })}
      </div>
      <ul className="mt-5 flex flex-wrap gap-x-5 gap-y-2 text-xs text-slate-800" aria-label="Calendar key">
        {Object.entries(kinds).map(([key, item]) => <li key={key} className="flex items-center gap-2"><span aria-hidden="true" className={`h-4 w-4 rounded border-2 ${item.swatch}`} />{item.name}</li>)}
      </ul>
      <div className="mt-6 border-t border-slate-200 pt-4">
        <h3 className="font-bold text-forest">Selected date: <span className="tabular-nums">{selectedDate}</span></h3>
        {selectedSchedules.length ? (
          <ul className="mt-2 divide-y divide-slate-200 text-sm">
            {selectedSchedules.map(item => (
              <li key={item.id} className="flex flex-col gap-1 py-3 sm:flex-row sm:items-start sm:justify-between sm:gap-4">
                <div className="min-w-0">
                  <p className="font-semibold text-slate-900">{item.title}</p>
                  <p className="mt-1 text-slate-600">{item.time} · {item.detail}</p>
                </div>
                <span className="text-xs font-semibold text-slate-700">{kinds[kindOf(item.kind)].name} · {item.status.replaceAll('_', ' ')}</span>
              </li>
            ))}
          </ul>
        ) : (
          <p className="mt-2 text-sm text-slate-700">
            {selectedKind === 'available' ? 'This date is open for requests.' : selectedKind === 'blocked' ? 'This date is blocked.' : 'No booking details are available for this date.'}
          </p>
        )}
      </div>
      <ConfirmDialog
        open={!!target}
        title={target ? `${target.blocked ? 'Unblock' : 'Block'} ${target.date}?` : ''}
        description={target?.blocked ? 'Tourists will be able to request this date again.' : 'Tourists will not be able to request or join a tour on this date. Existing confirmed tours are not affected.'}
        confirmLabel={target?.blocked ? 'Unblock date' : 'Block date'}
        busy={busy}
        error={dialogError}
        onConfirm={() => void confirm()}
        onCancel={() => setTarget(null)}
      />
    </section>
  )
}
