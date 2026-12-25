import { useEffect, useRef, useState } from 'react'
import { Link, NavLink, Outlet, useLocation, useNavigate } from 'react-router-dom'
import { ArrowUpRightIcon, MountainIcon } from '../components/shared/DesignPrimitives'
import { authRequest, currentAccount, type Account, type Role } from '../lib/auth'
import { TOURIST_PATHS, workspaceNavigation } from '../lib/navigation'
import { BellIcon, NotificationsFeed } from '../workspaces/shared/NotificationsFeed'
import { SidebarItemIcon, SidebarToggle } from '../components/shared/SidebarControls'
import { useSidebarPreference } from '../lib/useSidebarPreference'

type WorkspaceRole = Exclude<Role, 'admin'>

const roleLabels: Record<WorkspaceRole, string> = {
  tourist: 'Tourist Workspace',
  guide: 'Guide Workspace',
}

export function WorkspaceLayout({ role }: { role: WorkspaceRole }) {
  const navigate = useNavigate()
  const location = useLocation()
  const [menuOpen, setMenuOpen] = useState(false)
  const { collapsed, toggle } = useSidebarPreference(role)
  const [account, setAccount] = useState<Account | null>(null)
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    let active = true
    currentAccount()
      .then(async user => {
        if (!active) return
        if (!user) {
          const next = encodeURIComponent(location.pathname + location.search)
          navigate(`/login?next=${next}`, { replace: true })
          return
        }
        if (user.role !== role) {
          navigate(user.role === 'admin' ? '/admin/unauthorized' : '/unauthorized', { replace: true })
          return
        }
        if (!user.email_verified) { navigate('/verify-email', { replace: true }); return }
        const response = await fetch(`/api/v1/workspaces/${role}`, { credentials: 'same-origin', headers: { Accept: 'application/json' } })
        if (!active) return
        if (response.status === 403) { navigate('/unauthorized', { replace: true }); return }
        if (!response.ok) { setError('This workspace is unavailable.'); return }
        setAccount(user)
      })
      .catch(() => { if (active) setError('Could not verify your session.') })
      .finally(() => { if (active) setLoading(false) })
    return () => { active = false }
  }, [navigate, role, location.pathname, location.search])

  async function signOut() {
    try {
      await authRequest('/api/v1/auth/logout')
      navigate('/login', { replace: true })
    } catch {
      setError('Could not sign out. Please try again.')
    }
  }

  if (loading) {
    return (
      <main role="status" className="min-h-screen bg-paper py-6 sm:py-10">
        <div className="workspace-container space-y-4">
          <div className="skeleton-block h-10 w-56" />
          <div className="skeleton-block h-44 w-full" />
        </div>
      </main>
    )
  }

  if (error || !account) {
    return (
      <main role="alert" className="min-h-screen bg-paper p-8 text-red-800">
        <div className="surface-card mx-auto max-w-lg p-6">
          <p className="font-semibold">{error || 'Access denied.'}</p>
          <Link to={`/${role}/dashboard`} className="btn-secondary btn-sm mt-4">Return to workspace</Link>
        </div>
      </main>
    )
  }

  return (
    <div className="min-h-screen bg-paper text-slate-900 lg:flex">
      <aside
        className={`border-b border-green-950/10 bg-forest px-4 py-4 text-white lg:sticky lg:top-0 lg:flex lg:h-screen lg:shrink-0 lg:flex-col lg:justify-between lg:overflow-y-auto lg:border-b-0 lg:border-r lg:border-white/15 lg:py-6 ${collapsed ? 'lg:w-[72px] lg:px-3' : 'lg:w-64 lg:px-5'}`}
        aria-label={`${role} navigation`}
      >
        <div>
          <div className="flex items-center justify-between gap-3">
            <Link to="/" className="inline-flex items-center gap-2.5 text-xl font-extrabold tracking-tight text-white" aria-label="ImpaExplore home" title={collapsed ? 'ImpaExplore home' : undefined}>
              <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-white text-forest">
                <MountainIcon className="h-5 w-5" />
              </span>
              <span className={collapsed ? 'lg:hidden' : ''}>Impa<span className="text-amber-300">Explore</span></span>
            </Link>
            <button
              type="button"
              aria-expanded={menuOpen}
              aria-controls="workspace-nav"
              onClick={() => setMenuOpen(!menuOpen)}
              className="btn-secondary btn-sm border-white/30 bg-transparent text-white hover:bg-white/10 lg:hidden"
            >
              {menuOpen ? 'Close' : 'Menu'}
            </button>
          </div>
          <div className="mt-4"><SidebarToggle collapsed={collapsed} onToggle={toggle} /></div>

          <div id="workspace-nav" className={`${menuOpen ? 'block' : 'hidden'} lg:block`}>
            <div className={`mt-5 ${collapsed ? 'lg:hidden' : ''}`}>
              <span className="inline-flex rounded-full border border-white/25 bg-white/10 px-3 py-1 text-xs font-bold text-white">
                {roleLabels[role]}
              </span>
            </div>

            <nav className="mt-4 flex flex-col gap-1" aria-label="Workspace navigation">
              {workspaceNavigation[role].map(item => (
                <NavLink
                  key={item.path}
                  to={`/${role}/${item.path}`}
                  onClick={() => setMenuOpen(false)}
                  title={collapsed ? item.label : undefined}
                  aria-label={item.label}
                  className={({ isActive }) =>
                    `flex min-h-11 items-center gap-3 rounded-lg py-3 text-sm font-semibold transition-colors ${collapsed ? 'lg:justify-center lg:px-2' : 'px-4'} ${
                      isActive ? 'bg-amber-400 text-slate-950' : 'text-white/85 hover:bg-white/10 hover:text-white'
                    }`
                  }
                >
                  <SidebarItemIcon label={item.label} /><span className={collapsed ? 'lg:sr-only' : ''}>{item.label}</span>
                </NavLink>
              ))}
            </nav>

            <div className="mt-5 flex flex-col gap-2 border-t border-white/20 pt-4 lg:hidden">
              <Link to={role === 'tourist' ? TOURIST_PATHS.guides : '/destinations'} onClick={() => setMenuOpen(false)} className="btn-secondary btn-sm w-full justify-between border-white/30 bg-transparent text-white hover:bg-white/10">
                <span>{role === 'tourist' ? 'Find guides' : 'Browse public site'}</span>
                <ArrowUpRightIcon />
              </Link>
              <button type="button" onClick={() => void signOut()} className="btn-secondary btn-sm w-full border-white/30 bg-transparent text-white hover:bg-white/10">
                Sign out
              </button>
            </div>
          </div>
        </div>

        <div className={`hidden flex-col gap-2 border-t border-white/20 pt-4 lg:flex ${collapsed ? 'lg:hidden' : ''}`}>
          <Link to={role === 'tourist' ? TOURIST_PATHS.guides : '/destinations'} className="btn-secondary btn-sm w-full justify-between border-white/30 bg-transparent text-white hover:bg-white/10">
            <span>{role === 'tourist' ? 'Find guides' : 'Public marketplace'}</span>
            <ArrowUpRightIcon />
          </Link>
          <button type="button" onClick={() => void signOut()} className="btn-secondary btn-sm w-full border-white/30 bg-transparent text-white hover:bg-white/10">
            Sign out
          </button>
        </div>
      </aside>

      <div className="min-w-0 flex-1">
        <header className="sticky top-0 z-20 flex flex-wrap items-center justify-between gap-3 border-b border-green-950/10 bg-paper px-4 py-3.5 sm:px-8">
          <span className="inline-flex items-center gap-2 text-sm font-medium text-slate-700">
            <span aria-hidden="true" className="h-2 w-2 rounded-full bg-amber-600" />
            Impasug-ong, Bukidnon
          </span>
          <div className="flex min-w-0 items-center gap-3">
            <NotificationDropdown role={role} />
            <span className="max-w-32 truncate rounded-xl bg-white px-3 py-2 text-sm font-semibold text-slate-800 ring-1 ring-green-950/10 sm:max-w-56">
              {account.name}
            </span>
          </div>
        </header>
        <main className="workspace-container py-6 sm:py-8 lg:py-9">
          <Outlet context={account} />
        </main>
      </div>
    </div>
  )
}

