# CLAUDE.md — coe-closeout-site

Architecture notes for AI assistants and new human contributors.

## What this project is

A Rust workspace that builds a static website wrapping the **2023
Transportation Contract Close Out Manual** (City of Edmonton) plus the
**FAC General Process** drawio flowchart. The output is ~35 static HTML
pages in `dist/`, plus a WebAssembly bundle that hydrates client-side
interactivity (search, role filtering, diagram clicks, detail panel).

It is *not* a SPA framework (no Leptos / Yew / Dioxus / Sycamore). The
server side is a plain Rust binary using **Maud** for compile-time HTML
templating and **pulldown-cmark** for markdown. The site is pure static
HTML — no client-side JavaScript framework, no WebAssembly runtime, only
two tiny inline `<script>` blocks for the filter inputs on
`manual-index.html` and `deficiencies.html`.

## Workspace layout

Two crates:

- **root** (`coe-closeout-site`) — binary `build-site`. Reads
  `content/`, renders 12 HTML files into `dist/`.
- **`site-dto/`** — pure-serde DTO crate. Typed row records shared by
  the root crate's TOML loaders (`model.rs`, `quick_reference.rs`,
  `deficiencies.rs`).

## Build pipeline (canonical)

```
make site      # cargo run --bin build-site  (writes dist/*.html)
make search    # pagefind --site dist        (writes dist/pagefind/)
make all       # site + search
```

There is also a separate **operator-only** lane for refreshing the
canonical sources from a new PDF edition. It is **not** part of `make
site` and never runs in CI:

```
make ingest PDF=… YEAR=…   # extractor → content/ingest/raw/<YEAR>/
make reconcile YEAR=…       # diff vs content/manual/ → reconciliation/<YEAR>.diff.md
```

See [`content/ingest/INGESTION_CHECKLIST.md`](content/ingest/INGESTION_CHECKLIST.md).

The `build-site` binary's `main()` (`src/main.rs`) runs six render
pipelines: (1) landing card portal, (2) three per-question entry pages
(Process / Standards / Procedures), (3) three per-role overview pages,
(4) deficiencies photo gallery, (5) full-manual page with sticky sidebar
TOC (also carries §1.1 vocabulary + §1.2 roles), (6) flat manual-section
index page.

