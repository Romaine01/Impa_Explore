import { useEffect, useId, useRef, useState, type ReactNode } from 'react'

type Props = {
  open: boolean
  title: string
  description: string
  confirmLabel: string
  tone?: 'default' | 'danger'
  reasonLabel?: string
  minReasonLength?: number
  busy?: boolean
  error?: string
  children?: ReactNode
  canConfirm?: boolean
  onConfirm: (reason: string) => void
  onCancel: () => void
}

export default function ConfirmDialog({ open, title, description, confirmLabel, tone = 'default', reasonLabel, minReasonLength = 5, busy = false, error, children, canConfirm = true, onConfirm, onCancel }: Props) {
  const ref = useRef<HTMLDialogElement>(null)
  const [reason, setReason] = useState('')
  const titleId = useId()
  const descriptionId = useId()
  const reasonId = useId()
  useEffect(() => {
    const dialog = ref.current
    if (!dialog) return
    if (open && !dialog.open) { setReason(''); dialog.showModal() }
    if (!open && dialog.open) dialog.close()
  }, [open])
  const reasonTooShort = !!reasonLabel && reason.trim().length < minReasonLength
  return (
    <dialog ref={ref} onCancel={event => { event.preventDefault(); if (!busy) onCancel() }} aria-labelledby={titleId} aria-describedby={descriptionId} className="dialog-panel">
      <form method="dialog" onSubmit={event => { event.preventDefault(); if (!reasonTooShort && canConfirm && !busy) onConfirm(reason.trim()) }} className="space-y-5 p-6 sm:p-7">
        <div>
          <h2 id={titleId} className="text-xl font-bold text-forest">{title}</h2>
          <p id={descriptionId} className="mt-2 text-sm text-slate-700">{description}</p>
        </div>
        {children}
        {reasonLabel && (
          <label htmlFor={reasonId} className="field-label">
            {reasonLabel} <span className="font-normal text-slate-600">(at least {minReasonLength} characters)</span>
            <textarea id={reasonId} required minLength={minReasonLength} maxLength={500} rows={3} value={reason} onChange={event => setReason(event.target.value)} className="field-input mt-2" />
          </label>
        )}
        {error && <p role="alert" className="text-sm text-red-800">{error}</p>}
        <div className="flex flex-wrap justify-end gap-3">
          <button type="button" onClick={onCancel} disabled={busy} className="btn-secondary">Keep as is</button>
          <button type="submit" disabled={busy || reasonTooShort || !canConfirm} className={tone === 'danger' ? 'btn-danger' : 'btn-primary'}>{busy ? 'Working…' : confirmLabel}</button>
        </div>
      </form>
    </dialog>
  )
}
