import { useSearchParams } from 'react-router-dom'
import AccountSettingsPanel from '../shared/AccountSettingsPanel'
import { BookingsWorkspace, GuideTourSetup } from '../booking'
import GuideDestinationsManager from './GuideDestinationsManager'
import GuideGallery from './GuideGallery'
import ItineraryEditor from './ItineraryEditor'
import { GuideProfileEditor } from '../marketplace/MarketplaceEditors'
import GuideDashboard from './GuideDashboard'

export default function GuideWorkspacePage({ title }: { title: string }) {
  const [params, setParams] = useSearchParams()
  const profileTabs = ['Public Profile', 'Destinations & Services', 'Itineraries', 'Photo Gallery', 'Social Media', 'Settings']
  const tab = profileTabs.includes(params.get('section') || '') ? params.get('section') || 'Public Profile' : 'Public Profile'

  function selectTab(next: string) {
    setParams(next === 'Public Profile' ? {} : { section: next }, { replace: true })
  }

  function tabKey(event: React.KeyboardEvent<HTMLButtonElement>, index: number) {
    const offset = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0
    if (!offset && event.key !== 'Home' && event.key !== 'End') return
    event.preventDefault()
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? profileTabs.length - 1 : (index + offset + profileTabs.length) % profileTabs.length
    selectTab(profileTabs[next])
    const buttons = event.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>('[role="tab"]')
    buttons?.[next]?.focus()
  }

  if (title === 'Bookings') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">{title}</h1>
        <BookingsWorkspace role="guide" />
      </section>
    )
  }

  if (title === 'Dashboard') {
    return <GuideDashboard />
  }

  if (title === 'My Profile') {
    return (
      <section>
        <h1 className="display-heading text-3xl sm:text-4xl">My Profile</h1>
        <div className="mt-6 flex gap-2 overflow-x-auto border-b border-slate-200 pb-3" role="tablist" aria-label="Profile sections">
          {profileTabs.map((item, index) => (
            <button
              key={item}
              id={`profile-tab-${index}`}
              type="button"
              role="tab"
              aria-selected={tab === item}
              aria-controls="profile-panel"
              tabIndex={tab === item ? 0 : -1}
              onKeyDown={event => tabKey(event, index)}
              onClick={() => selectTab(item)}
              className={`min-h-11 shrink-0 rounded-xl px-4 py-2.5 text-sm font-bold transition-colors ${
                tab === item ? 'bg-forest text-white' : 'border border-green-950/10 bg-white text-slate-700 hover:bg-forest-soft hover:text-forest'
              }`}
            >
              {item}
            </button>
          ))}
        </div>
        <div id="profile-panel" role="tabpanel" aria-labelledby={`profile-tab-${profileTabs.indexOf(tab)}`} tabIndex={0}>
          {['Public Profile', 'Destinations & Services', 'Social Media'].includes(tab) && <GuideProfileEditor section={tab} />}
          {tab === 'Destinations & Services' && <GuideDestinationsManager />}
          {tab === 'Destinations & Services' && <GuideTourSetup />}
          {tab === 'Itineraries' && <ItineraryEditor />}
          {tab === 'Photo Gallery' && <GuideGallery />}
          {tab === 'Settings' && <AccountSettingsPanel />}
        </div>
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
