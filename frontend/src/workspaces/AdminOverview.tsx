import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { ArrowUpRightIcon, ShieldAlertIcon, UsersIcon } from '../components/DesignPrimitives'
import AccountSettingsPanel from './AccountSettingsPanel'
import { NotificationsFeed } from './NotificationsFeed'
import { read } from './booking/shared'

type Counts = {
  pendingApplications: number
  publishedGuides: number
  totalGuides: number
  publishedDestinations: number
  publishedExperiences: number
  openReports: number
  activeRestrictions: number
}

export function AdminDashboardOverview() {
  const [counts, setCounts] = useState<Counts | null>(null)
  const [error, setError] = useState('')

  useEffect(() => {
    let active = true
    Promise.all([
      read<{ data: { status: string }[] }>('/api/v1/admin/guide-applications'),
      read<{ data: { published: boolean }[] }>('/api/v1/admin/guide-profiles'),
      read<{ data: { published: boolean; archived?: boolean }[] }>('/api/v1/admin/marketplace/destinations'),
      read<{ data: { published: boolean; archived?: boolean }[] }>('/api/v1/admin/marketplace/experiences'),
      read<{ data: { status: string }[] }>('/api/v1/admin/reports'),
      read<{ data: { active: boolean }[] }>('/api/v1/admin/destination-restrictions'),
    ])
      .then(([apps, guides, destinations, experiences, reports, restrictions]) => {
        if (!active) return
        setCounts({
          pendingApplications: apps.data.filter(item => item.status === 'pending').length,
          publishedGuides: guides.data.filter(item => item.published).length,
          totalGuides: guides.data.length,
          publishedDestinations: destinations.data.filter(item => item.published && !item.archived).length,
          publishedExperiences: experiences.data.filter(item => item.published && !item.archived).length,
          openReports: reports.data.filter(item => item.status === 'open' || item.status === 'under_review').length,
          activeRestrictions: restrictions.data.filter(item => item.active).length,
        })
      })
      .catch(() => {
        if (active) setError('Some summary figures could not be loaded.')
      })
    return () => { active = false }
  }, [])

  const cards = [
    {
      label: 'Pending guide applications',
      value: counts?.pendingApplications,
      detail: 'Applicants awaiting participation review',
      to: '/admin/applications',
    },
    {
      label: 'Open & under-review reports',
      value: counts?.openReports,
      detail: 'Complaints and content moderation queue',
      to: '/admin/reports',
    },
    {
      label: 'Published guide profiles',
      value: counts ? `${counts.publishedGuides} / ${counts.totalGuides}` : undefined,
      detail: 'Approved profiles visible to travelers',
      to: '/admin/guides',
    },
    {
      label: 'Published destinations',
      value: counts?.publishedDestinations,
      detail: counts ? `${counts.activeRestrictions} active safety notices` : 'Verified visitor places',
      to: '/admin/destinations',
    },
    {
      label: 'Published experiences',
      value: counts?.publishedExperiences,
      detail: 'Curated trail & cultural activities',
      to: '/admin/experiences',
    },
  ]

  return (
    <div className="mt-8 space-y-8">
      {error && (
        <p role="alert" className="rounded-xl border border-red-900/15 bg-red-50 p-4 text-sm text-red-800">
          {error}
        </p>
      )}

      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {cards.map(card => (
          <Link key={card.label} to={card.to} className="interactive-card flex flex-col justify-between p-5">
            <div>
              <p className="text-sm font-semibold text-slate-600">{card.label}</p>
              {card.value !== undefined ? (
                <p className="mt-2 font-display text-3xl font-extrabold text-forest tabular-nums">{card.value}</p>
              ) : (
                <div className="skeleton-block mt-3 h-9 w-20" />
              )}
              <p className="mt-2 text-xs text-slate-600">{card.detail}</p>
            </div>
            <span className="mt-4 inline-flex items-center gap-1 text-xs font-bold text-forest">
              <span>Manage</span>
              <ArrowUpRightIcon className="h-3.5 w-3.5" />
            </span>
          </Link>
        ))}
      </div>

      <section className="surface-card p-6">
        <div className="flex items-start gap-3">
          <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-forest-soft text-forest">
            <ShieldAlertIcon className="h-5 w-5" />
          </span>
          <div>
            <h2 className="text-lg font-bold text-forest">Platform governance scope</h2>
            <p className="mt-1 text-sm leading-relaxed text-slate-700">
              ImpaExplore operates as an independent marketplace in Impasug-ong, Bukidnon. Administrators verify guide applications, curate destination and experience listings, publish verified safety restrictions, and moderate formal complaints — without general tour booking or payment collection oversight.
            </p>
          </div>
        </div>
      </section>

      <NotificationsFeed />
    </div>
  )
}

