import AdminApplications from './AdminApplications'
import AdminCoverEditor from './AdminCoverEditor'
import AdminDestinationSafety from './AdminDestinationSafety'
import { AdminDashboardOverview, AdminSystemSettingsPanel, AdminUsersPanel } from './AdminOverview'
import AdminReports from './AdminReports'
import ListingDetailsEditor from './ListingDetailsEditor'
import { AdminGuideProfiles, AdminMarketplace } from '../marketplace/MarketplaceEditors'

export default function AdminWorkspacePage({ title }: { title: string }) {
  if (title === 'Dashboard') {
    return <AdminDashboardOverview />
  }

  if (title === 'Manage Destinations') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
        <AdminMarketplace kind="destinations" />
        <ListingDetailsEditor kind="destinations" />
        <AdminCoverEditor kind="destinations" />
        <AdminDestinationSafety />
      </section>
    )
  }

  if (title === 'Guide Applications') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Guide Applications</h1>
        <AdminApplications />
      </section>
    )
  }

  if (title === 'Reports') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Reports & Moderation</h1>
        <AdminReports />
      </section>
    )
  }

  if (title === 'Manage Guides') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Manage Guides</h1>
        <AdminGuideProfiles />
      </section>
    )
  }

  if (title === 'Users') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">Users & Roles</h1>
        <AdminUsersPanel />
      </section>
    )
  }

  if (title === 'System Settings') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">System Settings</h1>
        <AdminSystemSettingsPanel />
      </section>
    )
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
