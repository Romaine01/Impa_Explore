import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { authRequest } from '../../lib/auth'
import { safeReturnPath } from '../../lib/navigation'

export type NotificationItem = {
  _id: string
  title: string
  message: string
  kind?: string
  status: string
  read_at?: unknown
  link?: string
}

export function BellIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" />
      <path d="M13.73 21a2 2 0 0 1-3.46 0" />
    </svg>
  )
}

export function NotificationsFeed({
  compact = false,
  adminOnlyLinks = false,
  limit = 8,
  workspaceRole,
  onUnreadChange,
}: {
  compact?: boolean
  adminOnlyLinks?: boolean
  limit?: number
  workspaceRole?: 'tourist' | 'guide'
  onUnreadChange?: (count: number) => void
}) {
  const [items, setItems] = useState<NotificationItem[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)

  async function load() {
    try {
      const response = await fetch('/api/v1/notifications', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      if (!response.ok) throw new Error('Could not load notifications.')
      const result = await response.json() as { data: NotificationItem[]; unread_count?: number }
      setItems(result.data)
      const count = typeof result.unread_count === 'number' ? result.unread_count : result.data.filter(i => !i.read_at).length
      onUnreadChange?.(count)
      setError('')
    } catch {
      setError('Could not load notifications.')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { void load() }, [])

  async function toggleRead(id: string, read: boolean) {
    try {
      await authRequest(`/api/v1/notifications/${encodeURIComponent(id)}/${read ? 'read' : 'unread'}`)
      const next = items.map(item => item._id === id ? { ...item, read_at: read ? new Date().toISOString() : null } : item)
      setItems(next)
      onUnreadChange?.(next.filter(i => !i.read_at).length)
    } catch {
      setError('Could not update notification status.')
    }
  }

  async function markAllRead() {
    setBusy(true)
    try {
      await authRequest('/api/v1/notifications/read-all')
      const stamp = new Date().toISOString()
      const next = items.map(item => ({ ...item, read_at: item.read_at || stamp }))
      setItems(next)
      onUnreadChange?.(0)
    } catch {
      setError('Could not mark notifications as read.')
    } finally {
      setBusy(false)
    }
  }

  const unreadCount = items.filter(i => !i.read_at).length
  const shown = compact ? items.slice(0, Math.max(0, limit)) : items

  return (
    <section className={compact ? '' : 'mt-8 rounded-2xl bg-white p-6'} aria-label="Notification history">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <h2 className={compact ? 'font-bold text-forest' : 'text-2xl font-bold text-forest'}>Notifications</h2>
          {unreadCount > 0 && (
            <span className="rounded-full bg-forest px-2.5 py-0.5 text-xs font-bold text-white tabular-nums">{unreadCount} unread</span>
          )}
        </div>
        {unreadCount > 0 && (
          <button type="button" disabled={busy} onClick={() => void markAllRead()} className="text-xs font-bold text-forest underline">
            Mark all as read
          </button>
        )}
      </div>

      {error && <p role="alert" className="mt-3 text-sm text-red-800">{error}</p>}
      {loading && <p role="status" className="mt-3 text-sm text-slate-700">Loading notifications…</p>}
      {!loading && shown.length === 0 && !error && (
        <p className="mt-3 text-sm text-slate-600">No notifications yet. Booking, payment, completion, and safety updates appear here.</p>
      )}

      {shown.length > 0 && (
        <ul className={`mt-3 divide-y divide-slate-100 ${compact ? 'max-h-80 overflow-y-auto' : ''}`}>
          {shown.map(item => {
            const link = item.link && adminOnlyLinks
              ? safeReturnPath(item.link, 'admin')
              : item.link && workspaceRole
                ? safeReturnPath(item.link, workspaceRole)
                : item.link
            return (
              <li key={item._id} className={`py-3 text-sm ${!item.read_at ? 'rounded-lg bg-green-50/60 px-3' : ''}`}>
                <div className="flex items-start justify-between gap-2">
                  <p className="font-semibold text-forest">{item.title}</p>
                  <span className="shrink-0 text-xs text-slate-600">Email: {item.status}</span>
                </div>
                <p className="mt-1 text-slate-700">{item.message}</p>
                <div className="mt-2 flex flex-wrap gap-3 text-xs">
                  {link && <Link to={link} className="font-bold text-forest underline">Open details</Link>}
                  <button type="button" onClick={() => void toggleRead(item._id, !item.read_at)} className="font-semibold text-slate-700 underline">
                    {item.read_at ? 'Mark unread' : 'Mark read'}
                  </button>
                </div>
              </li>
            )
          })}
        </ul>
      )}
    </section>
  )
}
