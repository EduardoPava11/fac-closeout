# PDF Ingestion Pipeline

This directory holds the **tool-assisted PDF → site** pipeline. It is invoked
only when a new edition of the Transportation Contract Close-Out Manual is
issued and we need to refresh the site's canonical sources
(`content/manual/closeout_manual.md`, `content/manual/manual_index.toml`, and
the dependent TOML rows in `quick_reference.toml` / `deficiencies.toml`).

## Why this exists

The site is built from a hand-transcribed Markdown file plus several
hand-keyed TOML tables. A new PDF would otherwise mean ~8–12 hours of
re-typing with no machine-verifiable guarantee that the markdown matched the
PDF. This pipeline replaces the keystrokes with a reproducible extract →
diff → review loop while keeping a human as the final author.

This matches the 2026 hybrid-automation pattern recommended in
[Digital.gov's PDF remediation guidance](https://digital.gov/2024/12/31/reduce-remove-remediate-pdfs-and-government-websites/)
and [Docsie's 2026 government-doc templates](https://www.docsie.io/blog/articles/government-documentation-templates-2026/):
machines do the rote extraction, humans own the final wording.

## What's in here

```
content/ingest/
├── README.md                  # this file
├── INGESTION_CHECKLIST.md     # step-by-step for each new PDF edition
├── extractors/
│   └── run.sh                 # wraps the extractor tool (Marker by default)
├── raw/                       # extractor output, one subdir per edition
│   └── <year>/                # e.g. 2023/, 2026/
│       ├── closeout_manual.raw.md
│       ├── manual_index.raw.toml
│       └── tables/*.csv
└── reconciliation/            # generated diffs vs canonical files
    └── <year>.diff.md
```

The whole tree is git-tracked. The raw extractor output is committed so
operators can diff between extractor versions, and so reviewers can see
exactly what the tool produced vs what the human author wrote.

## Tool choice — Marker (primary)

We use **[Marker](https://github.com/VikParuchuri/marker)** as the default
PDF→Markdown extractor:

- Pure-Python, MIT-licensed, table-aware, preserves heading hierarchy.
- Best-of-class on regulatory/legal docs per the
  [Jimmy Song 2026 deep-dive](https://jimmysong.io/blog/pdf-to-markdown-open-source-deep-dive/).
- Runs entirely locally — the PDF is never uploaded to a third-party API.
  That's important for City material that may include unpublished contract
  language or photos of identifiable property.

Alternatives we evaluated:

| Tool | Verdict |
|---|---|
| [MinerU](https://github.com/opendatalab/MinerU) | Strong OCR for scanned PDFs, but the 2023 PDF is text-native — Marker wins on speed and table fidelity. Keep as the fallback for scanned editions. |
| [Docling](https://github.com/DS4SD/docling) | IBM. Slightly better table layout, slower. Worth re-evaluating if Marker drifts. |
| [MarkItDown](https://github.com/microsoft/markitdown) | Microsoft. Best for Office documents, weakest on multi-column PDFs. |
| `pdf-extract` / `pdfium-render` (Rust) | Text-only, no heading levels, no tables. Not viable for this manual. |

The build chain (`make site`) does **not** depend on Marker or Python —
ingestion is a separate operator workflow, not a per-build step.

## How to install Marker

```sh
# Option A: pipx (recommended, isolates the install)
pipx install marker-pdf

# Option B: pip in a venv
python3 -m venv ~/.venvs/marker
source ~/.venvs/marker/bin/activate
pip install marker-pdf
```

Marker pulls a Surya OCR model on first run (~500 MB). After that, runs
are ~30 s for the 36-page 2023 PDF on an Apple Silicon laptop.

## How to run

See [`INGESTION_CHECKLIST.md`](./INGESTION_CHECKLIST.md) for the full
four-step workflow. Short version:

```sh
make ingest    PDF="2026_manual.pdf" YEAR=2026
make reconcile YEAR=2026
# Review content/ingest/reconciliation/2026.diff.md
# Hand-edit canonical files where the diff is genuine content drift
make ci
```

## Security notes

- **Do not upload the PDF to any web service.** Even "free" PDF→Markdown
  cloud APIs may cache your upload; the City PDF is internal until officially
  published.
- **Do not commit the raw extractor output for an unpublished draft.**
  Marker output goes into `content/ingest/raw/<year>/`; if `<year>` refers
  to a draft, gate the directory behind `.gitignore` until the edition is
  approved for public reference.
- **The PDF itself is canonical.** The reconciliation file is for human
  review only — never trust the extracted markdown without it.
