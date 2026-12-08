import type { Offer } from '../../lib/bookingData'

export default function ItineraryPreview({ offer }: { offer?: Offer }) {
  return (
    <aside className="surface-card h-fit p-6 lg:sticky lg:top-24">
      <h2 className="text-xl font-bold text-forest">{offer?.itinerary_title || 'Selected itinerary'}</h2>
      <p className="mt-2 text-sm text-slate-700">
        <strong className="text-forest">Meeting point:</strong> {offer?.itinerary?.meeting_point || 'Ask your guide'}
      </p>
      {!!offer?.itinerary?.activities?.length && (
        <ol className="mt-5 space-y-3">
          {offer.itinerary.activities.map((item, index) => (
            <li key={index} className="rounded-xl border border-green-900/10 bg-forest-soft/70 p-3.5 text-sm">
              <span className="font-bold text-forest">Day {item.day} · {item.time} · {item.title}</span>
              <p className="mt-1 text-slate-700">{item.details}</p>
            </li>
          ))}
        </ol>
      )}
      {offer?.inclusions && (
        <p className="mt-5 border-t border-slate-100 pt-4 text-sm text-slate-700">
          <strong className="text-forest">Includes:</strong> {offer.inclusions}
        </p>
      )}
      {offer?.exclusions && (
        <p className="mt-2.5 text-sm text-slate-700">
          <strong className="text-forest">Excludes:</strong> {offer.exclusions}
        </p>
      )}
    </aside>
  )
}
