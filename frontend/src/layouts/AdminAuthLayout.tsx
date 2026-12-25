import type { ReactNode } from 'react'
import { Link } from 'react-router-dom'
import { MountainIcon } from '../components/shared/DesignPrimitives'
import { ADMIN_PATHS } from '../lib/adminRoutes'

export default function AdminAuthLayout({ children }: { children: ReactNode }) {
  return (
    <div className="flex min-h-screen flex-col bg-paper text-slate-900">
      <header className="border-b border-green-950/10 bg-white py-4">
        <div className="site-container flex items-center justify-between gap-4">
          <Link to={ADMIN_PATHS.login} className="inline-flex items-center gap-2.5 text-xl font-extrabold tracking-tight text-forest">
            <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-forest text-white">
              <MountainIcon className="h-5 w-5" />
            </span>
            <span>Impa<span className="text-amber-700">Explore</span></span>
          </Link>
          <span className="rounded-full bg-forest-soft px-3 py-1 text-xs font-bold text-forest">Admin Portal</span>
        </div>
      </header>
      <main className="flex flex-1 items-center justify-center px-4 py-12 sm:py-16">
        {children}
      </main>
    </div>
  )
}
