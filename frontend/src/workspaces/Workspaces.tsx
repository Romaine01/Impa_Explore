import { useEffect, useRef, useState } from 'react'
import { Link, NavLink, Outlet, useLocation, useNavigate, useSearchParams } from 'react-router-dom'
import { ArrowUpRightIcon, MountainIcon } from '../components/DesignPrimitives'
import { authRequest, currentAccount, homeFor, type Account, type Role } from '../lib/auth'
import { workspaceNavigation } from '../lib/navigation'
import AccountSettingsPanel from './AccountSettingsPanel'
import AdminApplications from './AdminApplications'
import AdminCoverEditor from './AdminCoverEditor'
import AdminDestinationSafety from './AdminDestinationSafety'
import { AdminDashboardOverview, AdminSystemSettingsPanel, AdminUsersPanel } from './AdminOverview'
import AdminReports from './AdminReports'
import { BookingsWorkspace, GuideCalendar, GuideTourSetup } from './BookingWorkspaces'
import GuideGallery from './GuideGallery'
import ItineraryEditor from './ItineraryEditor'
import ListingDetailsEditor from './ListingDetailsEditor'
import { AdminGuideProfiles, AdminMarketplace, GuideProfileEditor } from './MarketplaceEditors'
import { BellIcon, NotificationsFeed } from './NotificationsFeed'
import TouristFavoritesWorkspace from './TouristFavoritesWorkspace'
import TouristReviewsWorkspace from './TouristReviewsWorkspace'

const roleLabels: Record<Role, string> = {
  tourist: 'Tourist Workspace',
  guide: 'Guide Workspace',
  admin: 'Admin Portal',
}

export function Workspace({ role }: { role: Role }) {
  const navigate = useNavigate()
  const location = useLocation()
  const [menuOpen, setMenuOpen] = useState(false)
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
          navigate(`${role === 'admin' ? '/admin/login' : '/login'}?next=${next}`, { replace: true })
          return
        }
        if (user.role !== role) { navigate(homeFor(user.role), { replace: true }); return }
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
      navigate(role === 'admin' ? '/admin/login' : '/login', { replace: true })
    } catch {
      setError('Could not sign out. Please try again.')
    }
  }

  if (loading) {
    return (
      <main role="status" className="min-h-screen bg-paper p-6 sm:p-10">
        <div className="mx-auto max-w-5xl space-y-4">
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
          <Link to="/" className="btn-secondary btn-sm mt-4">Return to home</Link>
        </div>
      </main>
    )
  }

  return (
    <div className="min-h-screen bg-paper text-slate-900 md:flex">
      <aside
        className="border-b border-green-950/10 bg-white px-4 py-4 md:sticky md:top-0 md:flex md:h-screen md:w-64 md:shrink-0 md:flex-col md:justify-between md:border-b-0 md:border-r md:px-5 md:py-6"
        aria-label={`${role} navigation`}
      >
        <div>
          <div className="flex items-center justify-between gap-3">
            <Link to="/" className="inline-flex items-center gap-2.5 text-xl font-extrabold tracking-tight text-forest" aria-label="ImpaExplore home">
              <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-forest text-white">
                <MountainIcon className="h-5 w-5" />
              </span>
              <span>Impa<span className="text-amber-700">Explore</span></span>
            </Link>
            <button
              type="button"
              aria-expanded={menuOpen}
              aria-controls="workspace-nav"
              onClick={() => setMenuOpen(!menuOpen)}
              className="btn-secondary btn-sm md:hidden"
            >
              {menuOpen ? 'Close' : 'Menu'}
            </button>
          </div>

          <div id="workspace-nav" className={`${menuOpen ? 'block' : 'hidden'} md:block`}>
            <div className="mt-5">
              <span className="inline-flex rounded-full bg-forest-soft px-3 py-1 text-xs font-bold text-forest">
                {roleLabels[role]}
              </span>
            </div>

            <nav className="mt-4 flex flex-col gap-1" aria-label="Workspace navigation">
              {workspaceNavigation[role].map(item => (
                <NavLink
                  key={item.path}
                  to={`/${role}/${item.path}`}
                  onClick={() => setMenuOpen(false)}
                  className={({ isActive }) =>
                    `rounded-xl px-4 py-3 text-sm font-semibold transition-colors ${
                      isActive ? 'bg-forest text-white' : 'text-slate-700 hover:bg-forest-soft hover:text-forest'
                    }`
                  }
                >
                  {item.label}
                </NavLink>
              ))}
            </nav>

            <div className="mt-5 flex flex-col gap-2 border-t border-slate-100 pt-4 md:hidden">
              <Link to="/destinations" onClick={() => setMenuOpen(false)} className="btn-secondary btn-sm w-full justify-between">
                <span>Browse public site</span>
                <ArrowUpRightIcon />
              </Link>
              <button type="button" onClick={() => void signOut()} className="btn-secondary btn-sm w-full">
                Sign out
              </button>
            </div>
          </div>
        </div>

        <div className="hidden flex-col gap-2 border-t border-slate-100 pt-4 md:flex">
          <Link to="/destinations" className="btn-secondary btn-sm w-full justify-between">
            <span>Public marketplace</span>
            <ArrowUpRightIcon />
          </Link>
          <button type="button" onClick={() => void signOut()} className="btn-secondary btn-sm w-full">
            Sign out
          </button>
        </div>
      </aside>

      <div className="min-w-0 flex-1">
        <header className="sticky top-0 z-20 flex flex-wrap items-center justify-between gap-3 border-b border-green-950/10 bg-paper/95 px-4 py-3.5 backdrop-blur-md sm:px-8">
          <span className="text-sm font-medium text-slate-600">
            {role === 'admin' ? 'Platform governance · Impasug-ong' : 'Impasug-ong, Bukidnon'}
          </span>
          <div className="flex min-w-0 items-center gap-3">
            <NotificationDropdown />
            <span className="max-w-32 truncate rounded-xl bg-white px-3 py-2 text-sm font-semibold text-slate-800 ring-1 ring-green-950/10 sm:max-w-56">
              {account.name}
            </span>
          </div>
        </header>
        <main className="mx-auto max-w-6xl px-4 py-8 sm:px-8 sm:py-10">
          <Outlet context={account} />
        </main>
      </div>
    </div>
  )
}

