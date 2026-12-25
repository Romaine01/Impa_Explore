# Phase 3 booking UI audit (Impeccable audit method)

Scope: `pages/BookingPage.tsx`, `components/booking/ItineraryPreview.tsx`, `workspaces/BookingWorkspaces.tsx`, shared styles.

Method and limits: code-level audit following Impeccable's `audit.md` and `craft-floor.md`. The Impeccable launcher could not run here (execution blocked), so the bundled detector and screenshots did not run. No PRODUCT.md or DESIGN.md exists. Rendered contrast, touch behaviour and layout are **unverified** and belong in the final browser test. The numbers below come from grepping the source.

## Audit Health Score

| # | Dimension | Score | Key finding |
|---|---|---|---|
| 1 | Accessibility | 2 | Native `confirm()` for consequential actions; calendar status is conveyed partly by color; gold text on white likely below 4.5:1 |
| 2 | Performance | 3 | Only the progress bar animates width; no heavy effects. Dense components re-render the whole page |
| 3 | Theming | 3 | Forest, gold and paper tokens are used; a few raw slate/red/green values and the focus ring hex are repeated |
| 4 | Responsive design | 3 | Grid collapses at `lg`; calendar cells `min-h-12`; month arrows about 36px tall; 9-10px labels in calendar cells |
| 5 | Implementation integrity | 2 | Form fields repeat inline classes and ignore the shared `form-control`; eyebrow labels; unicode arrow glyphs as icons |
| **Total** | | **13/20** | **Acceptable, significant work needed** |

## Implementation Integrity verdict

Partial pass. The booking surface follows the Phase 2.5 palette and copy is specific to ImpaExplore, but it is built from repeated inline utility strings instead of the shared components, and the shared `form-control` class is unused here.

## Findings

**P1**
- **Native `confirm()` for cancel, decline and block/unblock** — `BookingWorkspaces.tsx` (3 calls). The brief requires confirmation dialogs; native dialogs are unstyled, show no consequence text (refund or cancellation policy, seat release) and cannot be tested reliably. Fix: one accessible modal with focus trap, Escape to close, reason field for cancellations (`harden`, `clarify`).
- **Gold text on white** — eyebrow label and itinerary kicker use `text-gold` (#CA8A04) at small sizes, roughly 3.2:1. Fails WCAG AA for normal text. Fix: use forest for text and keep gold for borders and fills (`colorize`).

**P2**
- **Eyebrow labels above headings** (`uppercase tracking-widest text-gold`) in `ItineraryPreview.tsx`, `BookingWorkspaces.tsx` and `Workspaces.tsx`. Impeccable treats these as a ban. Delete them or fold into the heading (`distill`).
- **Calendar status relies on color plus 9-10px text.** The legend is color-only; cells have aria-labels, which helps. Fix: icon or pattern per kind, 12px minimum label, and a list view of upcoming tours on mobile (`adapt`).
- **Unicode glyphs as icons** (← → for month navigation). Use drawn icons from one set and enlarge the targets to 44px (`polish`).
- **Inputs bypass `form-control`.** About 8 inline copies of `rounded-xl border border-slate-300 p-3`; selects differ from inputs. Consolidate so focus rings and errors stay consistent (`extract`).
- **Status updates:** one `role="status"` per page; booking list refresh, cancel results and calendar toggles should announce through a polite live region (`harden`).

**P3**
- Progress is a single bar with text; the new `step-dot` style is defined but not used yet.
- Money and dates in summaries and tables need tabular numerals and a Manila timezone label.
- Long one-line JSX hurts maintainability; split the summary step, calendar, bookings table and tour setup into components.

## Systemic patterns

- Repeated inline class strings instead of tokens and shared components.
- Consequential actions use browser primitives rather than the design system.

## Positive findings

- Labelled inputs with `aria-invalid` and `aria-describedby` on participants and special requests.
- Honest payment copy ("no payment is collected here").
- Reduced-motion handling and press feedback on the shared buttons.
- Step state, loading, error and retry states exist.
- Ownership and status rules are enforced on the server, not only in the UI.

## Recommended actions

1. **[P1] `harden`**: replace the three `confirm()` calls with one accessible confirmation modal.
2. **[P1] `colorize`**: remove gold as small text colour.
3. **[P2] `distill`**: remove eyebrow labels.
4. **[P2] `extract`**: move input, select and textarea styling into shared classes.
5. **[P2] `adapt`**: calendar legend, label size, touch targets and a mobile list.
6. **[P3] `polish`**: step dots, tabular numerals, Manila timezone labels and component splits.

## Resolution (same day)

| Finding | Status | What changed |
|---|---|---|
| P1 native `confirm()` and `prompt()` | Fixed | New `components/ConfirmDialog.tsx` (native `<dialog>`, focus trap, Escape, required reason, consequence text). Used for accept, decline, cancel, verify payment, departure open/close/reschedule/cancel/complete, and block/unblock. Reschedule fields now sit inside the dialog |
| P1 gold text on white | Fixed | All small gold text removed from booking screens |
| P2 eyebrow labels | Fixed in booking surfaces | Removed from the booking page, itinerary preview and bookings header. Eyebrows elsewhere in Phase 2.5 pages were left alone |
| P2 calendar | Fixed | Distinct borders and fills per state (dashed for pending), 11-12px labels, a text key with swatches, a month upcoming list, drawn chevrons in 44px buttons |
| P2 inline input styles | Fixed | `field-label`, `field-input`, `btn-*`, `icon-btn` and `dialog-panel` shared classes; booking forms use them |
| P2 live regions | Fixed | Polite `status` and `alert` regions for notices, loading and errors |
| P3 step dots, numerals, Manila labels | Fixed | Step dots with `aria-current`; `tabular-nums` on money, dates and seat counts; schedules and deadlines labelled Philippine time |
| P3 dense JSX | Fixed | `BookingWorkspaces.tsx` now re-exports `workspaces/booking/{BookingsWorkspace,BookingCard,GuideTourSetup,GuideCalendar,shared}`. `BookingPage.tsx` is still one large component |

Verified after the changes: `tsc --noEmit` clean, 12 vitest tests pass, `npm run build` passes. Still unverified: rendered contrast and layout, dialog behaviour in a real browser, screen reader output, and touch use. These belong in the final browser test.

Out of scope and unchanged: `window.confirm` remains in `AdminApplications.tsx` and `MarketplaceEditors.tsx` (Phase 1 and 2 code).
