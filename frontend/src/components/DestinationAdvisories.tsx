import { useEffect, useState } from 'react'
import { useParams } from 'react-router-dom'

type Advisory = {
  id: string
  severity: 'advisory' | 'restriction' | 'closure'
  title: string
  details: string
  access_requirements: string
  emergency_contact: string
}

const names = { advisory: 'Safety advisory', restriction: 'Activity or access restriction', closure: 'Temporary closure' }

export default function DestinationAdvisories() {
  const { slug } = useParams()
  const [items, setItems] = useState<Advisory[]>([])

  useEffect(() => {
    if (!slug) return
    const controller = new AbortController()
    fetch(`/api/v1/destinations/${encodeURIComponent(slug)}`, { signal: controller.signal })
      .then(r => r.ok ? r.json() : null)
      .then((result: { advisories?: Advisory[] } | null) => setItems(result?.advisories || []))
      .catch(() => {})
    return () => controller.abort()
  }, [slug])

  if (!items.length) return null
  return (
    <section className="mx-auto max-w-6xl px-5 pb-6" aria-labelledby="advisories-heading">
      <h2 id="advisories-heading" className="text-2xl font-bold text-forest">Current visitor notices</h2>
      <p className="mt-2 text-sm text-slate-700">Notices published by ImpaExplore after review. Always confirm current access and conditions directly with your guide. ImpaExplore is independent and is not a government tourism office or emergency service.</p>
      <ul className="mt-4 grid gap-4 md:grid-cols-2">
        {items.map(item => (
          <li key={item.id} className="rounded-2xl border border-amber-700 bg-amber-50 p-5 text-sm text-amber-950">
            <p className="font-bold">{names[item.severity]} · {item.title}</p>
            <p className="mt-2 whitespace-pre-line">{item.details}</p>
            {item.access_requirements && <p className="mt-2"><strong>Access requirements:</strong> {item.access_requirements}</p>}
            {item.emergency_contact && <p className="mt-2"><strong>Emergency contact:</strong> {item.emergency_contact}</p>}
          </li>
        ))}
      </ul>
    </section>
  )
}
