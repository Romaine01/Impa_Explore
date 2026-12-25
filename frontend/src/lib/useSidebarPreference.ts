import { useState } from 'react'

export function useSidebarPreference(role: 'tourist' | 'guide' | 'admin') {
  const key = `impaexplore:${role}:sidebar-collapsed`
  const [collapsed, setCollapsed] = useState(() => {
    try { return window.localStorage.getItem(key) === 'true' } catch { return false }
  })
  function toggle() {
    setCollapsed(value => {
      try { window.localStorage.setItem(key, String(!value)) } catch { /* storage may be disabled */ }
      return !value
    })
  }
  return { collapsed, toggle }
}
