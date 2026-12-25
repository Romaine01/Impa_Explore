import { useEffect, useState } from 'react'
import { Link, NavLink, Outlet, useLocation, useNavigate } from 'react-router-dom'
import { Breadcrumbs, CompassIcon, MountainIcon, ShieldAlertIcon, SettingsIcon, UsersIcon } from '../components/shared/DesignPrimitives'
import { authRequest, currentAccount, type Account } from '../lib/auth'
import { ADMIN_PATHS, adminNavigationGroups, adminPageForPath, adminPagePath, adminPages, type AdminIconName } from '../lib/adminRoutes'
import AdminAuthLayout from './AdminAuthLayout'
import { SidebarToggle } from '../components/shared/SidebarControls'
import { useSidebarPreference } from '../lib/useSidebarPreference'

export default function AdminLayout() {
  const navigate = useNavigate()
  const location = useLocation()
  const [account, setAccount] = useState<Account | null>(null)
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(true)
  const [menuOpen, setMenuOpen] = useState(false)
  const { collapsed, toggle } = useSidebarPreference('admin')

  useEffect(() => {
    let active = true
    const isAdminRoot = location.pathname === ADMIN_PATHS.root || location.pathname === `${ADMIN_PATHS.root}/`
    const isSystemRoot = location.pathname === ADMIN_PATHS.system || location.pathname === `${ADMIN_PATHS.system}/`
    if (!isAdminRoot && !isSystemRoot && !adminPageForPath(location.pathname)) {
      navigate(ADMIN_PATHS.notFound, { replace: true })
      setLoading(false)
      return () => { active = false }
    }

    currentAccount()
      .then(async user => {
        if (!active) return
        if (!user) {
          const next = encodeURIComponent(location.pathname + location.search)
          navigate(`${ADMIN_PATHS.login}?next=${next}`, { replace: true })
          return
        }
        if (user.role !== 'admin') {
          navigate(ADMIN_PATHS.unauthorized, { replace: true })
          return
        }
        if (!user.email_verified) {
          navigate(ADMIN_PATHS.verifyEmail, { replace: true })
          return
        }

        const response = await fetch('/api/v1/workspaces/admin', {
          credentials: 'same-origin',
          headers: { Accept: 'application/json' },
        })
        if (!active) return
        if (response.status === 401) {
          const next = encodeURIComponent(location.pathname + location.search)
          navigate(`${ADMIN_PATHS.login}?next=${next}`, { replace: true })
          return
        }
        if (response.status === 403) {
          navigate(ADMIN_PATHS.unauthorized, { replace: true })
          return
        }
        if (!response.ok) {
          setError('The Admin Portal is unavailable. Please try again.')
          return
        }
        setAccount(user)
      })
      .catch(() => {
        if (active) setError('Could not verify your administrator session.')
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => { active = false }
  }, [location.pathname, location.search, navigate])

  async function signOut() {
    try {
      await authRequest('/api/v1/auth/logout')
      navigate(ADMIN_PATHS.login, { replace: true })
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not sign out. Please try again.')
    }
  }

  if (loading) {
    return (
      <AdminAuthLayout>
        <div role="status" aria-label="Loading Admin Portal" className="w-full max-w-3xl space-y-4">
          <div className="skeleton-block h-10 w-56" />
          <div className="skeleton-block h-44 w-full" />
        </div>
      </AdminAuthLayout>
    )
  }

  if (!account) {
    return (
      <AdminAuthLayout>
        <p role={error ? 'alert' : 'status'} className="surface-card w-full max-w-lg p-6 text-sm text-slate-700">
          {error || 'Redirecting to Admin sign in…'}
        </p>
      </AdminAuthLayout>
    )
  }

  const currentPage = adminPageForPath(location.pathname)

  return (
    <div className="min-h-screen bg-paper text-slate-900 lg:flex">
      <aside
        className={`border-b border-green-950/10 bg-forest px-4 py-4 text-white lg:sticky lg:top-0 lg:flex lg:h-screen lg:shrink-0 lg:flex-col lg:overflow-y-auto lg:border-b-0 lg:border-r lg:border-white/15 lg:py-6 ${collapsed ? 'lg:w-[72px] lg:px-3' : 'lg:w-64 lg:px-5'}`}
        aria-label="Admin Portal navigation"
      >
        <div className="flex items-center justify-between gap-3">
          <Link to={ADMIN_PATHS.dashboard} className="inline-flex items-center gap-2.5 text-xl font-extrabold tracking-tight text-white" aria-label="Admin dashboard">
            <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-white text-forest">
              <MountainIcon className="h-5 w-5" />
            </span>
            <span className={collapsed ? 'lg:hidden' : ''}>Impa<span className="text-amber-300">Explore</span></span>
          </Link>
          <button
            type="button"
            aria-expanded={menuOpen}
            aria-controls="admin-navigation"
            onClick={() => setMenuOpen(!menuOpen)}
            className="btn-secondary btn-sm border-white/30 bg-transparent text-white hover:bg-white/10 lg:hidden"
          >
            {menuOpen ? 'Close' : 'Menu'}
          </button>
        </div>
        <div className="mt-4"><SidebarToggle collapsed={collapsed} onToggle={toggle} /></div>

        <div id="admin-navigation" className={`${menuOpen ? 'block' : 'hidden'} lg:block lg:flex-1`}>
          <div className={`mt-5 ${collapsed ? 'lg:hidden' : ''}`}>
            <span className="inline-flex rounded-full border border-white/25 bg-white/10 px-3 py-1 text-xs font-bold text-white">Admin Portal</span>
          </div>
          <nav className="mt-5 space-y-5" aria-label="Admin navigation">
            {adminNavigationGroups.map(group => (
              <div key={group.label}>
                <h2 className={`mb-1 px-3 text-xs font-bold uppercase tracking-wide text-white/70 ${collapsed ? 'lg:sr-only' : ''}`}>{group.label}</h2>
                <div className="flex flex-col gap-1">
                  {group.pageIds.map(pageId => {
                    const page = adminPages.find(item => item.id === pageId)
                    if (!page) return null
                    return (
                      <NavLink
                        key={page.id}
                        to={adminPagePath(page.id)}
                        end
                        onClick={() => setMenuOpen(false)}
                        title={collapsed ? page.label : undefined}
                        aria-label={page.label}
                        className={({ isActive }) =>
                          `flex min-h-11 items-center gap-3 rounded-lg py-2.5 text-sm font-semibold transition-colors ${collapsed ? 'lg:justify-center lg:px-2' : 'px-3'} ${
                            isActive ? 'bg-amber-400 text-slate-950' : 'text-white/85 hover:bg-white/10 hover:text-white'
                          }`
                        }
                      >
                        <AdminNavigationIcon name={page.icon} />
                        <span className={collapsed ? 'lg:sr-only' : ''}>{page.label}</span>
                      </NavLink>
                    )
                  })}
                </div>
              </div>
            ))}
          </nav>
          <div className="mt-5 border-t border-white/20 pt-4 lg:hidden">
            <button type="button" onClick={() => void signOut()} className="btn-secondary btn-sm w-full border-white/30 bg-transparent text-white hover:bg-white/10">Sign out</button>
          </div>
        </div>

        <div className={`mt-auto hidden border-t border-white/20 pt-4 lg:block ${collapsed ? 'lg:hidden' : ''}`}>
          <button type="button" onClick={() => void signOut()} className="btn-secondary btn-sm w-full border-white/30 bg-transparent text-white hover:bg-white/10">Sign out</button>
        </div>
      </aside>

      <div className="min-w-0 flex-1">
        <header className="sticky top-0 z-20 flex flex-wrap items-center justify-between gap-3 border-b border-green-950/10 bg-paper px-4 py-3.5 sm:px-8">
          <Breadcrumbs items={[
            { label: 'Admin Portal', to: ADMIN_PATHS.dashboard },
            { label: currentPage?.label || 'Admin page' },
          ]} />
          <span className="max-w-56 truncate rounded-xl bg-white px-3 py-2 text-sm font-semibold text-slate-800 ring-1 ring-green-950/10">
            {account.name}
          </span>
        </header>
        <main className="workspace-container py-6 sm:py-8 lg:py-9">
          {error && (
            <p role="alert" className="mb-5 rounded-xl border border-red-900/15 bg-red-50 p-4 text-sm text-red-800">
              {error}
            </p>
          )}
          <Outlet context={account} />
        </main>
      </div>
    </div>
  )
}

function AdminNavigationIcon({ name }: { name: AdminIconName }) {
  const className = 'h-4 w-4 shrink-0'
  if (name === 'dashboard') return <CompassIcon className={className} />
  if (name === 'destinations') return <MountainIcon className={className} />
  if (name === 'reports') return <ShieldAlertIcon className={className} />
  if (name === 'settings') return <SettingsIcon className={className} />
  return <UsersIcon className={className} />
}
