export function SidebarToggle({ collapsed, onToggle }: { collapsed: boolean; onToggle: () => void }) {
  return <button type="button" onClick={onToggle} aria-expanded={!collapsed} aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'} title={collapsed ? 'Expand sidebar' : 'Collapse sidebar'} className="hidden min-h-11 w-full items-center justify-center rounded-lg border border-white/30 text-white hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-white lg:flex">
    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="h-5 w-5"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/><path d={collapsed ? 'm14 9 3 3-3 3' : 'm17 9-3 3 3 3'}/></svg>
  </button>
}

export function SidebarItemIcon({ label }: { label: string }) {
  const mark = label.toLocaleLowerCase().includes('booking') ? 'M4 6h16M4 12h16M4 18h16' : label.toLocaleLowerCase().includes('setting') ? 'M12 3v18M3 12h18' : label.toLocaleLowerCase().includes('favorite') ? 'M12 20s-8-5-8-11a5 5 0 0 1 8-3 5 5 0 0 1 8 3c0 6-8 11-8 11Z' : 'M4 19V9l8-6 8 6v10H4Z'
  return <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="h-5 w-5 shrink-0"><path d={mark}/></svg>
}
