---
name: ImpaExplore
description: A local tourism marketplace with role-focused travel and operations workspaces.
colors:
  forest-green: "#1B5E20"
  forest-deep: "#124116"
  forest-soft: "#ECF5EC"
  warm-gold: "#CA8A04"
  gold-soft: "#FEF7E6"
  gold-ink: "#713F12"
  paper: "#FAFAF8"
  paper-subtle: "#F3F3EE"
  ink: "#0F172A"
typography:
  display:
    fontFamily: '"Fraunces", Georgia, ui-serif, serif'
    fontSize: "2.25rem"
    fontWeight: 800
    lineHeight: 1.2
    letterSpacing: "-0.025em"
  body:
    fontFamily: '"Plus Jakarta Sans", ui-sans-serif, system-ui, sans-serif'
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.5
    letterSpacing: "0em"
rounded:
  control: "12px"
  card: "16px"
spacing:
  gutter: "clamp(1rem, 2vw, 2.5rem)"
  compact: "12px"
  section: "20px"
  panel: "24px"
components:
  button-primary:
    backgroundColor: "{colors.forest-green}"
    textColor: "#FFFFFF"
    rounded: "{rounded.control}"
    height: "44px"
  button-secondary:
    backgroundColor: "#FFFFFF"
    textColor: "{colors.forest-green}"
    rounded: "{rounded.control}"
    height: "44px"
  workspace-card:
    backgroundColor: "#FFFFFF"
    rounded: "{rounded.card}"
    padding: "20px 24px"
---

# Design System: ImpaExplore

## Overview

**Creative North Star: "Trailhead Wayfinding"**

ImpaExplore workspaces use the visual language of a clearly marked trailhead: forest-green navigation anchors each role, warm gold marks the current route or a meaningful attention state, and quiet paper surfaces keep records easy to scan. The three dashboards share this grammar but organize information around distinct tasks: tourist planning, guide bookings and availability, and platform administration.

The interface favors familiar controls, concise record summaries, visible status labels, and precise date/count alignment over decorative analytics. Wayfinding cues are useful only when attached to a route, selection, schedule, or action.

**Key Characteristics:**
- Forest navigation rail with a warm-gold active item.
- Paper background, white bordered panels, and readable status labels.
- Responsive, data-led grids with tabular figures.
- Role-specific routes and content hierarchies.

## Colors

Forest green leads navigation and primary actions; gold is reserved for selection and attention; off-white and slate neutrals provide calm, high-contrast reading surfaces.