export function AdminUsersPanel() {
  const [guides, setGuides] = useState<{ slug: string; name: string; published: boolean }[]>([])
  const [pendingCount, setPendingCount] = useState<number | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    let active = true
    Promise.all([
      read<{ data: { slug: string; name: string; published: boolean }[] }>('/api/v1/admin/guide-profiles'),
      read<{ data: { status: string }[] }>('/api/v1/admin/guide-applications'),
    ])
      .then(([guideRes, appRes]) => {
        if (!active) return
        setGuides(guideRes.data)
        setPendingCount(appRes.data.filter(item => item.status === 'pending').length)
      })
      .catch(() => {})
      .finally(() => { if (active) setLoading(false) })
    return () => { active = false }
  }, [])

  return (
    <div className="mt-8 space-y-6">
      <section className="surface-card p-6">
        <div className="flex items-start gap-3">
          <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-forest-soft text-forest">
            <UsersIcon className="h-5 w-5" />
          </span>
          <div>
            <h2 className="text-xl font-bold text-forest">Role-isolated accounts & guide roster</h2>
            <p className="mt-2 text-sm leading-relaxed text-slate-700">
              Accounts are strictly isolated into Tourist, Guide, and Admin roles with verified email enforcement. Guide onboarding and public directory visibility are controlled through Guide Applications and Manage Guides.
            </p>
            <div className="mt-4 flex flex-wrap gap-3">
              <Link to="/admin/applications" className="btn-primary btn-sm">
                Review applications {pendingCount !== null ? `(${pendingCount} pending)` : ''}
              </Link>
              <Link to="/admin/guides" className="btn-secondary btn-sm">
                Manage guide publication
              </Link>
            </div>
          </div>
        </div>
      </section>

      <section className="surface-card p-6">
        <h3 className="text-lg font-bold text-forest">Approved guide roster</h3>
        {loading ? (
          <div className="mt-4 space-y-3">
            <div className="skeleton-block h-12 w-full" />
            <div className="skeleton-block h-12 w-full" />
          </div>
        ) : guides.length === 0 ? (
          <p className="mt-3 text-sm text-slate-600">No guide profiles have been created yet.</p>
        ) : (
          <div className="mt-4 overflow-x-auto">
            <table className="w-full min-w-[26rem] text-left text-sm">
              <thead>
                <tr className="border-b border-slate-200 text-xs font-bold text-slate-600">
                  <th className="py-3 pr-4">Guide name</th>
                  <th className="py-3 pr-4">Profile slug</th>
                  <th className="py-3 pr-4">Public status</th>
                  <th className="py-3 text-right">Action</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-100">
                {guides.map(guide => (
                  <tr key={guide.slug}>
                    <td className="py-3 pr-4 font-semibold text-slate-900">{guide.name}</td>
                    <td className="py-3 pr-4 font-mono text-xs text-slate-600">{guide.slug}</td>
                    <td className="py-3 pr-4">
                      <span className={`rounded-full px-2.5 py-1 text-xs font-bold ${guide.published ? 'bg-forest-soft text-forest' : 'bg-slate-100 text-slate-700'}`}>
                        {guide.published ? 'Published' : 'Private draft'}
                      </span>
                    </td>
                    <td className="py-3 text-right">
                      <Link to="/admin/guides" className="font-bold text-forest hover:underline">Review</Link>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  )
}

export function AdminSystemSettingsPanel() {
  return (
    <div className="space-y-6">
      <AccountSettingsPanel />
      <section className="surface-card p-6 sm:p-7">
        <h2 className="text-xl font-bold text-forest">Platform policy & operational safeguards</h2>
        <dl className="mt-4 grid gap-4 text-sm sm:grid-cols-3">
          <div className="rounded-xl bg-paper-subtle p-4">
            <dt className="font-bold text-forest">Independent marketplace</dt>
            <dd className="mt-1 text-slate-700">Not affiliated with LGU Impasug-ong, the Municipal Tourism Office, or the Department of Tourism.</dd>
          </div>
          <div className="rounded-xl bg-paper-subtle p-4">
            <dt className="font-bold text-forest">External payments only</dt>
            <dd className="mt-1 text-slate-700">Tourists and guides settle reservation fees and balances directly. ImpaExplore never collects or holds funds.</dd>
          </div>
          <div className="rounded-xl bg-paper-subtle p-4">
            <dt className="font-bold text-forest">Security enforcement</dt>
            <dd className="mt-1 text-slate-700">Cloudflare Turnstile, CSRF protection, breach-screened passwords, and verified Resend email delivery are active.</dd>
          </div>
        </dl>
      </section>
    </div>
  )
}
