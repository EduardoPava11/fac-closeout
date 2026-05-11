# Transportation Contract Close-Out — Website

A static website companion to the City of Edmonton **2023 Transportation
Contract Close-Out Manual**. The entire site is self-contained: every
stylesheet is inlined, every image is local, the source PDF is included.
No server, no build step, no internet connection required.

## How to view

1. Open `index.html` in any modern web browser. Tested in **Safari
   15.4+, Chrome 105+, Firefox 121+, and Edge (Chromium)**. Older
   engines such as Internet Explorer 11 are not supported — the
   deficiency-photo filter relies on the CSS `:has()` pseudo-class, a
   2022-and-newer feature, and gracefully degrades to a static gallery
   in browsers that lack it.
2. The landing page offers five entry points organised by the question a
   reader arrives with:
   - **Vocabulary** — what the words in the manual mean
   - **Roles** — who is responsible for what
   - **Process** — what happens, in what order, by when
   - **Standards** — what counts as a deficiency
   - **Procedures** — what to do when something is unusual or disputed
3. A **Manual index** in the top navigation lists every section in the
   PDF as a one-click deeplink, with a live filter for fast lookup.

## What's inside

| File / folder | Purpose |
|---|---|
| `index.html` | Landing portal with five entry-point cards |
| `vocabulary.html` | 9 defined terms (cites §1.1 of the manual) |
| `roles.html` | 5 stakeholder roles (cites §1.2 Table 1) |
| `process.html` | FAC close-out spine, timings, and clickable diagram |
| `standards.html` | 10 asset chapters and 13 numeric thresholds |
| `procedures.html` | 6 cross-cutting protocols and 5 permits |
| `manual-index.html` | Filterable index of all 72 PDF sections |
| `manual.html` | Full text of the manual with a sticky sidebar index |
| `deficiencies.html` | 47 field photos with material/severity filters |
| `role/pm.html`, `role/fac_team.html`, `role/contractor.html` | Per-role timing tables and responsibilities |
| `closeout_manual_2023.pdf` | Original authoritative manual (30 MB) |
| `images/` | 47 deficiency photographs referenced from the gallery |

## Notes for reviewers

- **The PDF governs.** This site is a navigational aid; the executed
  Contract Documents are authoritative. Every numeric threshold, timing,
  and procedural step on this site cites the manual section it came from.
- **The FAC General Process diagram on `process.html` is illustrative.**
  Click any box, arrow, or YES/NO label to jump straight to the relevant
  section in the full manual.
- **All clickable elements lead somewhere real.** If a control on the
  page animates on hover, it navigates on click.
- **Audience-neutral.** The same content serves City staff (inspectors,
  project managers, FAC team) and external contractors. There is no
  audience toggle.

## Source and licence

This is a static export of a Rust + WebAssembly project. The build
pipeline, content sources, and audit trail are maintained outside this
folder. Licensing follows the City of Edmonton — internal tooling, TBD.

## Accessibility

- WCAG 2.1 AA "Skip to main content" link on every page.
- Semantic landmarks (`<header>`, `<nav>`, `<main>`, `<footer>`).
- Treaty 6 land acknowledgment in the footer.
- All decorative emoji and icons are `aria-hidden`.
- Filter inputs have explicit `aria-label`s.
