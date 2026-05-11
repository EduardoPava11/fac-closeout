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
- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/installer/) for the
  islands build
- `make` (the canonical build driver — `Cargo.toml` alone is not enough)

## Build

```sh
make site      # cargo run --bin build-site → dist/*.html
make islands   # wasm-pack build islands → dist/islands-pkg/
make all       # both
make serve     # build + open dist/index.html
make clean     # rm -rf dist/* target/wasm32-unknown-unknown islands/pkg
```

Or run the full developer-hygiene chain locally before pushing:

```sh
make fmt       # cargo fmt --all
make ci        # fmt-check + clippy + tests + wasm-pack build
```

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
├── islands/                # WASM crate (wasm-bindgen + web-sys)
├── site-dto/               # shared serde DTOs (server ↔ WASM)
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
  the output, `COE_THEME=v1` to roll back to the legacy chrome,
  `COE_STRICT=0` to relax fail-fast behavior on partial content trees.
- **`make ci` is the developer-hygiene gate**: fmt-check, clippy
  `-D warnings`, `cargo test --workspace` (20 tests), `wasm-pack build`,
  final `make site`. CI is green on every commit.
- **CSS lives in `src/styles/`** as five concatenated files (see
  `assets.rs`). `legacy.css` is the historical monolith; new selectors
  prefer the layered files (`tokens.css` first, then component CSS).
- **WASM islands** (`islands/`) are sibling enhancements. Today the
  static build is self-sufficient; the bundle ships for forward
  compatibility but isn't required to view the site.

## Audience

This site serves both **City staff** (inspectors, project managers, FAC
team) using it as a field reference, and **external contractors** learning
the close-out process. There is no audience toggle — the same page works
for both, with progressive disclosure.

## License

Internal City of Edmonton tooling. Licensing TBD.
