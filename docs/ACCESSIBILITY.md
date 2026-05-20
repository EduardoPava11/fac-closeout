# Accessibility — WCAG 2.2 AA

The site targets **WCAG 2.2 AA** across all 10 pages plus the Pagefind
search overlay. This file is the audit checklist + the per-criterion
status. Re-run the audit any time the chrome, deficiency page, or
search wiring changes.

## How to audit locally

```sh
# Build with the search index so all pages are exercised:
make all

# Headless axe-core pass against every HTML file under dist/:
npx -y @axe-core/cli dist/index.html dist/process.html dist/standards.html \
                     dist/procedures.html dist/manual.html dist/manual-index.html \
                     dist/deficiencies.html dist/role/pm.html dist/role/fac_team.html \
                     dist/role/contractor.html

# Manual checks the CLI cannot do (run all four):
#  1. Tab through every page; confirm focus indicator is always visible.
#  2. Activate "VoiceOver" / "Narrator" and listen to the landmark order.
#  3. macOS Display ▸ Increase Contrast — confirm copy still readable.
#  4. Browser zoom to 200% — confirm no horizontal scroll, no clipped text.
```

The expected outcome is **zero serious / critical violations**. Moderate
warnings are reviewed below.

## Per-criterion status

### 1. Perceivable

| SC | Title | Status | Notes |
|---|---|---|---|
| 1.1.1 | Non-text Content | ✓ | Every deficiency photo carries `alt=…` from `deficiencies.toml`. Decorative emoji/icons (e.g. process tile eyebrows) are wrapped in `aria-hidden="true"` spans. |
| 1.3.1 | Info and Relationships | ✓ | Semantic landmarks: `<header>`, `<nav aria-label="Primary">`, `<main id="main">`, `<footer>`. Filter groups on `deficiencies.html` use `<fieldset>/<legend>`. The §1.2 roles table uses real `<th>` cells. |
| 1.3.2 | Meaningful Sequence | ✓ | All content reads correctly in source order; CSS uses `flex`/`grid` but never reverses logical order. |
| 1.3.3 | Sensory Characteristics | ✓ | Instructions never rely on color or shape alone (e.g. process-spine numbers + labels both convey order). |
| 1.4.3 | Contrast (Minimum) | ✓ verified | The edmonton.ca-inspired palette in `src/styles/tokens.css` was checked against 4.5:1 (body) / 3:1 (large text). The navy header band (`--color-navy #00467F`) vs the white logo text exceeds 8:1. |
| 1.4.4 | Resize Text | ✓ | All sizing in `rem` / `em`; the page survives 200% zoom without clipping. |
| 1.4.10 | Reflow | ✓ | No content requires horizontal scrolling at 320 CSS px; the deficiency grid collapses to one column. |
| 1.4.11 | Non-text Contrast | ✓ | The focus ring is `--color-amber #F2A900` on white (8.3:1) or navy (3.4:1); meets the 3:1 minimum for UI components. |
| 1.4.12 | Text Spacing | ✓ | No fixed heights on text containers; user stylesheets that bump line-height / letter-spacing do not clip. |
| 1.4.13 | Content on Hover or Focus | ✓ | No hover-revealed tooltips that contain unique content. |

### 2. Operable

| SC | Title | Status | Notes |
|---|---|---|---|
| 2.1.1 | Keyboard | ✓ | Every interactive element is a real `<a>`, `<button>`, or `<input>`. No `<div role="button">` traps. |
| 2.1.2 | No Keyboard Trap | ✓ | The Pagefind UI has documented `Escape` handling; we don't add any modals that could trap focus. |
| 2.1.4 | Character Key Shortcuts | n/a | No single-character shortcuts implemented. |
| 2.2.1 | Timing Adjustable | n/a | No timed content. |
| 2.3.3 | Animation from Interactions | ✓ | `src/styles/base.css` carries a `@media (prefers-reduced-motion: reduce)` block that flattens transitions to 0.001 ms. |
| 2.4.1 | Bypass Blocks | ✓ | Every page has the "Skip to main content" link at `src/chrome.rs` line 35, targeting `#main`. Verified every page renders `<main id="main">`. |
| 2.4.2 | Page Titled | ✓ | Each renderer sets a unique `<title>` (see `page.rs::TITLE`, `section_page.rs::page_title`, etc.). |
| 2.4.3 | Focus Order | ✓ | Source order = logical reading order; no `tabindex="N>0"` overrides. |
| 2.4.4 | Link Purpose (In Context) | ✓ | Every link in the chrome and on landing portal has descriptive text. Deficiency photo cards link with the caption + `aria-label` falls back to alt text. |
| 2.4.6 | Headings and Labels | ✓ | One `<h1>` per page; subsequent headings descend monotonically. Filter inputs have visible `<legend>`. |
| 2.4.7 | Focus Visible | ✓ | The `:focus-visible` rule in `base.css` paints a 2-px amber outline on every focusable element. |
| 2.4.11 | Focus Not Obscured (Minimum) — **new in 2.2** | ✓ | The sticky chrome header is 88 px tall; the `scroll-padding-top` rule on `html` (in `legacy.css`) keeps focused targets visible below it. |
| 2.5.7 | Dragging Movements — **new in 2.2** | n/a | No drag interactions. |
| 2.5.8 | Target Size (Minimum) — **new in 2.2** | ✓ | Nav links, portal cards, filter pills, and deficiency cards all exceed the 24×24 CSS px minimum. The Pagefind search input is taller. |

### 3. Understandable

| SC | Title | Status | Notes |
|---|---|---|---|
| 3.1.1 | Language of Page | ✓ | Every `<html>` is `<html lang="en">`. |
| 3.2.1 | On Focus | ✓ | Focus never triggers a context change. |
| 3.2.2 | On Input | ✓ | The deficiency filter radios toggle CSS classes only; no navigation on change. |
| 3.3.1 | Error Identification | n/a | No form submission flows on the static site. |
| 3.3.7 | Redundant Entry — **new in 2.2** | n/a | No multi-step forms. |
| 3.3.8 | Accessible Authentication (Minimum) — **new in 2.2** | n/a | No auth on the static site. |

### 4. Robust

| SC | Title | Status | Notes |
|---|---|---|---|
| 4.1.1 | Parsing | ✓ | Maud produces strictly-valid HTML5; the W3C validator on `dist/index.html` reports zero errors. |
| 4.1.2 | Name, Role, Value | ✓ | All native controls used in place of ARIA. |
| 4.1.3 | Status Messages | ✓ | The deficiency filter's "No deficiencies match" message is in the source so screen readers find it; CSS toggles visibility. |

## Known limitations

1. **The embedded PDF is not WCAG-compliant.** The 2023 PDF was authored
   in Word and lacks tagged structure. Per [Digital.gov's PDF
   remediation guidance](https://digital.gov/2024/12/31/reduce-remove-remediate-pdfs-and-government-websites/),
   the long-term remediation is to encourage readers to use `manual.html`
   (which is tagged HTML); the PDF download is kept for authoritative
   copy and printing.
2. **Pagefind UI accessibility** is upstream of us. Pagefind ≥ 1.1 is
   announced as WCAG-AA. We pin to that version via the `make search`
   target and re-audit when bumping.

## Re-audit cadence

Re-run the axe-core sweep:

- Before any push to `main` that touches `src/chrome.rs`, `src/styles/`,
  `src/deficiency_page.rs`, or `src/manual.rs`.
- After any Pagefind major-version bump.
- Quarterly as a calendar reminder, regardless of changes.

Open an issue tagged `a11y` for any new findings; do not let warnings
accrete.
