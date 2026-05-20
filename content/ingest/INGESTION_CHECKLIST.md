# Ingestion Checklist — New PDF Edition

Follow this checklist when a new edition of the Transportation Contract
Close-Out Manual is issued and you need to refresh the site's canonical
sources.

**Total time, end to end:** ~2–4 hours (vs ~8–12 hours for the prior
all-manual workflow). Most of the saved time is rote keystrokes; the
remaining hours are dedicated to *judgment*: deciding whether a Marker
diff is real content drift or an extractor artifact.

---

## Prerequisites

- Marker installed: `pipx install marker-pdf` (see [README.md](./README.md))
- Rust toolchain: `cargo --version` returns ≥ 1.74
- A clean working tree on a feature branch — never ingest on `main`

---

## Step 1 — Run the extractor

```sh
cd /path/to/coe-closeout-site
make ingest PDF="/absolute/path/to/2026_manual.pdf" YEAR=2026
```

This invokes `content/ingest/extractors/run.sh`, which:

1. Calls `marker_single` with `--output_format markdown --paginate`.
2. Writes `content/ingest/raw/2026/closeout_manual.raw.md`.
3. Generates a draft `content/ingest/raw/2026/manual_index.raw.toml`
   from the markdown's heading structure (a small parsing step in
   `run.sh`, not part of Marker itself).
4. Saves per-table CSVs under `content/ingest/raw/2026/tables/`.

**Spot-check the raw output.** Open `closeout_manual.raw.md` and:

- Confirm the heading numbering matches the PDF (Marker occasionally
  promotes inline bold text to a heading or vice versa).
- Confirm every table in the PDF emerged as either a markdown table or
  a CSV under `tables/`.
- Note any obvious extractor artifacts (page-number runs, repeated
  header/footer lines, garbled glyphs from custom fonts).

If the raw output is clearly broken (e.g., Marker missed a multi-column
spread), try the MinerU fallback: `EXTRACTOR=mineru make ingest …`.

---

## Step 2 — Run the reconciler

```sh
make reconcile YEAR=2026
```

This invokes `cargo run --bin reconcile -- --year 2026`, which:

1. Loads `content/ingest/raw/2026/closeout_manual.raw.md` and the canonical
   `content/manual/closeout_manual.md`.
2. Walks both heading trees with `pulldown-cmark` and emits a unified
   diff per section to `content/ingest/reconciliation/2026.diff.md`.
3. Loads `content/ingest/raw/2026/manual_index.raw.toml` and the canonical
   `content/manual/manual_index.toml` and reports added / removed / moved
   entries.
4. Exits with code:
   - `0` — no drift; the canonical files match the new PDF.
   - `1` — drift found, diff written. **Expected outcome.**
   - `2` — extractor output missing (re-run Step 1).

If you get exit code `0` on a *new* PDF, double-check — the new PDF
probably isn't actually new content. Real content drift will always
produce a non-empty diff.

---

## Step 3 — Reconcile manually

Open `content/ingest/reconciliation/2026.diff.md`. For each section in
the diff, decide:

| Category | What to do |
|---|---|
| **Genuine content drift** (new wording in the PDF) | Hand-edit `content/manual/closeout_manual.md` to match the PDF. Marker output is a guide, not the final wording. |
| **Section renumbering** | Update `content/manual/manual_index.toml` first; the `#sec-X-X` slugs cascade through every site cross-link. Then update `closeout_manual.md` heading IDs. |
| **New table values** | Update `content/quick_reference.toml` (timings / thresholds / permits) and `content/deficiencies.toml` cross-refs as needed. |
| **Extractor artifact** | Leave the canonical files alone. Add a one-line note to `content/manual/RECONCILIATION.md` documenting the false positive so future operators don't re-investigate it. |
| **Decorative whitespace / typography** | Ignore. `sanitize_chars` in `src/manual.rs` smooths these out at render time. |

**Do not bulk-replace the canonical markdown with the extractor output.**
The canonical file is the file a human reviewed against the PDF. Marker's
output is unreviewed.

---

## Step 4 — Verify and ship

```sh
make ci         # fmt-check + clippy + tests + make site
```

CI must be green before merging. Then:

1. Open `dist/manual.html` in a browser. Spot-check §1.1 (vocabulary),
   §1.2 (roles), the Part 2 timeline, and at least three Part 3 asset
   chapters against the new PDF.
2. Open `dist/manual-index.html`. Confirm the section count and ordering
   match the new PDF's Table of Contents.
3. Update `dist-README.md` if section counts changed (the manual index
   row claims "72 sections" — adjust if needed).
4. Push the branch and open a PR. Include the `2026.diff.md` reconciliation
   file in the PR description so reviewers see what the extractor saw.

---

## Common failure modes

### Marker mis-classified §X.Y as a heading or body text

Add a corrective post-process to `content/ingest/extractors/run.sh` (e.g.,
a `sed` line that rewrites `**X.Y …**` → `## X.Y …`). Commit the change
so the next PDF benefits from the same fix.

### A table came through as an image

Marker rasterizes complex tables. If the table is critical (a permit
deadline, a deficiency threshold), hand-transcribe it into the TOML
table — that's exactly what the TOML files exist for. Mark the table in
`content/manual/RECONCILIATION.md` so future operators expect the same
workaround.

### Heading IDs changed between editions

If §2.3 in the new PDF was §2.4 in the old, every `#sec-2-3` link in the
site is now stale. **Don't renumber blindly.** Add the new section under
its own slug (`sec-2-3-new`) and deprecate the old via a redirect note
in `manual_index.toml`. Bulk renames are footguns; deliberate
side-by-side migrations preserve back-links.

---

## After ingestion

Add a one-line summary to `content/manual/RECONCILIATION.md` documenting
the PDF edition you ingested, the date, and any extractor artifacts you
worked around. Future operators will thank you.