The FAC General Process diagram on `process.html` is laid out by
`layout-rs` (pure-Rust port of Graphviz's `dot` algorithm) at build
time. `src/diagram_layout.rs` parses the drawio mxfile for topology
only; `src/diagram_layout_engine.rs` runs the layout algorithm and
returns step positions + edge polylines; `src/diagram_render.rs`
emits the SVG using those coordinates. The shipped site ships zero
bytes from `layout-rs` — it's a build-time-only dep.

`src/config.rs` defines `BuildConfig::from_env_or_default()`. Three env
vars drive the build: `COE_PROJECT_ROOT`, `COE_DIST_DIR`, `COE_STRICT`.

## Content sources

- **PDF**: `2023 Transportation Contract Close Out Manual (1).pdf` —
  **canonical source of truth**. Audience: PMs, contract administrators,
  contractors, inspectors, consultants.
- **Markdown transcription**: `content/manual/closeout_manual.md`. May
  diverge from the PDF; reconcile via `content/manual/RECONCILIATION.md`
  (Phase 2).
- **Model TOML**: `content/diagrams/fac_general.model.toml` — semantic
  IDs, step/role/section relations, links into the manual.
- **Drawio source**: `content/diagrams/fac_general.drawio.svg` — visual
  layout authored in diagrams.net. The mxfile XML is embedded in a
  `<svg content="...">` attribute. **The visual is authored in drawio**;
  do not regenerate it from the TOML model. The TOML provides the
  semantic overlay (which boxes are which steps, role assignments) on top
  of drawio's coordinates.
- **Quick reference**: `content/quick_reference.toml` — timings,
  thresholds, permits used by the sticky three-column card.
- **Images**: `content/images/` — ~45 deficiency photos. Filenames encode
  material+defect (`concrete-spalling-2.jpg`). Phase 7 cross-references
  them to PDF Part 3 subsections in `content/deficiencies.toml`.

## Conventions

- **Maud over `String::push_str`.** New HTML emission goes through the
  `maud::html!` macro. The single remaining `push_str` site is
  `src/quick_reference.rs:32–68` and is targeted by Phase 8.
- **No new `#![allow(dead_code)]`.** When a field is read only by serde
  during TOML deserialization, annotate it at the field level. Prefer
  the smallest possible scope.
- **Paths via `BuildConfig`, not constants.** Phase 6 introduces
  `src/config.rs`; do not add new hardcoded paths to `src/main.rs`.
- **Audience-neutral copy.** The site serves both City staff and external
  contractors. Avoid persona-gated language ("you, the inspector…");
  prefer role-neutral phrasing or explicitly addressed prose ("if you
  are the project manager…").
- **PDF wins on numbering.** Where `closeout_manual.md` and the PDF
  disagree on section numbers, the PDF is authoritative. Update the
  markdown, never the other way.
- **CSS via tokens.** Phase 3 landed a minimal split:
  `src/styles/tokens.css` (legacy + CoE brand + edmonton.ca-inspired
  palettes), `src/styles/base.css` (universals), `src/styles/legacy.css`
  (the bulk of the old monolith, ~2,400 lines, untouched in cascade).
  All four page renderers import via `crate::assets::STYLESHEET`.
  **New selectors** should reference `:root` custom properties from
  `tokens.css` — prefer the edmonton.ca-inspired `--color-*` / `--sp-*`
  group for any Section D redesign work. Magic hex codes belong in
  `legacy.css` only (until Phase 3b splits it).
- **Phase 3b (deferred):** further splitting `legacy.css` into
  `src/styles/components/*.css` and `src/styles/pages/*.css` is
  intentionally deferred. The cascade order in the monolith is intricate
  (e.g., `.btn-link` is redefined at the bottom of the file, overriding
  its top-of-file definition); a careless split could regress visuals.
  Do this work piecemeal, *when a redesign surface forces it* — extract
  the relevant component file from `legacy.css` as part of that
  redesign PR.

## Lint / format / test

```sh
make fmt    # cargo fmt --all
make ci     # fmt-check + clippy -D warnings + cargo test + make site
```

Pedantic clippy lints are staged as warnings in Phase 1. **Phase 8
deferred the promotion to deny**: the codebase has ~40 pedantic
violations (mostly `uninlined_format_args` and `manual_let_else`) that
should be addressed incrementally in redesign PRs rather than via a
single auto-fix sweep. CI continues to suppress pedantic via
`-A clippy::pedantic`; remove that flag in a follow-up PR after each
hotspot file is cleaned.

## Baselines

These reference values gate the build — never let them regress.

- **`make site` produces 10 HTML files** in `dist/` (7 top-level pages
  + 3 under `dist/role/`). CI fails below 8. The 7 top-level pages are
  `index`, `process`, `standards`, `procedures`, `manual`, `manual-index`,
  `deficiencies`. Vocabulary (§1.1) and Roles (§1.2) used to be standalone
  pages; their content lives in `manual.html` and the header search.
- **`make ci` chain is green** with `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -- -D warnings -A clippy::pedantic`,
  `cargo test --workspace`, `make site`.
- **Build emits `47 images mirrored to dist/images/`** + 8 timings labels +
  13 thresholds + 5 permits + the fac_diagram with 24 mapped steps and
  12 currently-unmapped drawio IDs (the unmapped IDs are an input to a
  future drawio cleanup pass — they are not failures).

## Editorial notes

- `severity_hint` in `deficiencies.toml` (Phase 7) is *editorial*. A
  senior City inspector must review before it is renamed to `severity`.
- Layout coordinates produced by `auto_layout` (Phase 5) may shift by
  sub-pixel amounts under different parsers. Tests assert **topology and
  bounds**, never exact float equality.
