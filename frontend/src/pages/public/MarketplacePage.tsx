import { useEffect, useMemo, useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router-dom'
import ConfirmDialog from '../../components/shared/ConfirmDialog'
import { ArrowUpRightIcon, BookmarkIcon, Breadcrumbs, EmptyState, MountainIcon, SkeletonGrid } from '../../components/shared/DesignPrimitives'
import { PublicHeader } from '../../components/public/PublicChrome'
import { authRequest, currentAccount } from '../../lib/auth'
import { isFavorite, toggleFavorite } from '../../lib/favorites'
import { TOURIST_PATHS } from '../../lib/navigation'
import { listGuideFavorites, removeGuideFavorite, saveGuideFavorite } from '../../lib/guideFavorites'

type Kind = 'destinations' | 'tours' | 'guides'
type Listing = { slug: string; title?: string; name?: string; summary?: string; description?: string; biography?: string; cover_image?: string; cover_alt?: string; image_url?: string; category?: string; specialties?: string[]; activities?: string[]; services?: string; messenger_url?: string; instagram_url?: string; facebook_url?: string; tiktok_url?: string; youtube_url?: string; location?: string; accessibility?: string; safety_reminders?: string; entrance_information?: string; difficulty?: string; estimated_duration?: string; duration_type?: string; tour_type?: string; destination_slug?: string; transportation?: string; inclusions?: string; exclusions?: string; starting_price?: string; published?: boolean }
const labels: Record<Kind, string> = { destinations: 'Destinations', tours: 'Guided Tours', guides: 'Find Local Guides' }
const nouns: Record<Kind, string> = { destinations: 'destinations', tours: 'guided tours', guides: 'local guides' }
const single: Record<Kind, string> = { destinations: 'Destination', tours: 'Guided Tour', guides: 'Guide' }
const valid = (value: unknown): value is Listing => !!value && typeof value === 'object' && typeof (value as Listing).slug === 'string'
const safeUrl = (value?: string) => {
  if (!value) return undefined
  if (value.startsWith('/api/v1/media/')) return value
  try {
    const url = new URL(value)
    return url.protocol === 'https:' ? url.href : undefined
  } catch {
    return undefined
  }
}
const safeMessenger = (value?: string) => { const secure = safeUrl(value); if (!secure) return undefined; const host = new URL(secure).hostname; return ['m.me', 'messenger.com', 'www.messenger.com', 'facebook.com', 'www.facebook.com'].includes(host) ? secure : undefined }
const terms = (value?: string[] | string) => Array.isArray(value) ? value : typeof value === 'string' ? value.split(',').map(part => part.trim()).filter(Boolean) : []

function VisitorFacts({ item, kind }: { item: Listing; kind: Kind }) {
  const facts = [
    ['Category', item.category],
    ['Specialties', terms(item.specialties).join(', ')],
    ['Services', item.services],
    ['Difficulty', item.difficulty],
    ['Estimated duration', item.estimated_duration || item.duration_type],
    ['Tour type', item.tour_type],
    ['Destination', item.destination_slug?.replaceAll('-', ' ')],
    ['Access', item.accessibility],
    ['Entrance information', item.entrance_information],
    ['Transportation', item.transportation],
    ['Inclusions', item.inclusions],
    ['Exclusions', item.exclusions],
    ['Starting price', kind === 'guides' ? undefined : item.starting_price],
  ].filter((entry): entry is [string, string] => !!entry[1])
  const socials = kind === 'guides' ? [
    ['Instagram', item.instagram_url],
    ['Facebook', item.facebook_url],
    ['TikTok', item.tiktok_url],
    ['YouTube', item.youtube_url],
  ].filter((entry): entry is [string, string] => !!safeUrl(entry[1])) : []
  if (!facts.length && !socials.length) return null
  return (
    <section className="mt-10" aria-label="Visitor information">
      <h2 className="section-heading">Visitor details</h2>
      {facts.length > 0 && (
        <dl className="mt-4 grid gap-3.5 sm:grid-cols-2">
          {facts.map(([label, value]) => (
            <div key={label} className="surface-card p-4">
              <dt className="text-xs font-bold uppercase tracking-wider text-forest">{label}</dt>
              <dd className="mt-1.5 whitespace-pre-line text-sm text-slate-800">{value}</dd>
            </div>
          ))}
        </dl>
      )}
      {socials.length > 0 && (
        <nav aria-label="Guide social links" className="mt-5 flex flex-wrap gap-3">
          {socials.map(([label, url]) => (
            <a key={label} href={safeUrl(url)} target="_blank" rel="noopener noreferrer" className="btn-secondary btn-sm">
              <span>{label}</span>
              <ArrowUpRightIcon className="h-3.5 w-3.5" />
            </a>
          ))}
        </nav>
      )}
    </section>
  )
}

function ListingCard({ item, kind }: { item: Listing; kind: Kind }) {
  const image = safeUrl(item.cover_image || item.image_url)
  const title = item.title || item.name || 'Untitled listing'
  return (
    <article className="interactive-card flex flex-col overflow-hidden">
      <div className="aspect-[16/10] overflow-hidden bg-forest-soft">
        {image ? (
          <img src={image} alt={item.cover_alt || title} loading="lazy" className="card-media h-full w-full object-cover" />
        ) : (
          <div className="flex h-full w-full items-center justify-center text-forest/40">
            <MountainIcon className="h-10 w-10" />
          </div>
        )}
      </div>
      <div className="flex flex-1 flex-col p-6">
        <h2 className="text-xl font-bold text-forest">{title}</h2>
        <p className="mt-2.5 line-clamp-3 flex-1 text-sm leading-relaxed text-slate-700">{item.summary || item.biography || item.description || 'Details will be added after verification.'}</p>
        <Link to={`/${kind}/${encodeURIComponent(item.slug)}`} className="mt-5 inline-flex items-center gap-1.5 text-sm font-bold text-forest hover:underline">
          <span>View {single[kind].toLowerCase()}</span>
          <ArrowUpRightIcon className="h-4 w-4" />
        </Link>
      </div>
    </article>
  )
}

export default function MarketplacePage({ kind, workspace = false }: { kind: Kind; workspace?: boolean }) {
  const navigate = useNavigate()
  const { slug } = useParams()
  const [routeParams] = useSearchParams()
  const touristGuideContext = kind === 'guides' && (workspace || routeParams.get('from') === 'tourist')
  const [items, setItems] = useState<Listing[]>([])
  const [status, setStatus] = useState<'loading' | 'ready' | 'error' | 'missing'>('loading')
  const [query, setQuery] = useState('')
  const [page, setPage] = useState(1)
  const [signedIn, setSignedIn] = useState(false)
  const [accountRole, setAccountRole] = useState('')
  const [saved, setSaved] = useState(false)
  const [favoriteBusy, setFavoriteBusy] = useState(false)
  const [favoriteError, setFavoriteError] = useState('')
  const [reportOpen, setReportOpen] = useState(false)
  const [reportCategory, setReportCategory] = useState('misleading_guide_info')
  const [reportSummary, setReportSummary] = useState('')
  const [reportBusy, setReportBusy] = useState(false)
  const [reportError, setReportError] = useState('')
  const [reportNotice, setReportNotice] = useState('')
  const favoriteKind = kind

  useEffect(() => {
    currentAccount().then(acc => { setSignedIn(!!acc && acc.email_verified); setAccountRole(acc?.role || '') }).catch(() => {})
  }, [])

  useEffect(() => {
    if (!slug) return
    if (favoriteKind === 'guides') {
      if (accountRole === 'tourist') listGuideFavorites().then(items => setSaved(items.some(item => item.slug === slug))).catch(() => {})
      return
    }
    setSaved(isFavorite(favoriteKind, slug))
  }, [favoriteKind, slug, accountRole])

  useEffect(() => {
    const controller = new AbortController()
    setStatus('loading')
    fetch(`/api/v1/${kind}${slug ? `/${encodeURIComponent(slug)}` : ''}`, { signal: controller.signal })
      .then(async response => {
        if (response.status === 404) { setStatus('missing'); return null }
        if (!response.ok) throw new Error('Unavailable')
        return response.json() as Promise<{ data: unknown }>
      })
      .then(result => {
        if (!result) return
        const raw = result.data
        setItems((slug ? [raw] : Array.isArray(raw) ? raw : []).filter(valid).map(item => ({
          ...item,
          activities: terms(item.activities),
          specialties: terms(item.specialties),
          messenger_url: safeMessenger(item.messenger_url),
        })))
        setStatus('ready')
      })
      .catch(() => { if (!controller.signal.aborted) setStatus('error') })
    return () => controller.abort()
  }, [kind, slug])

  const filtered = useMemo(
    () => items.filter(item => `${item.title || item.name || ''} ${item.summary || item.biography || ''} ${item.category || ''} ${terms(item.specialties).join(' ')} ${terms(item.activities).join(' ')}`.toLocaleLowerCase().includes(query.toLocaleLowerCase())),
    [items, query],
  )
  const item = slug ? items[0] : undefined
  const heading = item ? (item.title || item.name || labels[kind]) : slug && status === 'missing' ? `${single[kind]} not found` : labels[kind]

  return (
    <div className="bg-paper text-slate-900">
      <a href="#content" className="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:rounded-lg focus:bg-white focus:p-3 focus:font-semibold focus:text-forest">Skip to content</a>
      {!workspace && <PublicHeader />}
      <main id="content" className="site-container py-10 sm:py-14">
        <Breadcrumbs items={slug ? [{ label: touristGuideContext ? 'Tourist Dashboard' : 'Home', to: touristGuideContext ? TOURIST_PATHS.dashboard : '/' }, { label: labels[kind], to: touristGuideContext ? TOURIST_PATHS.guides : `/${kind}` }, { label: heading }] : [{ label: 'Home', to: '/' }, { label: labels[kind] }]} />
        <div className="mt-4 flex flex-wrap items-start justify-between gap-4">
          <div>
            <h1 className="display-heading text-4xl sm:text-5xl">{heading}</h1>
            {kind === 'guides' && item && (
              <p className="mt-2 inline-flex items-center rounded-full bg-forest-soft px-3.5 py-1 text-xs font-bold text-forest">
                Approved by ImpaExplore for platform participation
              </p>
            )}
          </div>
          {item && (kind !== 'guides' || !signedIn || accountRole === 'tourist') && (
            <button
              type="button"
              disabled={favoriteBusy}
              aria-pressed={saved}
              onClick={async () => {
                if (!signedIn) {
                  navigate(`/login?next=${encodeURIComponent(kind === 'guides' ? TOURIST_PATHS.guides : window.location.pathname)}`)
                  return
                }
                if (kind === 'guides') {
                  setFavoriteBusy(true); setFavoriteError('')
                  try {
                    if (saved) await removeGuideFavorite(item.slug); else await saveGuideFavorite(item.slug)
                    setSaved(!saved)
                  } catch { setFavoriteError('Could not update saved guides. Please try again.') }
                  finally { setFavoriteBusy(false) }
                  return
                }
                toggleFavorite({
                  kind: favoriteKind,
                  slug: item.slug,
                  title: item.title || item.name || item.slug,
                  summary: item.summary || item.biography || item.description || '',
                })
                setSaved(isFavorite(favoriteKind, item.slug))
              }}
              className="btn-secondary btn-sm"
            >
              <BookmarkIcon filled={saved} />
              <span>{favoriteBusy ? 'Saving…' : saved ? 'Saved to favorites' : 'Save'}</span>
            </button>
          )}
        </div>
        {favoriteError && <p role="alert" className="mt-2 text-sm font-semibold text-red-800">{favoriteError}</p>}

        {status === 'loading' && <SkeletonGrid count={slug ? 2 : 6} />}
        {status === 'error' && (
          <div className="mt-8">
            <EmptyState title="Listing temporarily unavailable" description="Please try reloading this page in a moment." actionLabel={`Back to ${nouns[kind]}`} actionTo={touristGuideContext ? TOURIST_PATHS.guides : `/${kind}`} />
          </div>
        )}
        {status === 'missing' && (
          <div className="mt-8">
            <EmptyState title={`${single[kind]} not found`} description="This listing is not currently published or may have been temporarily closed." actionLabel={`Browse ${nouns[kind]}`} actionTo={touristGuideContext ? TOURIST_PATHS.guides : `/${kind}`} />
          </div>
        )}

        {status === 'ready' && !slug && (
          <>
            <p className="mt-4 max-w-2xl text-base text-slate-700">Explore information published by ImpaExplore and approved local guides.</p>
            <label className="field-label mt-8 max-w-lg">
              Search {labels[kind].toLowerCase()}
              <input type="search" value={query} onChange={e => { setQuery(e.target.value); setPage(1) }} placeholder="Search by name or activity" className="field-input" />
            </label>
            {filtered.length ? (
              <>
                <div className="listing-card-grid mt-8">
                  {filtered.slice((page - 1) * 9, page * 9).map(entry => <ListingCard key={entry.slug} item={entry} kind={kind} />)}
                </div>
                <div className="mt-8 flex gap-3">
                  {page > 1 && <button type="button" onClick={() => setPage(page - 1)} className="btn-secondary btn-sm">Previous</button>}
                  {page * 9 < filtered.length && <button type="button" onClick={() => setPage(page + 1)} className="btn-secondary btn-sm">Next</button>}
                </div>
              </>
            ) : (
              <div className="mt-8">
                <EmptyState title={query ? 'No listings match your search' : 'No verified listings published yet'} description="Check back soon as verified destinations and guide profiles are added." />
              </div>
            )}
          </>
        )}

        {status === 'ready' && item && (
          <div className="mt-8 grid gap-8 lg:grid-cols-[minmax(0,2fr)_minmax(18rem,1fr)]">
            <div>
              {safeUrl(item.cover_image || item.image_url) && (
                <div className="overflow-hidden rounded-2xl border border-green-950/10 bg-forest-soft">
                  <img src={safeUrl(item.cover_image || item.image_url)} alt={item.title || item.name || ''} className="aspect-[16/9] w-full object-cover" />
                </div>
              )}
              <p className="mt-7 max-w-prose whitespace-pre-line text-base leading-8 text-slate-800 sm:text-lg">
                {item.description || item.biography || item.summary}
              </p>

              {item.activities?.length ? (
                <section className="mt-9">
                  <h2 className="section-heading">Activities</h2>
                  <div className="mt-3 flex flex-wrap gap-2">
                    {item.activities.map(act => (
                      <span key={act} className="rounded-full border border-green-950/15 bg-white px-3.5 py-1.5 text-xs font-semibold text-forest">{act}</span>
                    ))}
                  </div>
                </section>
              ) : null}

              {item.safety_reminders && (
                <section className="mt-9 rounded-2xl border border-amber-700/30 bg-amber-50/70 p-5">
                  <h2 className="text-lg font-bold text-amber-950">Visitor & trail reminders</h2>
                  <p className="mt-2 whitespace-pre-line text-sm leading-relaxed text-amber-950">{item.safety_reminders}</p>
                </section>
              )}

              <VisitorFacts item={item} kind={kind} />
            </div>

            <aside className="surface-card h-fit p-6 lg:sticky lg:top-24">
              <h2 className="text-lg font-bold text-forest">Plan your visit</h2>
              {item.location && <p className="mt-2 text-sm text-slate-700">Location: <strong>{item.location}</strong></p>}
              {kind !== 'guides' && item.starting_price && <p className="mt-1 text-sm text-slate-700 tabular-nums">From: <strong>{item.starting_price}</strong></p>}

              {kind === 'guides' && safeUrl(item.messenger_url) ? (
                <div className="mt-5 space-y-2">
                  <a href={safeUrl(item.messenger_url)} target="_blank" rel="noopener noreferrer" className="btn-primary w-full">
                    <span>Message on Messenger</span>
                    <ArrowUpRightIcon />
                  </a>
                  <p className="text-xs text-slate-600">External chat opens on Messenger. Ask a guide about schedules and tour arrangements.</p>
                </div>
              ) : kind === 'tours' ? (
                <div className="mt-5 space-y-3">
                  <Link to={`/book/${encodeURIComponent(item.slug)}`} className="btn-primary w-full">Request a guided tour</Link>
                  <Link to="/guides" className="btn-secondary w-full">Find Local Guides</Link>
                  <p className="text-xs leading-relaxed text-slate-600">Compare guide itineraries, transportation options, and direct booking policies.</p>
                </div>
              ) : kind === 'destinations' ? (
                <div className="mt-5 space-y-3">
                  <Link to="/guides" className="btn-secondary w-full">Find Local Guides</Link>
                  <p className="text-xs leading-relaxed text-slate-600">Ask guides about current access and local arrangements.</p>
                </div>
              ) : null}

              {signedIn && kind === 'guides' && (
                <button
                  type="button"
                  onClick={() => {
                    setReportCategory('misleading_guide_info')
                    setReportSummary('')
                    setReportError('')
                    setReportOpen(true)
                  }}
                  className="btn-secondary btn-sm mt-4 w-full text-slate-700"
                >
                  Report listing or safety concern
                </button>
              )}
              {reportNotice && <p role="status" className="mt-3 text-xs font-semibold text-forest">{reportNotice}</p>}
            </aside>

            <ConfirmDialog
              open={reportOpen}
              title="Report listing or photograph"
              description="Provide verified details for platform moderation. Administrators review content and safety reports without altering unrelated bookings."
              confirmLabel="Submit report"
              reasonLabel="Details & evidence"
              minReasonLength={10}
              busy={reportBusy}
              error={reportError}
              canConfirm={reportSummary.trim().length >= 10}
              onCancel={() => setReportOpen(false)}
              onConfirm={notes => {
                setReportBusy(true); setReportError('')
                authRequest('/api/v1/reports/content', {
                  category: reportCategory,
                  target_type: kind === 'guides' ? (reportCategory === 'inappropriate_photograph' ? 'photograph' : 'guide_profile') : 'experience',
                  target_id: item.slug,
                  guide_slug: kind === 'guides' ? item.slug : null,
                  experience_title: item.title || item.name || '',
                  summary: reportSummary.trim(),
                  evidence_notes: notes,
                })
                  .then(() => { setReportOpen(false); setReportNotice('Report submitted for moderation review.') })
                  .catch((err: unknown) => setReportError(err instanceof Error ? err.message : 'Could not submit report.'))
                  .finally(() => setReportBusy(false))
              }}
            >
              <div className="space-y-3">
                <label className="field-label">
                  Category
                  <select value={reportCategory} onChange={e => setReportCategory(e.target.value)} className="field-input">
                    <>
                      <option value="misleading_guide_info">Misleading guide information</option>
                      <option value="inappropriate_photograph">Inappropriate photograph</option>
                      <option value="unsafe_tour_experience">Unsafe tour practice</option>
                    </>
                  </select>
                </label>
                <label className="field-label">
                  Short summary (at least 10 characters)
                  <input required minLength={10} maxLength={300} value={reportSummary} onChange={e => setReportSummary(e.target.value)} className="field-input" />
                </label>
              </div>
            </ConfirmDialog>
          </div>
        )}
      </main>
    </div>
  )
}

export function AboutPage() {
  return (
    <div className="bg-paper text-slate-900">
      <a href="#content" className="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:rounded-lg focus:bg-white focus:p-3 focus:font-semibold focus:text-forest">Skip to content</a>
      <PublicHeader />
      <main id="content" className="reading-container py-12 sm:py-20">
        <Breadcrumbs items={[{ label: 'Home', to: '/' }, { label: 'About ImpaExplore' }]} />
        <h1 className="display-heading mt-4 text-4xl sm:text-5xl">About ImpaExplore</h1>
        <div className="surface-card mt-8 space-y-5 p-6 sm:p-10">
          <p className="text-base leading-8 text-slate-800 sm:text-lg">
            ImpaExplore helps travelers discover published destinations and connect directly with independent local tour guides in Impasug-ong, Bukidnon. Guide profiles, trail experiences, and safety advisories are reviewed before publication.
          </p>
          <p className="text-sm leading-relaxed text-slate-700 sm:text-base">
            <strong>Platform independence:</strong> ImpaExplore is an independent tourism marketplace and is not affiliated with the Municipal Tourism Office, LGU Impasug-ong, or Department of Tourism.
          </p>
          <p className="text-sm leading-relaxed text-slate-700 sm:text-base">
            <strong>Direct external payments:</strong> Guides set their own package rates, Joiners seat fees, transportation arrangements, and booking policies. Reservation fees and tour balances are settled directly between travelers and guides; ImpaExplore never collects or holds tourist funds.
          </p>
          <div className="flex flex-wrap gap-3 pt-3">
            <Link to="/guides" className="btn-primary">Find local guides</Link>
            <Link to="/destinations" className="btn-secondary">Explore destinations</Link>
          </div>
        </div>
      </main>
    </div>
  )
}