### Primary
- **Forest Green** (#1B5E20): Workspace rails, headings, and primary actions.
- **Forest Deep** (#124116): Pressed or stronger primary-action state.
- **Forest Soft** (#ECF5EC): Quiet supporting surfaces and selected states.

### Secondary
- **Warm Gold** (#CA8A04): Meaningful attention and selected calendar dates.
- **Gold Soft** (#FEF7E6): Supporting attention surface.
- **Gold Ink** (#713F12): Darker gold-toned text where needed.

### Neutral
- **Paper** (#FAFAF8): Workspace canvas.
- **Paper Subtle** (#F3F3EE): Low-emphasis supporting surface.
- **Ink** (#0F172A): Main text.
- **White** (#FFFFFF): Panels and secondary controls.
- **Slate** (Tailwind slate scale): Secondary copy, dividers, and neutral status.

### Named Rules
**The Labeled Waypoint Rule.** A color-coded state always has a readable label; color never carries status by itself.

**The Gold Attention Rule.** Use gold for selection and meaningful attention, not as a second dominant brand color.

## Typography

**Display Font:** Fraunces (with Georgia and ui-serif fallbacks)  
**Body Font:** Plus Jakarta Sans (with ui-sans-serif and system fallbacks)  
**Label/Mono Font:** No separate label face; tabular numerals are used for counts and dates.

**Character:** Fraunces gives page titles a grounded editorial voice, while Plus Jakarta Sans keeps dense controls and records direct and readable. Typography uses clear size and weight steps rather than decorative treatments.

### Hierarchy
- **Display** (800, 1.875rem–2.25rem, balanced): Workspace page headings.
- **Panel title** (700, 1.125rem, 1.5): Dashboard sections and record groups.
- **Body** (400–600, 0.875rem–1rem, relaxed): Descriptions and schedule details.
- **Label** (600–700, 0.75rem–0.875rem): Metric names, navigation, and status text.

### Named Rules
**The Scan First Rule.** Titles, dates, counts, and status labels should remain distinguishable without relying on color or hover.

## Layout

Workspace shells use a fixed-width 16rem rail on large screens and a collapsible horizontal menu on smaller screens. Dashboard content uses the available remaining width, with a workspace maximum width of 160rem and balanced fluid gutters. Text-led descriptions stay constrained; tables, calendars, and summary grids can expand.

Four role metrics use one column on narrow mobile, two columns at tablet widths, and four columns on desktop. Admin’s six sourced metrics use two, three, then six columns as space permits. The Guide dashboard pairs its availability calendar with the action queue on wide screens and stacks them on smaller screens. Use compact 12px gaps within groups and roughly 20–24px between panels.

## Elevation & Depth

Panels use a white surface with a subtle full border rather than a resting shadow. Selected and attention states use a tinted surface and visible label. Shadows are reserved for overlays such as the confirmation dialog or notification popover.

### Shadow Vocabulary
- **Overlay:** Elevated shadow on dialogs and popovers only.

### Named Rules
**The Quiet Surface Rule.** Do not add a shadow to ordinary dashboard panels; use spacing, borders, and surface contrast to establish grouping.

## Shapes

Cards use a 16px radius and a subtle full border. Buttons and navigation controls use a 12px radius and at least 44px height. Status indicators use compact rounded rectangles; pills are reserved for small role labels.

## Components

### Buttons
- **Shape:** 12px radius; minimum 44px high.
- **Primary:** Forest green with white text.
- **Secondary:** White with forest text and a light border.
- **Hover / Focus:** Subtle color shift on hover; a clear green focus outline with offset for keyboard users.

### Chips
- **Style:** Compact rounded rectangles with a legible text label.
- **State:** Green communicates confirmed/success, gold indicates pending/attention, red indicates danger, and slate indicates neutral.

### Cards / Containers
- **Corner Style:** 16px radius.
- **Background:** White panels on the off-white workspace canvas.
- **Shadow Strategy:** Flat at rest; overlays alone receive elevation.
- **Border:** Subtle full border.
- **Internal Padding:** 20px on mobile, 24px at larger sizes where the component permits.

### Navigation

The workspace rail is forest green. Its active link uses a warm-gold surface with dark text; inactive links use white text and a restrained white hover surface. On mobile, role navigation collapses behind a labeled menu button. The Guide rail contains exactly Dashboard, Bookings, and My Profile; Admin routes stay under `/admin`.

### Dashboard Metrics and Status

Metrics use concise labels and tabular values. Loading and unavailable values are explicit. Booking and moderation records pair a written status with its color, and dashboard notification links are constrained to their current role’s safe routes.

### Guide Availability Calendar

The calendar uses labeled Exclusive, Joiners, pending, and blocked states. Selecting a scheduled date reveals its associated booking or departure details; selecting an available date opens the existing confirmation step for blocking it.

## Do's and Don'ts

### Do:
- **Do** source dashboard counts from authorized API records.
- **Do** keep tourist, guide, and admin tasks visually distinct within one workspace shell.
- **Do** label status states and preserve keyboard focus visibility.
- **Do** let data-heavy workspace sections expand into available horizontal space.

### Don't:
- **Don't** invent KPI values, charts, activity, or booking data.
- **Don't** add Admin booking oversight or management of tourist-authored experiences.
- **Don't** move internal workspace actions outside their role’s route boundary.
- **Don't** use decorative gold or status color without a meaningful selection or state.
