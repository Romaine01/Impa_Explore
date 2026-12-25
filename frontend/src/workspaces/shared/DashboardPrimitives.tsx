import type { ReactNode } from 'react'

export type DashboardTone = 'success' | 'warning' | 'danger' | 'neutral'

const toneClasses: Record<DashboardTone, string> = {
  success: 'bg-green-50 text-green-900',
  warning: 'bg-amber-50 text-amber-950',
  danger: 'bg-red-50 text-red-900',
  neutral: 'bg-slate-100 text-slate-800',
}

export function DashboardHeading({
  title,
  description,
  actions,
}: {
  title: string
  description: string
  actions?: ReactNode
}) {
  return (
    <header className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
      <div className="min-w-0">
        <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
        <p className="mt-2 max-w-3xl text-sm leading-relaxed text-slate-700 sm:text-base">{description}</p>
      </div>
      {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
    </header>
  )
}

export function DashboardMetric({
  label,
  value,
  detail,
}: {
  label: string
  value: string | number
  detail?: string
}) {
  return (
    <div className="min-w-0 rounded-xl border border-green-950/10 bg-white px-4 py-4">
      <p className="text-xs font-semibold leading-5 text-slate-600">{label}</p>
      <p className="mt-1 text-2xl font-extrabold tabular-nums text-forest">{value}</p>
      {detail && <p className="mt-1 text-xs leading-5 text-slate-600">{detail}</p>}
    </div>
  )
}

export function DashboardMetricGrid({
  children,
  columns = 4,
}: {
  children: ReactNode
  columns?: 4 | 6
}) {
  const classes = columns === 6
    ? 'grid gap-3 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-6'
    : 'grid gap-3 sm:grid-cols-2 xl:grid-cols-4'
  return <div className={classes}>{children}</div>
}

export function DashboardPanel({
  title,
  description,
  action,
  children,
  className = '',
}: {
  title: string
  description?: string
  action?: ReactNode
  children: ReactNode
  className?: string
}) {
  return (
    <section className={`surface-card min-w-0 p-5 sm:p-6 ${className}`} aria-label={title}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-lg font-bold text-forest">{title}</h2>
          {description && <p className="mt-1 max-w-prose text-sm leading-relaxed text-slate-700">{description}</p>}
        </div>
        {action}
      </div>
      <div className="mt-4">{children}</div>
    </section>
  )
}

export function DashboardStatus({
  children,
  tone = 'neutral',
}: {
  children: ReactNode
  tone?: DashboardTone
}) {
  return (
    <span className={`inline-flex min-h-7 items-center rounded-md px-2.5 py-1 text-xs font-bold ${toneClasses[tone]}`}>
      {children}
    </span>
  )
}

export function DashboardEmpty({
  title,
  description,
  action,
}: {
  title: string
  description: string
  action?: ReactNode
}) {
  return (
    <div className="rounded-xl bg-paper-subtle px-4 py-5">
      <h3 className="font-semibold text-slate-900">{title}</h3>
      <p className="mt-1 text-sm leading-relaxed text-slate-700">{description}</p>
      {action && <div className="mt-3">{action}</div>}
    </div>
  )
}

export function DashboardLoading({
  label = 'Loading dashboard data',
  columns = 4,
}: {
  label?: string
  columns?: 4 | 6
}) {
  const classes = columns === 6
    ? 'grid gap-3 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-6'
    : 'grid gap-3 sm:grid-cols-2 xl:grid-cols-4'
  return (
    <div role="status" aria-label={label} className={classes}>
      <span className="sr-only">{label}</span>
      {Array.from({ length: columns }, (_, index) => (
        <div key={index} className="surface-card p-4">
          <div className="skeleton-block h-4 w-2/3" />
          <div className="skeleton-block mt-3 h-7 w-16" />
        </div>
      ))}
    </div>
  )
}

export function DashboardError({
  message,
  onRetry,
}: {
  message: string
  onRetry?: () => void
}) {
  return (
    <div role="alert" className="rounded-xl border border-red-800/20 bg-red-50 p-4 text-sm text-red-900">
      <p>{message}</p>
      {onRetry && (
        <button type="button" onClick={onRetry} className="mt-3 font-bold underline underline-offset-2">
          Try again
        </button>
      )}
    </div>
  )
}

export function DashboardRow({
  children,
  className = '',
}: {
  children: ReactNode
  className?: string
}) {
  return <div className={`flex min-w-0 flex-col gap-3 border-t border-slate-200 py-4 sm:flex-row sm:items-center sm:justify-between ${className}`}>{children}</div>
}
