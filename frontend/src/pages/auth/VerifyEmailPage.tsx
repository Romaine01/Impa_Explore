import { useEffect, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { PublicFooter, PublicHeader } from '../../components/public/PublicChrome'
import { authRequest, currentAccount, homeFor, type Account } from '../../lib/auth'
import { ADMIN_PATHS } from '../../lib/adminRoutes'
import AdminAuthLayout from '../../layouts/AdminAuthLayout'

export default function VerifyEmailPage({ admin = false }: { admin?: boolean }) {
  const navigate = useNavigate()
  const [account, setAccount] = useState<Account | null>(null)
  const [busy, setBusy] = useState(false)
  const [message, setMessage] = useState('')
  const [error, setError] = useState('')

  useEffect(() => {
    currentAccount()
      .then(user => {
        const loginPath = admin ? ADMIN_PATHS.login : '/login'
        if (!user) { navigate(loginPath, { replace: true }); return }
        if (admin && user.role !== 'admin') { navigate(ADMIN_PATHS.unauthorized, { replace: true }); return }
        if (!admin && user.role === 'admin') {
          navigate(user.email_verified ? homeFor(user.role) : ADMIN_PATHS.verifyEmail, { replace: true })
          return
        }
        if (user.email_verified) { navigate(homeFor(user.role), { replace: true }); return }
        setAccount(user)
      })
      .catch(() => setError('Could not check your verification status.'))
  }, [navigate])

  async function resend() {
    setBusy(true); setError(''); setMessage('')
    try {
      const result = await authRequest<{ message: string }>('/api/v1/auth/verify-email')
      setMessage(result.message)
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not send a verification link.')
    } finally {
      setBusy(false)
    }
  }

  async function signOut() {
    try {
      await authRequest('/api/v1/auth/logout')
      navigate(admin ? ADMIN_PATHS.login : '/login', { replace: true })
    } catch {
      setError('Could not sign out.')
    }
  }

  const content = (
    <section className="surface-card w-full max-w-md p-6 sm:p-9">
      <h1 className="display-heading text-3xl">Verify your email</h1>
      <p className="mt-3 text-sm leading-relaxed text-slate-700">
        Open the verification link sent to <strong className="text-slate-900">{account?.email || 'your email address'}</strong> to activate your ImpaExplore workspace.
      </p>
      {message && (
        <p role="status" className="mt-5 rounded-xl border border-green-900/15 bg-forest-soft p-3.5 text-sm font-medium text-forest">
          {message}
        </p>
      )}
      {error && (
        <p role="alert" className="mt-5 rounded-xl border border-red-900/15 bg-red-50 p-3.5 text-sm text-red-800">
          {error}
        </p>
      )}
      <div className="mt-7 grid gap-3">
        <button type="button" onClick={resend} disabled={busy || !account} className="btn-primary w-full">
          {busy ? 'Sending…' : 'Resend verification email'}
        </button>
        <button type="button" onClick={signOut} className="btn-secondary w-full">
          Sign out
        </button>
      </div>
    </section>
  )

  if (admin) {
    return <AdminAuthLayout>{content}</AdminAuthLayout>
  }

  return (
    <div className="flex min-h-screen flex-col bg-paper text-slate-900">
      <PublicHeader />
      <main className="flex flex-1 items-center justify-center px-4 py-12 sm:py-16">
        {content}
      </main>
      <PublicFooter />
    </div>
  )
}
