import { useEffect, useState } from 'react'
import { Link, NavLink, useLocation } from 'react-router-dom'
import { currentAccount, homeFor, type Account } from '../lib/auth'
import { MountainIcon } from './DesignPrimitives'

const links = [
  { to: '/', label: 'Home' },
  { to: '/destinations', label: 'Destinations' },
  { to: '/experiences', label: 'Experiences' },
  { to: '/guides', label: 'Find Guides' },
  { to: '/about', label: 'About' },
]

export function PublicHeader() {
  const [open, setOpen] = useState(false)
  const [account, setAccount] = useState<Account | null>(null)
  const location = useLocation()

  useEffect(() => {
    let active = true
    currentAccount()
      .then(user => { if (active) setAccount(user) })
      .catch(() => {})
    return () => { active = false }
  }, [location.pathname])

  const active = (to: string) => to === '/' ? location.pathname === '/' : location.pathname === to || location.pathname.startsWith(`${to}/`)

  return (
    <header className="sticky top-0 z-30 border-b border-green-950/10 bg-paper/95 backdrop-blur-md">
      <div className="mx-auto flex max-w-6xl items-center justify-between gap-3 px-4 py-3.5 sm:px-6">
        <Link to="/" className="inline-flex shrink-0 items-center gap-2.5 text-xl font-extrabold tracking-tight text-forest" aria-label="ImpaExplore home">
          <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-forest text-white">
            <MountainIcon className="h-5 w-5" />
          </span>
          <span>Impa<span className="text-amber-700">Explore</span></span>
        </Link>

        <nav aria-label="Public navigation" className="hidden items-center gap-1 lg:flex">
          {links.map(link => (
            <NavLink
              key={link.to}
              to={link.to}
              end={link.to === '/'}
              className={active(link.to)
                ? 'rounded-xl bg-forest-soft px-3.5 py-2 text-sm font-bold text-forest'
                : 'rounded-xl px-3.5 py-2 text-sm font-semibold text-slate-700 hover:bg-forest-soft/70 hover:text-forest'}
            >
              {link.label}
            </NavLink>
          ))}
        </nav>

        <div className="hidden items-center gap-2.5 lg:flex">
          {account ? (
            <Link to={homeFor(account.role)} className="btn-primary btn-sm">
              My workspace
            </Link>
          ) : (
            <>
              <Link to="/login" className="btn-secondary btn-sm">Sign in</Link>
              <Link to="/register" className="btn-primary btn-sm">Create account</Link>
            </>
          )}
        </div>

        <button
          type="button"
          aria-expanded={open}
          aria-controls="public-mobile-nav"
          onClick={() => setOpen(!open)}
          className="btn-secondary btn-sm lg:hidden"
        >
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
            {open ? <path d="M18 6 6 18M6 6l12 12" /> : <path d="M4 7h16M4 12h16M4 17h16" />}
          </svg>
          <span>{open ? 'Close' : 'Menu'}</span>
        </button>
      </div>

      {open && (
        <nav id="public-mobile-nav" aria-label="Mobile public navigation" className="border-t border-green-950/10 bg-white px-4 py-4 lg:hidden">
          <div className="mx-auto grid max-w-6xl gap-1">
            {links.map(link => (
              <NavLink
                key={link.to}
                to={link.to}
                end={link.to === '/'}
                onClick={() => setOpen(false)}
                className={active(link.to)
                  ? 'rounded-xl bg-forest-soft px-4 py-3 text-sm font-bold text-forest'
                  : 'rounded-xl px-4 py-3 text-sm font-semibold text-slate-700 hover:bg-forest-soft/60'}
              >
                {link.label}
              </NavLink>
            ))}
            <div className="mt-2 flex flex-wrap gap-2 border-t border-slate-100 pt-3">
              {account ? (
                <Link to={homeFor(account.role)} onClick={() => setOpen(false)} className="btn-primary w-full">
                  Open my workspace
                </Link>
              ) : (
                <>
                  <Link to="/login" onClick={() => setOpen(false)} className="btn-secondary flex-1">Sign in</Link>
                  <Link to="/register" onClick={() => setOpen(false)} className="btn-primary flex-1">Create account</Link>
                </>
              )}
            </div>
          </div>
        </nav>
      )}
    </header>
  )
}

export function PublicFooter() {
  return (
    <footer className="border-t border-green-950/15 bg-forest-deep py-12 text-slate-200">
      <div className="mx-auto max-w-6xl px-4 sm:px-6">
        <div className="grid gap-8 md:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)_minmax(0,1fr)]">
          <div>
            <Link to="/" className="inline-flex items-center gap-2 text-xl font-extrabold text-white">
              <span>Impa<span className="text-amber-300">Explore</span></span>
            </Link>
            <p className="mt-3 max-w-md text-sm leading-relaxed text-slate-300">
              An independent local guide and trail discovery marketplace for Impasug-ong, Bukidnon. Not affiliated with LGU Impasug-ong, the Municipal Tourism Office, or the Department of Tourism.
            </p>
          </div>
          <nav aria-label="Marketplace directory" className="space-y-2 text-sm">
            <p className="font-bold text-white">Explore</p>
            <ul className="space-y-2 text-slate-300">
              <li><Link to="/destinations" className="hover:text-white hover:underline">Destinations</Link></li>
              <li><Link to="/experiences" className="hover:text-white hover:underline">Experiences</Link></li>
              <li><Link to="/guides" className="hover:text-white hover:underline">Find Local Guides</Link></li>
              <li><Link to="/itineraries" className="hover:text-white hover:underline">Published Itineraries</Link></li>
            </ul>
          </nav>
          <nav aria-label="Community and trust" className="space-y-2 text-sm">
            <p className="font-bold text-white">Community</p>
            <ul className="space-y-2 text-slate-300">
              <li><Link to="/reviews" className="hover:text-white hover:underline">Client Experiences</Link></li>
              <li><Link to="/apply-as-guide" className="hover:text-white hover:underline">Apply as a Local Guide</Link></li>
              <li><Link to="/about" className="hover:text-white hover:underline">About & Platform Terms</Link></li>
            </ul>
          </nav>
        </div>
        <div className="mt-10 flex flex-col justify-between gap-3 border-t border-white/10 pt-6 text-xs text-slate-300 sm:flex-row">
          <span>Impasug-ong, Bukidnon, Philippines</span>
          <span>Guides arrange tours and external payments directly with travelers.</span>
        </div>
      </div>
    </footer>
  )
}