function NotificationDropdown({ role }: { role: WorkspaceRole }) {
  const [open, setOpen] = useState(false)
  const [unread, setUnread] = useState(0)
  const containerRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    let active = true
    fetch('/api/v1/notifications', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(r => (r.ok ? r.json() : null))
      .then((res: { unread_count?: number; data?: { read_at?: unknown }[] } | null) => {
        if (!active || !res) return
        setUnread(typeof res.unread_count === 'number' ? res.unread_count : (res.data || []).filter(i => !i.read_at).length)
      })
      .catch(() => {})
    return () => { active = false }
  }, [])

  useEffect(() => {
    if (!open) return
    function onKey(event: KeyboardEvent) {
      if (event.key === 'Escape') setOpen(false)
    }
    function onPointer(event: MouseEvent) {
      if (containerRef.current && !containerRef.current.contains(event.target as Node)) {
        setOpen(false)
      }
    }
    document.addEventListener('keydown', onKey)
    document.addEventListener('mousedown', onPointer)
    return () => {
      document.removeEventListener('keydown', onKey)
      document.removeEventListener('mousedown', onPointer)
    }
  }, [open])

  return (
    <div ref={containerRef} className="relative">
      <button
        type="button"
        aria-expanded={open}
        aria-controls="notifications-panel"
        onClick={() => setOpen(!open)}
        className="btn-secondary btn-sm"
      >
        <BellIcon />
        <span className="hidden sm:inline">Notifications</span>
        {unread > 0 && (
          <span className="rounded-full bg-forest px-2 py-0.5 text-xs font-bold text-white tabular-nums">{unread}</span>
        )}
      </button>
      {open && (
        <div
          id="notifications-panel"
          className="surface-card absolute right-0 z-30 mt-2 w-[min(24rem,calc(100vw-2rem))] p-4 shadow-xl"
        >
          <NotificationsFeed compact workspaceRole={role} onUnreadChange={setUnread} />
        </div>
      )}
    </div>
  )
}