function NotificationDropdown() {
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
          <NotificationsFeed compact onUnreadChange={setUnread} />
        </div>
      )}
    </div>
  )
}

export function WorkspacePage({ title, role }: { title: string; role: Role }) {
  const [params, setParams] = useSearchParams()
  const profileTabs = ['Public Profile', 'Destinations & Services', 'Itineraries', 'Photo Gallery', 'Social Media', 'Settings']
  const tab = profileTabs.includes(params.get('section') || '') ? params.get('section') || 'Public Profile' : 'Public Profile'

  function selectTab(next: string) {
    setParams(next === 'Public Profile' ? {} : { section: next }, { replace: true })
  }

  function tabKey(event: React.KeyboardEvent<HTMLButtonElement>, index: number) {
    const offset = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0
    if (!offset && event.key !== 'Home' && event.key !== 'End') return
    event.preventDefault()
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? profileTabs.length - 1 : (index + offset + profileTabs.length) % profileTabs.length
    selectTab(profileTabs[next])
    const buttons = event.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>('[role="tab"]')
    buttons?.[next]?.focus()
  }

  if (role === 'admin' && title === 'Dashboard') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Admin Dashboard</h1>
        <AdminDashboardOverview />
      </section>
    )
  }

  if (role === 'admin' && (title === 'Manage Destinations' || title === 'Manage Experiences')) {
    const kind = title === 'Manage Destinations' ? 'destinations' : 'experiences'
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
        <AdminMarketplace kind={kind} />
        <ListingDetailsEditor kind={kind} />
        <AdminCoverEditor kind={kind} />
        {kind === 'destinations' && <AdminDestinationSafety />}
      </section>
    )
  }

  if (role === 'admin' && title === 'Guide Applications') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Guide Applications</h1>
        <AdminApplications />
      </section>
    )
  }

  if (role === 'admin' && title === 'Reports') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Reports & Moderation</h1>
        <AdminReports />
      </section>
    )
  }

  if (role === 'admin' && title === 'Manage Guides') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Manage Guides</h1>
        <AdminGuideProfiles />
      </section>
    )
  }

  if (role === 'admin' && title === 'Users') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Users & Roles</h1>
        <AdminUsersPanel />
      </section>
    )
  }

  if (role === 'admin' && title === 'System Settings') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">System Settings</h1>
        <AdminSystemSettingsPanel />
      </section>
    )
  }

  if ((role === 'guide' && title === 'Bookings') || (role === 'tourist' && title === 'My Bookings')) {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
        <BookingsWorkspace role={role} />
      </section>
    )
  }

  if (role === 'tourist' && title === 'Favorites') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Saved Listings</h1>
        <TouristFavoritesWorkspace />
      </section>
    )
  }

  if (role === 'tourist' && title === 'My Reviews') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">My Reviews</h1>
        <TouristReviewsWorkspace />
      </section>
    )
  }

  if (role === 'tourist' && title === 'Account Settings') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Account Settings</h1>
        <AccountSettingsPanel />
      </section>
    )
  }

  if (role === 'guide' && title === 'Dashboard') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Guide Dashboard</h1>
        <GuideCalendar />
        <NotificationsFeed />
      </section>
    )
  }

  if (role === 'tourist' && title === 'Dashboard') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Tourist Dashboard</h1>
        <div className="surface-card mt-6 p-6 sm:p-7">
          <h2 className="text-xl font-bold text-forest">Plan your Impasug-ong itinerary</h2>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-slate-700">
            Track tour requests, report direct guide payments, review destination safety notices, and leave ratings for completed activities.
          </p>
          <div className="mt-5 flex flex-wrap gap-3">
            <Link to="/tourist/bookings" className="btn-primary btn-sm">My Bookings</Link>
            <Link to="/tourist/favorites" className="btn-secondary btn-sm">Saved Listings</Link>
            <Link to="/tourist/reviews" className="btn-secondary btn-sm">My Reviews</Link>
            <Link to="/experiences" className="btn-secondary btn-sm">Browse Experiences</Link>
            <Link to="/apply-as-guide" className="btn-secondary btn-sm">Apply as a Guide</Link>
          </div>
        </div>
        <NotificationsFeed />
      </section>
    )
  }

  if (role === 'guide' && title === 'My Profile') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">My Profile</h1>
        <div className="mt-6 flex gap-2 overflow-x-auto border-b border-slate-200 pb-3" role="tablist" aria-label="Profile sections">
          {profileTabs.map((item, index) => (
            <button
              key={item}
              id={`profile-tab-${index}`}
              type="button"
              role="tab"
              aria-selected={tab === item}
              aria-controls="profile-panel"
              tabIndex={tab === item ? 0 : -1}
              onKeyDown={event => tabKey(event, index)}
              onClick={() => selectTab(item)}
              className={`min-h-11 shrink-0 rounded-xl px-4 py-2.5 text-sm font-bold transition-colors ${
                tab === item ? 'bg-forest text-white' : 'border border-green-950/10 bg-white text-slate-700 hover:bg-forest-soft hover:text-forest'
              }`}
            >
              {item}
            </button>
          ))}
        </div>
        <div id="profile-panel" role="tabpanel" aria-labelledby={`profile-tab-${profileTabs.indexOf(tab)}`} tabIndex={0}>
          {['Public Profile', 'Destinations & Services', 'Social Media'].includes(tab) && <GuideProfileEditor section={tab} />}
          {tab === 'Destinations & Services' && <GuideTourSetup />}
          {tab === 'Itineraries' && <ItineraryEditor />}
          {tab === 'Photo Gallery' && <GuideGallery />}
          {tab === 'Settings' && <AccountSettingsPanel />}
        </div>
      </section>
    )
  }

  return (
    <section>
      <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
      <div className="surface-card mt-8 p-8">
        <p className="text-sm text-slate-700">Choose a section from the sidebar navigation.</p>
      </div>
    </section>
  )
}
