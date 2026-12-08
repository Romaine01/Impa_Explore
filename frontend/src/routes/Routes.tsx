import { Suspense, lazy } from 'react'
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom'
import App from '../pages/App'
import type { Role } from '../lib/auth'
import { workspaceNavigation } from '../lib/navigation'
import { PublicFooter, PublicHeader } from '../components/PublicChrome'
import { EmptyState } from '../components/DesignPrimitives'

const AuthPage = lazy(() => import('../pages/AuthPages'))
const VerifyEmailPage = lazy(() => import('../pages/VerifyEmailPage'))
const GuideApplicationPage = lazy(() => import('../pages/GuideApplicationPage'))
const BookingPage = lazy(() => import('../pages/BookingPage'))
const PublicCatalogPage = lazy(() => import('../pages/PublicCatalogPage'))
const MarketplaceDirectory = lazy(() => import('../components/MarketplaceDirectory'))
const MarketplacePage = lazy(() => import('../pages/MarketplacePage'))
const AboutPage = lazy(() => import('../pages/MarketplacePage').then(module => ({ default: module.AboutPage })))
const GuideItineraries = lazy(() => import('../workspaces/GuideItineraries'))
const VerifiedReviews = lazy(() => import('../components/VerifiedReviews'))
const DestinationAdvisories = lazy(() => import('../components/DestinationAdvisories'))
const RelatedMarketplace = lazy(() => import('../components/RelatedMarketplace'))
const Workspace = lazy(() => import('../workspaces/Workspaces').then(module => ({ default: module.Workspace })))
const WorkspacePage = lazy(() => import('../workspaces/Workspaces').then(module => ({ default: module.WorkspacePage })))

function RouteLoading() {
  return (
    <div role="status" aria-label="Loading page" className="min-h-screen bg-paper px-4 py-12 sm:px-6">
      <div className="mx-auto max-w-5xl space-y-4">
        <div className="skeleton-block h-10 w-56" />
        <div className="skeleton-block h-48 w-full" />
      </div>
    </div>
  )
}

function PublicStatusPage({ title, description, actionLabel, actionTo }: { title: string; description: string; actionLabel: string; actionTo: string }) {
  return (
    <div className="flex min-h-screen flex-col bg-paper text-slate-900">
      <PublicHeader />
      <main className="mx-auto flex w-full max-w-2xl flex-1 items-center px-4 py-16 sm:px-6">
        <div className="w-full">
          <EmptyState asHeading="h1" title={title} description={description} actionLabel={actionLabel} actionTo={actionTo} />
        </div>
      </main>
      <PublicFooter />
    </div>
  )
}

export default function AppRoutes() {
  return (
    <BrowserRouter>
      <Suspense fallback={<RouteLoading />}>
        <Routes>
          <Route path="/" element={<App />} />
          <Route path="/about" element={<><AboutPage /><PublicFooter /></>} />
          {(['destinations', 'experiences', 'guides'] as const).map(kind => (
            <Route key={kind} path={`/${kind}`} element={<><MarketplaceDirectory kind={kind} /><PublicFooter /></>} />
          ))}
          {(['destinations', 'experiences', 'guides'] as const).map(kind => (
            <Route
              key={`${kind}-detail`}
              path={`/${kind}/:slug`}
              element={
                <>
                  <MarketplacePage kind={kind} />
                  {kind === 'destinations' && <DestinationAdvisories />}
                  <RelatedMarketplace kind={kind} />
                  {kind !== 'destinations' && <GuideItineraries kind={kind} />}
                  {kind === 'guides' && <VerifiedReviews />}
                  <PublicFooter />
                </>
              }
            />
          ))}
          <Route path="/reviews" element={<><PublicHeader /><PublicCatalogPage kind="reviews" /><PublicFooter /></>} />
          <Route path="/itineraries" element={<><PublicHeader /><PublicCatalogPage kind="itineraries" /><PublicFooter /></>} />
          <Route path="/login" element={<AuthPage mode="login" />} />
          <Route path="/register" element={<AuthPage mode="register" />} />
          <Route path="/forgot-password" element={<AuthPage mode="forgot" />} />
          <Route path="/reset-password/:token" element={<AuthPage mode="reset" />} />
          <Route path="/admin/login" element={<AuthPage mode="admin-login" />} />
          <Route
            path="/unauthorized"
            element={
              <PublicStatusPage
                title="Access denied"
                description="Your current account role does not have permission to open that workspace page."
                actionLabel="Return to home"
                actionTo="/"
              />
            }
          />
          <Route path="/verify-email" element={<VerifyEmailPage />} />
          <Route path="/apply-as-guide" element={<GuideApplicationPage />} />
          <Route path="/book/:slug" element={<BookingPage />} />
          {(['tourist', 'guide', 'admin'] as Role[]).map(role => (
            <Route key={role} path={`/${role}`} element={<Workspace role={role} />}>
              <Route index element={<Navigate to="dashboard" replace />} />
              {workspaceNavigation[role].map(page => (
                <Route key={page.path} path={page.path} element={<WorkspacePage role={role} title={page.label} />} />
              ))}
              <Route
                path="*"
                element={
                  <EmptyState
                    asHeading="h1"
                    title="Workspace page not found"
                    description="The requested workspace section does not exist or may have moved."
                    actionLabel="Back to dashboard"
                    actionTo={`/${role}/dashboard`}
                  />
                }
              />
            </Route>
          ))}
          <Route
            path="*"
            element={
              <PublicStatusPage
                title="Page not found"
                description="The page you requested does not exist or may have been moved."
                actionLabel="Back to home"
                actionTo="/"
              />
            }
          />
        </Routes>
      </Suspense>
    </BrowserRouter>
  )
}
