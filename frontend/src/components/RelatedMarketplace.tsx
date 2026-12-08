import { useEffect, useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import { ArrowUpRightIcon } from './DesignPrimitives'

type Kind = 'destinations' | 'experiences' | 'guides'
type Entry = { slug: string; title?: string; name?: string; summary?: string; biography?: string }

export default function RelatedMarketplace({ kind }: { kind: Kind }) {
  const { slug } = useParams()
  const [entries, setEntries] = useState<Entry[]>([])
  const [destination, setDestination] = useState('')

  useEffect(() => {
    if (!slug) return
    const controller = new AbortController()
    setEntries([])
    setDestination('')
    fetch(`/api/v1/${kind}/${encodeURIComponent(slug)}`, { signal: controller.signal })
      .then(response => response.ok ? response.json() : null)
      .then((result: { data?: { destination_slug?: string }; experiences?: Entry[]; guides?: Entry[] } | null) => {
        if (!result || controller.signal.aborted) return
        setEntries(kind === 'experiences' ? result.guides || [] : result.experiences || [])
        setDestination(kind === 'experiences' ? result.data?.destination_slug || '' : '')
      })
      .catch(() => {})
    return () => controller.abort()
  }, [kind, slug])

  const target = kind === 'experiences' ? 'guides' : 'experiences'
  if (!destination && entries.length === 0) return null

  return (
    <section className="bg-paper px-4 py-10 sm:px-6" aria-label="Related marketplace listings">
      <div className="mx-auto max-w-6xl">
        {destination && (
          <p className="text-sm font-semibold text-forest">
            Destination · <Link className="underline underline-offset-4" to={`/destinations/${encodeURIComponent(destination)}`}>{destination.replaceAll('-', ' ')}</Link>
          </p>
        )}
        {entries.length > 0 && (
          <>
            <h2 className="section-heading mt-4">{kind === 'experiences' ? 'Guides offering this experience' : 'Published experiences'}</h2>
            <div className="mt-6 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
              {entries.map(entry => (
                <article key={entry.slug} className="interactive-card flex flex-col p-6">
                  <h3 className="text-xl font-bold text-forest">{entry.title || entry.name}</h3>
                  <p className="mt-2 line-clamp-3 flex-1 text-sm leading-relaxed text-slate-700">{entry.summary || entry.biography}</p>
                  <Link className="mt-4 inline-flex items-center gap-1.5 text-sm font-bold text-forest hover:underline" to={`/${target}/${encodeURIComponent(entry.slug)}`}>
                    <span>View {target === 'guides' ? 'guide' : 'experience'}</span>
                    <ArrowUpRightIcon className="h-4 w-4" />
                  </Link>
                </article>
              ))}
            </div>
          </>
        )}
      </div>
    </section>
  )
}
