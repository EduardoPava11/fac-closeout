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
templating and **pulldown-cmark** for markdown. The WASM client is a tiny
**wasm-bindgen** crate that progressively enhances the static markup.

## Workspace layout

Three crates:

- **root** (`coe-closeout-site`) — binary `build-site`. Reads
  `content/`, renders ~35 HTML files into `dist/`.
- **`islands/`** — WASM `cdylib`. Built with `wasm-pack`.
  Hydrates static pages: search box, role filter, diagram click handlers,
  right-side detail panel.
- **`site-dto/`** — pure-serde DTO crate. Linked by both root and `islands/`
  so the wire format (JSON embedded in `<script type="application/json">`
  tags) is type-safe across the server/client boundary.

## Build pipeline (canonical)

```
make site     # cargo run --bin build-site
make islands  # cd islands && wasm-pack build --target web --release \
              #               --no-typescript --out-dir ../dist/islands-pkg
make all      # both
```

The `build-site` binary's `main()` (`src/main.rs`) runs five render
pipelines: (1) landing card portal, (2) per-section entry pages,
(3) per-step deep pages, (4) per-role overview pages, (5) `manual.html`
single-page fallback.

Phase 6 deleted the vestigial `Trunk.toml` and introduced `src/config.rs`
(`BuildConfig::from_env_or_default()`). Three env vars now drive the build:
`COE_PROJECT_ROOT`, `COE_DIST_DIR`, `COE_STRICT`.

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
- **`dom::` helpers in islands, not raw `query_selector` chains.** Phase 4
  introduces `islands/src/dom.rs` helpers (`query_html`, `set_html`,
  `set_attr`, etc.); new code routes through them. The legacy
  ~40 inline chains in `islands/src/detail.rs` are the cleanup target.
- **No new `#![allow(dead_code)]`.** When a field is read only by serde
  during TOML deserialization, annotate it at the field level. When a
  field is read only by WASM, move it to `site-dto` behind a feature flag
  or use `cfg_attr(not(target_arch = "wasm32"), allow(dead_code))`.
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
make ci     # fmt-check + clippy -D warnings + cargo test + wasm-pack build
```

Pedantic clippy lints are staged as warnings in Phase 1. **Phase 8
deferred the promotion to deny**: the codebase has ~40 pedantic
violations (mostly `uninlined_format_args` and `manual_let_else`) that
should be addressed incrementally in redesign PRs rather than via a
single auto-fix sweep. CI continues to suppress pedantic via
`-A clippy::pedantic`; remove that flag in a follow-up PR after each
hotspot file is cleaned.

## Baselines (set in Phase 1)

These reference values gate future phases — never let them regress.

- **`make site` produces 34 HTML files** in `dist/` (index + manual + 5 entry
  pages + 24 step pages + 3 role pages). CI fails below 30.
- **`make islands` produces a WASM bundle ≤ 220,280 bytes**
  (`dist/islands-pkg/islands_bg.wasm`, release + wasm-opt). Phase 4
  refactors must not exceed this.
- **`make ci` chain is green** with `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -- -D warnings -A clippy::pedantic`,
  `cargo test --workspace`, `wasm-pack build`, `make site`.
- **Build emits `47 images mirrored to dist/images/`** + 5 timings labels +
  12 thresholds + 5 permits + the fac_diagram with 24 mapped steps and
  12 currently-unmapped drawio IDs (the unmapped IDs are inputs to Phase 7
  and Phase 5's parser tightening — they are not failures).

## Editorial notes

- `severity_hint` in `deficiencies.toml` (Phase 7) is *editorial*. A
  senior City inspector must review before it is renamed to `severity`.
- Layout coordinates produced by `auto_layout` (Phase 5) may shift by
  sub-pixel amounts under different parsers. Tests assert **topology and
  bounds**, never exact float equality.
- The redesign (Section D of the cleanup plan) ships behind
  `COE_THEME=v2`. The legacy theme remains the default until all six
  redesign surfaces are complete on `v2`, then v1 markup is deleted in
  one follow-up.
