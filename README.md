# COE Closeout Site

A static website companion to the City of Edmonton **2023 Transportation
Contract Close Out Manual**. Renders the manual, the FAC General Process
flowchart, role overviews, and a filterable manual section index as 14
static HTML files, plus a sibling WebAssembly bundle for enhanced
client-side filtering.

## Submission

The website is `dist/`. After running `make all`, copy that folder as-is —
every stylesheet is inlined, every image is mirrored, the PDF is present,
and no server or internet connection is required to view it. See
[`dist/README.md`](dist/README.md) for the reviewer-facing usage notes.

## Architecture at a glance

```
Inputs (content/)                          Output (dist/)
─────────────────                          ──────────────
manual/closeout_manual.md  ──┐
manual/manual_index.toml   ──┤             index.html              (landing portal)
diagrams/fac_general.toml  ──┤             vocabulary.html         §1.1 (9 terms)
diagrams/fac_general.svg   ──┤             roles.html              §1.2 (5 stakeholders)
quick_reference.toml       ──┼── render ── process.html            spine + clickable SVG
deficiencies.toml          ──┤             standards.html          10 assets + 13 thresholds
images/*.jpg               ──┤             procedures.html         6 procedures + 5 permits
2023…Manual.pdf            ──┘             manual.html             full text + sticky TOC
                                           manual-index.html       72-section filterable list
                                           deficiencies.html       47 photos, filterable
                                           role/{pm,fac_team,contractor}.html
                                           closeout_manual_2023.pdf, images/, islands-pkg/
```

The SVG diagram is illustrative — every clickable element on it deeplinks
straight into `manual.html#sec-X-X`. There are no per-step scaffold pages.

## Prerequisites

- Rust stable (edition 2021; workspace `[lints]` requires 1.74+)
- `make` (the canonical build driver — `Cargo.toml` alone is not enough)

## Build

```sh
make site      # cargo run --bin build-site → dist/*.html (10 HTML pages)
make search    # pagefind --site dist → dist/pagefind/   (full-text index)
make all       # site + search
make serve     # build + open dist/index.html
make clean     # rm -rf dist/*
```

Or run the full developer-hygiene chain locally before pushing:

```sh
make fmt       # cargo fmt --all
make ci        # fmt-check + clippy + tests + make site
```

### Updating to a new PDF edition

The PDF→site pipeline lives under [`content/ingest/`](content/ingest/).
It is **not** part of `make site` — invoke it only when a new edition
of the Transportation Contract Close-Out Manual is issued.

```sh
make ingest    PDF=/path/to/2026_manual.pdf YEAR=2026
make reconcile YEAR=2026
# review content/ingest/reconciliation/2026.diff.md, hand-reconcile, then:
make ci
```

See [`content/ingest/INGESTION_CHECKLIST.md`](content/ingest/INGESTION_CHECKLIST.md)
for the four-step operator workflow.

## Directory map

```
.
├── Cargo.toml              # workspace root + build-site binary
├── Makefile                # canonical build entrypoint
├── README.md               # this file — reviewer-facing overview
├── CLAUDE.md               # architecture for AI/contributor onboarding
├── rustfmt.toml / clippy.toml
├── .github/workflows/ci.yml
├── src/                    # build-site binary (Maud-based static SSG)
│   ├── main.rs             # pipeline orchestrator (top-of-file docs)
│   ├── config.rs           # BuildConfig from env vars
│   ├── chrome.rs           # global header + footer
│   ├── page.rs             # landing portal + full-manual page
│   ├── section_page.rs     # five per-question entry pages
│   ├── role_page.rs        # three per-role overview pages
│   ├── manual.rs           # markdown → HTML + section wrapping
│   ├── manual_index.rs     # loader for the PDF section index
│   ├── manual_index_page.rs# the filterable Manual Index page
│   ├── landing_sections.rs # curated content for each section page
│   ├── deficiency_page.rs  # filterable photo gallery
│   ├── diagram_layout.rs   # drawio mxfile parser + auto-layout
│   ├── diagram_render.rs   # SVG render targeting manual anchors
│   ├── quick_reference.rs  # timings / thresholds / permits rails
│   ├── model.rs            # TOML schema for the diagram model
│   ├── assets.rs           # stylesheet concat + image/PDF mirror
│   └── styles/             # tokens.css, base.css, legacy.css,
│                           # chrome-v2.css, pdf-index.css
├── site-dto/               # shared serde DTOs (typed TOML row records)
├── content/
│   ├── manual/closeout_manual.md       # rendered as manual.html
│   ├── manual/manual_index.toml        # 72 PDF section entries
│   ├── manual/RECONCILIATION.md        # PDF vs markdown divergences
│   ├── diagrams/fac_general.model.toml # step / lane / edge schema
│   ├── diagrams/fac_general.drawio.svg # drawio source
│   ├── quick_reference.toml            # timings/thresholds/permits
│   ├── deficiencies.toml               # 47 photo entries
│   └── images/                         # 47 deficiency photographs
├── dist/                   # ★ THE SUBMISSION FOLDER ★ (build output)
│   └── README.md           # reviewer-facing usage notes
├── 2023 Transportation Contract Close Out Manual (1).pdf
└── FAC Process Maping-General Process.drawio.svg
```

## Notes for contributors

- **The PDF governs.** When the markdown transcription diverges from the
  PDF, the PDF wins. The diff is tracked in
  [`content/manual/RECONCILIATION.md`](content/manual/RECONCILIATION.md).
- **Build is portable** — `cargo run --bin build-site` runs from any
  CWD. Set `COE_PROJECT_ROOT=…` for the input root, `COE_DIST_DIR=…` for
  the output, `COE_STRICT=0` to relax fail-fast behavior on partial
  content trees.
- **`make ci` is the developer-hygiene gate**: fmt-check, clippy
  `-D warnings`, `cargo test --workspace`, final `make site`. CI is
  green on every commit.
- **CSS lives in `src/styles/`** as five concatenated files (see
  `assets.rs`). New selectors prefer the layered files (`tokens.css`
  first, then component CSS).

## Audience

This site serves both **City staff** (inspectors, project managers, FAC
team) using it as a field reference, and **external contractors** learning
the close-out process. There is no audience toggle — the same page works
for both, with progressive disclosure.

## Documentation

| Topic | File |
|---|---|
| Architecture (for new contributors / AI assistants) | [`CLAUDE.md`](CLAUDE.md) |
| Updating to a new PDF edition | [`content/ingest/INGESTION_CHECKLIST.md`](content/ingest/INGESTION_CHECKLIST.md) |
| Why we use Marker as the extractor | [`content/ingest/README.md`](content/ingest/README.md) |
| Accessibility (WCAG 2.2 AA) audit + status | [`docs/ACCESSIBILITY.md`](docs/ACCESSIBILITY.md) |
| GitHub Pages deploy, rollback, custom domains | [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md) |

## License

Internal City of Edmonton tooling. Licensing TBD.
