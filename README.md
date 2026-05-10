# COE Closeout Site

A static-site companion to the City of Edmonton **2023 Transportation
Contract Close Out Manual**. Renders the manual, the FAC General Process
flowchart, role overviews, and per-step deep pages as ~35 static HTML files
with a small WebAssembly "islands" layer for client-side search, role
filters, diagram interaction, and a detail panel.

## Status

Mid-refurbishment. Follow the [cleanup plan](https://github.com/) in
[`/Users/daniel/.claude/plans/whimsical-launching-valley.md`](../.claude/plans/whimsical-launching-valley.md).
Cleanup is sequenced in eight phases; the redesign (six surfaces, behind a
`COE_THEME=v2` flag) lands after cleanup is complete.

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
├── README.md               # this file
├── CLAUDE.md               # architecture for AI/contributor onboarding
├── rustfmt.toml / clippy.toml
├── .github/workflows/ci.yml
├── src/                    # build-site binary (Maud SSG)
│   ├── main.rs             # pipeline orchestrator
│   ├── style.css           # (Phase 3: split into src/styles/)
│   ├── diagram_layout.rs   # drawio mxfile parser + auto-layout
│   ├── diagram_render.rs   # SVG rendering via Maud
│   ├── manual.rs           # markdown → HTML, TOC extraction
│   ├── model.rs            # TOML model loader
│   ├── page.rs             # page shells
│   ├── section_page.rs / step_page.rs / role_page.rs
│   ├── landing_sections.rs # five landing card sections
│   ├── quick_reference.rs  # quick-ref three-column card
│   └── assets.rs           # image + PDF mirror to dist/
├── islands/                # WASM crate (wasm-bindgen + web-sys)
│   └── src/{lib,dom,detail,data,view,events}.rs
├── site-dto/               # shared serde DTOs (server ↔ WASM wire format)
├── content/
│   ├── manual/closeout_manual.md
│   ├── diagrams/fac_general.model.toml
│   ├── diagrams/fac_general.drawio.svg
│   ├── quick_reference.toml
│   ├── images/             # ~45 deficiency photos
│   └── (Phase 2: manual_index.toml, Phase 7: deficiencies.toml)
├── dist/                   # build output (gitignored)
├── 2023 Transportation Contract Close Out Manual (1).pdf
└── FAC Process Maping-General Process.drawio.svg
```

## Notes for new contributors

- **The real build is `make site`** (not `trunk serve`). `Trunk.toml`
  was vestigial and was deleted in Phase 6.
- **Build is portable** — `cargo run --bin build-site` can run from any
  cwd. Set `COE_PROJECT_ROOT=...` to point at the repo (defaults to the
  manifest dir), `COE_DIST_DIR=...` to redirect output, and
  `COE_STRICT=0` to relax fail-fast behavior on partial content trees.
- **PDF is the source of truth.** When `content/manual/closeout_manual.md`
  diverges from `2023 Transportation Contract Close Out Manual (1).pdf`,
  the PDF wins. Phase 2 records divergences in
  `content/manual/RECONCILIATION.md`.
- **No `Cargo.lock` in `.gitignore`.** This is a binary crate; the lockfile
  is committed.
- **Not yet a git repo.** Run `git init && git add -A && git commit -m "baseline"`
  before starting refactor work so you have a rollback point.
- **CSS is currently a monolith** (`src/style.css`, 2,453 lines). Phase 3
  splits it; do not add new selectors to the monolith — wait for the
  component tree.
- **WASM islands use `dom::` helpers**, not raw `query_selector` chains.
  Phase 4 establishes the helper surface; new code adopts it.

## Audience

This site serves both **City staff** (inspectors, project managers, FAC
team) using it as a field reference, and **external contractors** learning
the close-out process. There is no audience toggle — the same page works
for both, with progressive disclosure.

## License

Internal City of Edmonton tooling. Licensing TBD.
