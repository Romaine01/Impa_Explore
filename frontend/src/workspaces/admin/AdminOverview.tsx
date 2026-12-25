import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { ShieldAlertIcon, UsersIcon } from '../../components/shared/DesignPrimitives'
import AccountSettingsPanel from '../shared/AccountSettingsPanel'
import { NotificationsFeed } from '../shared/NotificationsFeed'
import { label, read } from '../booking/shared'
import { ADMIN_PATHS } from '../../lib/adminRoutes'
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
} from '../shared/DashboardPrimitives'

type AdminSummary = {
  registered_tourists: number
  registered_guides: number
  approved_guides: number
  pending_guide_applications: number
  published_destinations: number
  pending_destination_submissions: number
  reports_requiring_attention: number
  recent_activity: { action: string; kind: string; created_at: string }[]
}

export function AdminDashboardOverview() {
  const [summary, setSummary] = useState<AdminSummary | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [refreshKey, setRefreshKey] = useState(0)

  useEffect(() => {
    let active = true
    setLoading(true)
    read<{ data: AdminSummary }>('/api/v1/admin/dashboard-summary')
      .then(result => {
        if (!active) return
        setSummary(result.data)
        setError('')
      })
      .catch(cause => {
        if (active) setError(cause instanceof Error ? cause.message : 'Could not load Admin dashboard data.')
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => { active = false }
  }, [refreshKey])

  const metricValue = (value?: number) => error || value === undefined ? 'Not loaded' : value

  function activityLabel(item: AdminSummary['recent_activity'][number]) {
    const action = item.action.startsWith('report_moderated_')
      ? item.action.slice('report_moderated_'.length)
      : item.action
    return `${item.kind === 'report' ? 'Report' : item.kind === 'guide' ? 'Guide' : 'Destination'} · ${label(action)}`
  }

  function activityDate(value: string) {
    const date = new Date(value)
    return Number.isNaN(date.getTime())
      ? 'Date unavailable'
      : new Intl.DateTimeFormat('en-PH', { dateStyle: 'medium', timeStyle: 'short' }).format(date)
  }

  return (
    <div className="space-y-6">
      <DashboardHeading
        title="Admin Dashboard"
        description="Review marketplace applications, destination submissions, and reports requiring attention."
      />

      {error && <DashboardError message={error} onRetry={() => setRefreshKey(value => value + 1)} />}

      {loading ? (
        <DashboardLoading label="Loading verified platform counts" columns={6} />
      ) : (
        <DashboardMetricGrid columns={6}>
          <DashboardMetric label="Registered tourists" value={metricValue(summary?.registered_tourists)} />
          <DashboardMetric
            label="Registered guides"
            value={metricValue(summary?.registered_guides)}
            detail={summary ? `${summary.approved_guides} approved` : undefined}
          />
          <DashboardMetric label="Pending guide applications" value={metricValue(summary?.pending_guide_applications)} />
          <DashboardMetric label="Published destinations" value={metricValue(summary?.published_destinations)} />
          <DashboardMetric label="Pending destination submissions" value={metricValue(summary?.pending_destination_submissions)} />
          <DashboardMetric label="Reports needing attention" value={metricValue(summary?.reports_requiring_attention)} />
        </DashboardMetricGrid>
      )}

      <div className="grid gap-5 xl:grid-cols-[minmax(0,1.1fr)_minmax(18rem,0.9fr)]">
        <DashboardPanel title="Management routes" description="Open the Admin Portal queue for each review task.">
          <div className="grid gap-2 sm:grid-cols-2">
            <Link to={ADMIN_PATHS.guideApplications} className="btn-primary">Review guide applications</Link>
            <Link to={ADMIN_PATHS.destinations} className="btn-secondary">Manage destinations</Link>
            <Link to={ADMIN_PATHS.reports} className="btn-secondary">Review reports</Link>
            <Link to={ADMIN_PATHS.settings} className="btn-secondary">System management</Link>
          </div>
        </DashboardPanel>

        <DashboardPanel
          title="Recent platform activity"
          description="Recent destination, guide-profile, and report moderation changes."
        >
          {loading ? (
            <div role="status" aria-label="Loading recent platform activity" className="space-y-3">
              <div className="skeleton-block h-12 w-full" />
              <div className="skeleton-block h-12 w-full" />
            </div>
          ) : error ? (
            <p className="text-sm text-slate-700">Activity is unavailable until the summary request succeeds.</p>
          ) : summary?.recent_activity.length ? (
            <div className="divide-y divide-slate-200">
              {summary.recent_activity.map((item, index) => (
                <DashboardRow key={`${item.action}-${item.created_at}-${index}`}>
                  <p className="font-semibold text-slate-900">{activityLabel(item)}</p>
                  <DashboardStatus>{activityDate(item.created_at)}</DashboardStatus>
                </DashboardRow>
              ))}
            </div>
          ) : (
            <DashboardEmpty title="No recent activity" description="Relevant publication and moderation changes will appear here." />
          )}
        </DashboardPanel>
      </div>

      <DashboardPanel title="Platform governance">
        <div className="flex items-start gap-3">
          <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-forest-soft text-forest">
            <ShieldAlertIcon className="h-5 w-5" />
          </span>
          <p className="max-w-prose text-sm leading-relaxed text-slate-700">
            ImpaExplore is an independent marketplace. Admin tools cover guide approval, destination publishing, reports, and system settings—not tourist bookings, payment collection, or tourist-authored experiences.
          </p>
        </div>
      </DashboardPanel>

      <DashboardPanel title="Recent notifications">
        <NotificationsFeed compact adminOnlyLinks limit={3} />
      </DashboardPanel>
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
              <Link to={ADMIN_PATHS.guideApplications} className="btn-primary btn-sm">
                Review applications {pendingCount !== null ? `(${pendingCount} pending)` : ''}
              </Link>
              <Link to={ADMIN_PATHS.guides} className="btn-secondary btn-sm">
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
                      <Link to={ADMIN_PATHS.guides} className="font-bold text-forest hover:underline">Review</Link>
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
