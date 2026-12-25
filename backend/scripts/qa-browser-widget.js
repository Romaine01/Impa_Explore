// Evaluate only inside an isolated QA browser session before SPA navigation to an auth form.
// The backend still sends each token through its normal Siteverify and replay checks.
(() => {
  const widgets = new Map()
  const issue = options => options.callback(`qa:${options.action}:${crypto.randomUUID()}`)
  window.turnstile = {
    render(element, options) {
      const id = crypto.randomUUID()
      widgets.set(id, options)
      element.textContent = 'QA security check (controlled local provider)'
      setTimeout(() => issue(options), 0)
      return id
    },
    reset(id) {
      const options = widgets.get(id)
      if (options) setTimeout(() => issue(options), 0)
    },
    remove(id) { widgets.delete(id) },
  }
  return 'controlled-browser-widget-ready'
})()
