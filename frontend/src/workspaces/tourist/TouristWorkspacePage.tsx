import AccountSettingsPanel from '../shared/AccountSettingsPanel'
import { BookingsWorkspace } from '../booking'
import { TouristExperiencesListPage } from './TouristExperiencesWorkspace'
import TouristFavoritesWorkspace from './TouristFavoritesWorkspace'
import TouristReviewsWorkspace from './TouristReviewsWorkspace'
import TouristDashboard from './TouristDashboard'

export default function TouristWorkspacePage({ title }: { title: string }) {
  if (title === 'Experiences') {
    return <TouristExperiencesListPage />
  }

  if (title === 'My Bookings') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
        <BookingsWorkspace role="tourist" />
      </section>
    )
  }

  if (title === 'Favorites') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Saved Listings</h1>
        <TouristFavoritesWorkspace />
      </section>
    )
  }

  if (title === 'My Reviews') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">My Reviews</h1>
        <TouristReviewsWorkspace />
      </section>
    )
  }

  if (title === 'Account Settings') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Account Settings</h1>
        <AccountSettingsPanel />
      </section>
    )
  }

  if (title === 'Dashboard') {
    return <TouristDashboard />
  }

  return <WorkspacePageFallback title={title} />
}

function WorkspacePageFallback({ title }: { title: string }) {
  return (
    <section>
      <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
      <div className="surface-card mt-8 p-8">
        <p className="text-sm text-slate-700">Choose a section from the sidebar navigation.</p>
      </div>
    </section>
  )
}
