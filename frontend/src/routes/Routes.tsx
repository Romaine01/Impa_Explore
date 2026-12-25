import { Suspense, lazy } from 'react'
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom'
import HomePage from '../pages/public/HomePage'
import type { Role } from '../lib/auth'
import { workspaceNavigation } from '../lib/navigation'
import { PublicFooter, PublicHeader } from '../components/public/PublicChrome'
import { EmptyState } from '../components/shared/DesignPrimitives'
import { ADMIN_PATHS, adminPages } from '../lib/adminRoutes'
import ExperiencesRedirect from '../pages/auth/ExperiencesRedirect'

const AuthPage = lazy(() => import('../pages/auth/AuthPages'))
const AdminMfaPage = lazy(() => import('../pages/admin/AdminMfaPage'))
const VerifyEmailPage = lazy(() => import('../pages/auth/VerifyEmailPage'))
const AdminStatusPage = lazy(() => import('../pages/admin/AdminStatusPage'))
const GuideApplicationPage = lazy(() => import('../pages/guide/GuideApplicationPage'))
const BookingPage = lazy(() => import('../pages/booking/BookingPage'))
const PublicCatalogPage = lazy(() => import('../pages/public/PublicCatalogPage'))
const MarketplaceDirectory = lazy(() => import('../components/public/MarketplaceDirectory'))
const GuideMarketplace = lazy(() => import('../components/public/GuideMarketplace'))
const MarketplacePage = lazy(() => import('../pages/public/MarketplacePage'))
const AboutPage = lazy(() => import('../pages/public/MarketplacePage').then(module => ({ default: module.AboutPage })))
const GuideItineraries = lazy(() => import('../components/public/GuideItineraries'))
const VerifiedReviews = lazy(() => import('../components/public/VerifiedReviews'))
const DestinationAdvisories = lazy(() => import('../components/public/DestinationAdvisories'))
const RelatedMarketplace = lazy(() => import('../components/public/RelatedMarketplace'))
const WorkspaceLayout = lazy(() => import('../layouts/WorkspaceLayout').then(module => ({ default: module.WorkspaceLayout })))
const AdminLayout = lazy(() => import('../layouts/AdminLayout'))
const WorkspacePage = lazy(() => import('../workspaces/WorkspacePage'))
const AdminWorkspacePage = lazy(() => import('../workspaces/admin/AdminWorkspacePage'))
const TouristExperienceCreatePage = lazy(() => import('../workspaces/tourist/TouristExperiencesWorkspace').then(module => ({ default: module.TouristExperienceCreatePage })))
const TouristExperienceDetailPage = lazy(() => import('../workspaces/tourist/TouristExperiencesWorkspace').then(module => ({ default: module.TouristExperienceDetailPage })))
const TouristGuidedToursPage = lazy(() => import('../workspaces/tourist/TouristGuidedToursWorkspace').then(module => ({ default: module.TouristGuidedToursPage })))
const TouristGuidedTourDetailPage = lazy(() => import('../workspaces/tourist/TouristGuidedToursWorkspace').then(module => ({ default: module.TouristGuidedTourDetailPage })))

function RouteLoading() {
  return (
    <div role="status" aria-label="Loading page" className="min-h-screen bg-paper py-12 sm:py-16">
      <div className="site-container space-y-4">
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
          <Route path="/" element={<HomePage />} />
          <Route path="/about" element={<><AboutPage /><PublicFooter /></>} />
          <Route path="/experiences" element={<ExperiencesRedirect />} />
          <Route path="/experiences/*" element={<ExperiencesRedirect />} />
          {(['destinations', 'tours', 'guides'] as const).map(kind => (
            <Route key={kind} path={`/${kind}`} element={<>{kind === 'guides' ? <GuideMarketplace /> : <MarketplaceDirectory kind={kind} />}<PublicFooter /></>} />
          ))}
          {(['destinations', 'tours', 'guides'] as const).map(kind => (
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
          <Route path={ADMIN_PATHS.login} element={<AuthPage mode="admin-login" />} />
          <Route path={ADMIN_PATHS.mfaSetup} element={<AdminMfaPage mode="setup" />} />
          <Route path={ADMIN_PATHS.mfaChallenge} element={<AdminMfaPage mode="challenge" />} />
          <Route path={ADMIN_PATHS.forgotPassword} element={<AuthPage mode="admin-forgot" />} />
          <Route path={ADMIN_PATHS.resetPassword} element={<AuthPage mode="admin-reset" />} />
          <Route path={ADMIN_PATHS.verifyEmail} element={<VerifyEmailPage admin />} />
          <Route path={ADMIN_PATHS.unauthorized} element={<AdminStatusPage status="unauthorized" />} />
          <Route path={ADMIN_PATHS.notFound} element={<AdminStatusPage status="not-found" />} />
          <Route path={ADMIN_PATHS.root} element={<AdminLayout />}>
            <Route index element={<Navigate to="dashboard" replace />} />
            <Route path="system" element={<Navigate to={ADMIN_PATHS.users} replace />} />
            {adminPages.map(page => (
              <Route key={page.id} path={page.path} element={<AdminWorkspacePage title={page.title} />} />
            ))}
            <Route path="*" element={<Navigate to={ADMIN_PATHS.notFound} replace />} />
          </Route>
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
          {(['tourist', 'guide'] as const satisfies readonly Role[]).map(role => (
            <Route key={role} path={`/${role}`} element={<WorkspaceLayout role={role} />}>
              <Route index element={<Navigate to="dashboard" replace />} />
              {role === 'tourist' && (
                <>
                  <Route path="guides" element={<GuideMarketplace workspace />} />
                  <Route
                    path="guides/:slug"
                    element={
                      <>
                        <MarketplacePage kind="guides" workspace />
                        <GuideItineraries kind="guides" workspace />
                        <VerifiedReviews />
                      </>
                    }
                  />
                  <Route path="experiences/create" element={<TouristExperienceCreatePage />} />
                  <Route path="experiences/:id" element={<TouristExperienceDetailPage />} />
                  <Route path="tours" element={<TouristGuidedToursPage />} />
                  <Route path="tours/:slug" element={<TouristGuidedTourDetailPage />} />
                  <Route path="tours/:slug/book" element={<BookingPage workspace />} />
                </>
              )}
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
