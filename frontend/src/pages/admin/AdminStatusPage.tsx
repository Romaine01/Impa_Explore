import { Link } from 'react-router-dom'
import AdminAuthLayout from '../../layouts/AdminAuthLayout'
import { ADMIN_PATHS } from '../../lib/adminRoutes'

export default function AdminStatusPage({ status }: { status: 'unauthorized' | 'not-found' }) {
  const unauthorized = status === 'unauthorized'

  return (
    <AdminAuthLayout>
      <section className="surface-card w-full max-w-lg p-6 sm:p-9">
        <p className="text-sm font-bold uppercase tracking-wide text-forest">{unauthorized ? '403 · Access denied' : '404 · Page not found'}</p>
        <h1 className="display-heading mt-3 text-3xl">{unauthorized ? 'Admin access required' : 'Admin page not found'}</h1>
        <p className="mt-3 text-sm leading-relaxed text-slate-700">
          {unauthorized
            ? 'This area is restricted to authorized administrators. Your account cannot access the Admin Portal.'
            : 'The requested Admin Portal page does not exist or may have moved.'}
        </p>
        <Link
          to={unauthorized ? ADMIN_PATHS.login : ADMIN_PATHS.dashboard}
          className="btn-primary btn-sm mt-6"
        >
          {unauthorized ? 'Admin sign in' : 'Back to Admin dashboard'}
        </Link>
      </section>
    </AdminAuthLayout>
  )
}
