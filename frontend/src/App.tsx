import { useEffect, useState } from 'react'

const sections = ['Destinations', 'Experiences', 'Find Guides'] as const
type Section = (typeof sections)[number]
type Destination = { slug: string; title: string; summary: string; locale: string }

function App() {
  const [section, setSection] = useState<Section>('Destinations')
  const [menuOpen, setMenuOpen] = useState(false)
  const [destinations, setDestinations] = useState<Destination[]>([])
  const [catalogStatus, setCatalogStatus] = useState<'loading' | 'ready' | 'unavailable'>('loading')

  useEffect(() => {
    const controller = new AbortController()
    fetch('/api/v1/destinations', { signal: controller.signal })
      .then(response => {
        if (!response.ok) throw new Error('Catalog unavailable')
        return response.json() as Promise<{ data: Destination[] }>
      })
      .then(result => { setDestinations(result.data); setCatalogStatus('ready') })
      .catch(() => { if (!controller.signal.aborted) setCatalogStatus('unavailable') })
    return () => controller.abort()
  }, [])

  const selectSection = (next: Section) => {
    setSection(next)
    setMenuOpen(false)
    document.getElementById('explore')?.scrollIntoView({ behavior: 'smooth' })
  }

  return <div className="min-h-screen bg-paper text-slate-900">
    <a href="#main" className="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:bg-white focus:p-3">Skip to content</a>
    <header className="border-b border-green-900/10 bg-paper">
      <div className="mx-auto flex max-w-6xl items-center justify-between px-5 py-5">
        <a href="#main" className="text-xl font-black tracking-tight text-forest" aria-label="ImpaExplore home">Impa<span className="text-gold">Explore</span><span className="ml-1 text-gold">✦</span></a>
        <nav className="hidden items-center gap-8 text-sm font-semibold md:flex" aria-label="Main navigation">
          <a href="#main" className="hover:text-forest">Home</a>
          {sections.map(item => <button key={item} onClick={() => selectSection(item)} className="hover:text-forest">{item}</button>)}
          <a href="#about" className="hover:text-forest">About</a>
        </nav>
        <button className="rounded-lg border border-forest px-4 py-2 text-sm font-semibold text-forest md:hidden" aria-expanded={menuOpen} aria-controls="mobile-nav" onClick={() => setMenuOpen(!menuOpen)}>Menu</button>
      </div>
      {menuOpen && <nav id="mobile-nav" className="flex flex-col gap-1 border-t p-5 text-left md:hidden" aria-label="Mobile navigation"><a href="#main" onClick={() => setMenuOpen(false)} className="p-2">Home</a>{sections.map(item => <button key={item} className="p-2 text-left" onClick={() => selectSection(item)}>{item}</button>)}<a href="#about" onClick={() => setMenuOpen(false)} className="p-2">About</a></nav>}
    </header>
    <main id="main">
      <section className="relative overflow-hidden bg-forest text-white">
        <div className="absolute -right-24 -top-36 h-96 w-96 rounded-full border-[54px] border-white/5" aria-hidden="true" />
        <div className="absolute -bottom-60 right-40 h-96 w-96 rounded-full border-[54px] border-white/5" aria-hidden="true" />
        <div className="relative mx-auto max-w-6xl px-5 py-20 sm:py-28">
          <p className="mb-5 text-xs font-bold uppercase tracking-[0.25em] text-yellow-300">Impasug-ong, Bukidnon</p>
          <h1 className="max-w-3xl text-5xl font-black leading-[1.1] tracking-tight sm:text-7xl">Discover places.<br /><span className="text-yellow-300">Meet local guides.</span></h1>
          <p className="mt-7 max-w-xl text-lg leading-relaxed text-green-50">A new way to explore local experiences and connect with independent guides. We’re preparing verified listings for you.</p>
          <button onClick={() => selectSection('Destinations')} className="mt-9 rounded-xl bg-gold px-6 py-3 font-bold text-white shadow-lg hover:bg-yellow-600 focus-visible:outline focus-visible:outline-4 focus-visible:outline-offset-2">Explore what’s coming <span aria-hidden="true">↗</span></button>
        </div>
      </section>
      <section id="explore" className="mx-auto max-w-6xl scroll-mt-8 px-5 py-16 sm:py-20">
        <div className="mb-9 flex flex-col justify-between gap-5 sm:flex-row sm:items-end"><div><p className="mb-2 text-xs font-bold uppercase tracking-[0.2em] text-gold">Explore Impasug-ong</p><h2 className="text-3xl font-black tracking-tight sm:text-4xl">Find your next adventure</h2></div><span className="w-fit rounded-full bg-green-100 px-4 py-2 text-xs font-bold text-forest">Listings being verified</span></div>
        <div className="flex gap-2 overflow-x-auto border-b border-slate-200 pb-3" role="tablist" aria-label="Explore categories">{sections.map(item => <button key={item} id={`tab-${item.replace(' ', '-')}`} role="tab" aria-selected={section === item} aria-controls="explore-panel" onClick={() => setSection(item)} className={`shrink-0 rounded-full px-5 py-2.5 text-sm font-semibold ${section === item ? 'bg-forest text-white' : 'bg-white text-slate-700 hover:bg-green-50'}`}>{item}</button>)}</div>
        <div id="explore-panel" role="tabpanel" aria-labelledby={`tab-${section.replace(' ', '-')}`} className="mt-8 rounded-2xl border border-green-900/10 bg-white px-6 py-14 text-center shadow-sm sm:px-12">
          {section === 'Destinations' && catalogStatus === 'loading' ? <p role="status">Loading destinations…</p> :
            section === 'Destinations' && catalogStatus === 'unavailable' ? <p role="status">Destinations are temporarily unavailable. Please try again later.</p> :
              section === 'Destinations' && destinations.length > 0 ? <div className="grid gap-5 text-left sm:grid-cols-2 lg:grid-cols-3">{destinations.map(destination => <article key={destination.slug} className="rounded-xl border border-slate-200 p-6"><p className="text-xs font-bold uppercase tracking-widest text-gold">{destination.locale}</p><h3 className="mt-3 text-xl font-bold">{destination.title}</h3><p className="mt-3 leading-relaxed text-slate-600">{destination.summary}</p></article>)}</div> :
                <><div className="mx-auto mb-5 flex h-16 w-16 items-center justify-center rounded-full bg-green-50 text-3xl text-forest" aria-hidden="true">✦</div><h3 className="text-2xl font-bold">{section} are on the way</h3><p className="mx-auto mt-3 max-w-lg leading-relaxed text-slate-600">We’re checking local details, permissions, and availability before publishing. Please check back as verified listings are added.</p></>}
        </div>
      </section>
      <section className="bg-green-50 py-16"><div className="mx-auto grid max-w-6xl gap-8 px-5 md:grid-cols-3"><div><p className="text-xs font-bold uppercase tracking-[0.2em] text-gold">How tours will work</p><h2 className="mt-3 text-3xl font-black">Your trip, your way.</h2></div><div className="rounded-2xl bg-white p-7 shadow-sm"><span className="text-3xl" aria-hidden="true">◉</span><h3 className="mt-4 text-xl font-bold">Exclusive tours</h3><p className="mt-3 leading-relaxed text-slate-600">Request a private experience for your group on a date that works for you. The guide reviews your request and confirms the arrangements.</p></div><div className="rounded-2xl bg-white p-7 shadow-sm"><span className="text-3xl" aria-hidden="true">◎</span><h3 className="mt-4 text-xl font-bold">Joiners tours</h3><p className="mt-3 leading-relaxed text-slate-600">Join a scheduled group departure with a published seat limit, meeting details, and guide terms.</p></div></div></section>
      <section id="about" className="mx-auto max-w-6xl px-5 py-16 sm:py-20"><div className="max-w-2xl"><p className="mb-3 text-xs font-bold uppercase tracking-[0.2em] text-gold">About ImpaExplore</p><h2 className="text-3xl font-black">Rooted in local discovery.</h2><p className="mt-5 leading-relaxed text-slate-600">ImpaExplore is being built as an independent discovery and booking-request marketplace for Impasug-ong. Guides arrange and conduct their own tours. The platform is not a government tourism office, accrediting authority, or payment processor.</p></div></section>
    </main>
    <footer className="bg-slate-950 py-9 text-slate-300"><div className="mx-auto flex max-w-6xl flex-col justify-between gap-4 px-5 sm:flex-row"><span className="font-black text-white">Impa<span className="text-yellow-400">Explore</span> ✦</span><span className="text-sm">Discover places. Meet local guides. · Impasug-ong, Bukidnon</span></div></footer>
  </div>
}

export default App
