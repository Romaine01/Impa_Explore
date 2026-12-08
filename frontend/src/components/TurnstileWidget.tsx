import { useEffect, useRef, useState } from 'react'

type WidgetOptions = {
  sitekey: string
  action: string
  callback: (token: string) => void
  'expired-callback': () => void
  'error-callback': () => void
  'response-field': boolean
}

declare global {
  interface Window {
    turnstile?: { render: (element: HTMLElement, options: WidgetOptions) => string; reset: (id: string) => void; remove: (id: string) => void }
  }
}

let scriptPromise: Promise<void> | undefined
function loadScript() {
  if (window.turnstile) return Promise.resolve()
  if (!scriptPromise) scriptPromise = new Promise((resolve, reject) => {
    const script = document.createElement('script')
    script.src = 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit'
    script.async = true
    script.onload = () => resolve()
    script.onerror = () => { scriptPromise = undefined; reject(new Error('Security check could not load.')) }
    document.head.appendChild(script)
  })
  return scriptPromise
}

export const turnstileSiteKey = import.meta.env.VITE_TURNSTILE_SITE_KEY as string | undefined

export default function TurnstileWidget({ action, onToken, resetSignal, error }: {
  action: string; onToken: (token: string) => void; resetSignal: number; error?: string
}) {
  const element = useRef<HTMLDivElement>(null)
  const widgetId = useRef<string | null>(null)
  const [loadError, setLoadError] = useState('')

  useEffect(() => {
    if (!turnstileSiteKey) { setLoadError('Security check is not configured.'); return }
    let active = true
    loadScript().then(() => {
      if (!active || !element.current || !window.turnstile) return
      widgetId.current = window.turnstile.render(element.current, {
        sitekey: turnstileSiteKey, action, callback: onToken,
        'expired-callback': () => onToken(''),
        'error-callback': () => { onToken(''); setLoadError('Security check failed. Please try again.') },
        'response-field': false,
      })
    }).catch(() => { if (active) setLoadError('Security check could not load. Please reload the page.') })
    return () => { active = false; if (widgetId.current && window.turnstile) window.turnstile.remove(widgetId.current); widgetId.current = null }
  }, [action, onToken])

  useEffect(() => {
    if (resetSignal > 0 && widgetId.current && window.turnstile) {
      onToken('')
      window.turnstile.reset(widgetId.current)
    }
  }, [resetSignal, onToken])

  return <div aria-describedby={error || loadError ? 'turnstile-error' : undefined}>
    <div ref={element} aria-label="Security check" />
    {(error || loadError) && <p id="turnstile-error" role="alert" className="mt-2 text-sm text-red-800">{error || loadError}</p>}
  </div>
}
