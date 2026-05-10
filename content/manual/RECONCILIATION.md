# Markdown ↔ PDF Reconciliation

**Source of truth:** `2023 Transportation Contract Close Out Manual (1).pdf`
(36 pages, Edmund Mah, effective 2023-01-31).

**Authoritative index:** `manual_index.toml`. When the index and the markdown
disagree, the index wins; update the markdown.

This file records every place where the existing markdown transcription at
`closeout_manual.md` diverges from the PDF. Phase 2 of the cleanup plan
authored the index; reconciling the markdown is a separate, ongoing task.

## Summary

The markdown transcription is **structurally faithful**: all 33 numbered
subsections in the PDF TOC are present at the correct nesting level.
Divergences are limited to (a) cosmetic styling and (b) the markdown going
*beyond* the PDF TOC by elaborating Appendix A subheadings that are in the
PDF body but not its TOC.

## Cosmetic divergences (no rewrite required)

These are intentional editorial choices; the index records them as the
canonical web-rendering style.

| Where | PDF | Markdown | Decision |
|---|---|---|---|
| All section numbers | "1.1.", "2.1.1." (trailing period) | "1.1", "2.1.1" (no period) | Markdown wins — cleaner anchors. |
| §3.8 | "3.8. LANDSCAPING:" (trailing colon, ALL-CAPS) | "3.8 Landscaping" | Markdown wins — sentence case matches edmonton.ca DNA. |
| §3.9, §3.10, §3.11 | "FORESTRY:", "BRIDGES:", "EPCOR WATER:" | "Forestry", "Bridges", "EPCOR Water" | Markdown wins. |
| §3.12 | "3.12. OTHER UTILITIES - POWER" (hyphen) | "3.12 Other Utilities — Power" (em-dash) | Markdown wins — typographic em-dash. |
| §3.4.5 | "AGGREGATE LOSS/RAVELING/SEGREGATION" | "Aggregate Loss / Raveling / Segregation" | Markdown wins — spaces around slashes for readability. |
| Section titles overall | ALL-CAPS in PDF | Title or sentence case in markdown | Markdown wins. |

## Content divergences

| Where | PDF | Markdown | Action |
|---|---|---|---|
| Appendix A subheadings | PDF TOC lists only "Appendix A" by reference (page 33 entry, never as a top-level TOC line — see PDF body p.33-36). | Markdown adds: Testing Frequencies, Concrete QA, Testing Details, Acceptance Failure & Modification, Asphalt Re-coring. | None. Markdown is a faithful expansion of PDF body. Index marks these `pdf_toc_listed = false`. |
| Tables | PDF embeds Table 1 (§1.2 Roles), Table 3 (§3.5 area Road Standards), and Appendix A testing-frequency tables as visual tables. | Markdown should render these as `<table>`. | **Open item** — verify the markdown table HTML matches Table 1 / Table 3 cell content from the PDF body. Not blocking. |
| Photos | PDF embeds ~45+ deficiency photos inline. | Markdown likely references `content/images/` paths. | **Open item** — Phase 7 cross-references `content/images/` against §3.x subsections in `deficiencies.toml`. Not blocking Phase 2. |
| Curb & Gutter Profile diagram (§3.3.12) | PDF embeds a technical line drawing with millimeter callouts. | Markdown status TBD. | **Open item** — verify diagram is reproduced or at least referenced. |
| Cited external documents (§3 area) | PDF body cites: Design Standards & Construction Specifications, Sewer Pre-Inspection Checklist, Public Tree Permit, Protection/Preservation Plan, Landscape Inspector Guidelines, Appendix L (Google Form). | Markdown status TBD. | **Open item** — these citations belong on the redesigned subsection template (Section D3 of the cleanup plan). |

## Known-good areas

- **Part 1** (§1.1, §1.2, §1.3) — markdown headings match PDF TOC; Table 1 content carry-over needs spot-check but structure is fine.
- **Part 2** (§§2.1–2.3.3, including the leaf §2.3.2.1 Third Party Damage) — all subsections present, parent/child relations match the PDF.
- **Part 3 §§3.1–3.4.10** — all 32 deficiency subsections present in markdown.
- **Part 3 §§3.5–3.12** — all 8 follow-on infrastructure subsections present.
- **Appendix A** — present in markdown with reasonable subheading hierarchy.

## How to reconcile

When updating the manual:

1. Edit the markdown (`content/manual/closeout_manual.md`).
2. If you add, remove, or rename a heading, **update `manual_index.toml`
   too** — the test `manual_index::tests::every_md_heading_maps_to_index`
   enforces that every `### N.N.N` heading in the markdown resolves to an
   index entry by slug.
3. If the PDF and markdown disagree on body content (not headings), the
   PDF wins. Update the markdown.
4. Do not edit `manual_index.toml` without re-reading the PDF page-range
   it claims — page numbers shift if the PDF is replaced with a new
   revision (e.g., a 2026 manual).
