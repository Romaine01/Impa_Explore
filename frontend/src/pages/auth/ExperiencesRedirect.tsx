import { useEffect, useState } from 'react'
import { Navigate } from 'react-router-dom'
import { ADMIN_PATHS } from '../../lib/adminRoutes'
import { currentAccount, type Account } from '../../lib/auth'

/**
 * Compatible `/experiences` route guard:
 * - Authenticated verified Tourist -> `/tourist/experiences`
 * - Unverified user -> `/verify-email`
 * - Guest -> `/login?next=%2Ftourist%2Fexperiences`
 * - Admin -> `/admin/unauthorized`
 * - Guide -> `/unauthorized`
 * Never silently redirects to `/` (public landing page).
 */
export default function ExperiencesRedirect() {
  const [state, setState] = useState<'checking' | { user: Account | null }>('checking')

  useEffect(() => {
    let active = true
    currentAccount()
      .then(user => { if (active) setState({ user }) })
      .catch(() => { if (active) setState({ user: null }) })
    return () => { active = false }
  }, [])

  if (state === 'checking') {
    return (
      <main role="status" aria-label="Checking Tourist Experiences access" className="min-h-screen bg-paper px-4 py-12 sm:px-6">
        <div className="site-container space-y-4">
          <div className="skeleton-block h-10 w-56" />
          <div className="skeleton-block h-44 w-full" />
        </div>
      </main>
    )
  }

  const { user } = state
  if (!user) {
    return <Navigate to="/login?next=%2Ftourist%2Fexperiences" replace />
  }
  if (!user.email_verified) {
    return <Navigate to={user.role === 'admin' ? ADMIN_PATHS.verifyEmail : '/verify-email'} replace />
  }
  if (user.role === 'tourist') {
    return <Navigate to="/tourist/experiences" replace />
  }
  if (user.role === 'admin') {
    return <Navigate to={ADMIN_PATHS.unauthorized} replace />
  }
  return <Navigate to="/unauthorized" replace />
}
