#!/usr/bin/env bash
# content/ingest/extractors/run.sh
# ─────────────────────────────────────────────────────────────────────
# Wrap a PDF→Markdown extractor (Marker by default) for the ingestion
# pipeline. Writes raw extractor output to content/ingest/raw/<YEAR>/.
#
# Usage:
#   ./content/ingest/extractors/run.sh <PDF> <YEAR>
#   EXTRACTOR=mineru ./content/ingest/extractors/run.sh <PDF> <YEAR>
#
# Invoked by `make ingest PDF=… YEAR=…` — do not call directly unless
# debugging. See content/ingest/README.md for the operator workflow.
# ─────────────────────────────────────────────────────────────────────
set -euo pipefail

PDF="${1:?Usage: run.sh <PDF> <YEAR>}"
YEAR="${2:?Usage: run.sh <PDF> <YEAR>}"
EXTRACTOR="${EXTRACTOR:-marker}"

if [[ ! -f "$PDF" ]]; then
  echo "error: PDF not found at $PDF" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RAW_DIR="$ROOT/ingest/raw/$YEAR"
TABLES_DIR="$RAW_DIR/tables"

mkdir -p "$TABLES_DIR"

echo "→ extractor=$EXTRACTOR  year=$YEAR  pdf=$PDF"
echo "→ output:    $RAW_DIR"

case "$EXTRACTOR" in
  marker)
    if ! command -v marker_single >/dev/null 2>&1; then
      echo "error: marker_single not on PATH. Install with: pipx install marker-pdf" >&2
      exit 2
    fi
    # Marker writes <pdf-basename>.md + per-page images + JSON metadata
    # into the output dir. We rename the markdown to our canonical name.
    TMP_OUT="$(mktemp -d)"
    trap 'rm -rf "$TMP_OUT"' EXIT
    marker_single "$PDF" \
      --output_format markdown \
      --output_dir "$TMP_OUT" \
      --paginate_output \
      --extract_images false
    # Marker creates <TMP_OUT>/<basename>/<basename>.md
    BASENAME="$(basename "$PDF" .pdf)"
    SRC="$TMP_OUT/$BASENAME/$BASENAME.md"
    if [[ ! -f "$SRC" ]]; then
      echo "error: expected Marker output at $SRC but it is missing" >&2
      exit 3
    fi
    cp "$SRC" "$RAW_DIR/closeout_manual.raw.md"
    ;;
  mineru)
    if ! command -v magic-pdf >/dev/null 2>&1; then
      echo "error: magic-pdf (MinerU) not on PATH. Install with: pip install magic-pdf" >&2
      exit 2
    fi
    magic-pdf -p "$PDF" -o "$RAW_DIR" -m auto
    # MinerU writes <basename>.md in the output dir.
    BASENAME="$(basename "$PDF" .pdf)"
    if [[ -f "$RAW_DIR/$BASENAME.md" ]]; then
      mv "$RAW_DIR/$BASENAME.md" "$RAW_DIR/closeout_manual.raw.md"
    fi
    ;;
  *)
    echo "error: unknown EXTRACTOR=$EXTRACTOR (expected: marker, mineru)" >&2
    exit 2
    ;;
esac

# ── Derive a draft manual_index.raw.toml from the headings ──────────
#
# This is a *draft* — the reconciler diffs it against the canonical
# manual_index.toml. Human author fixes section numbers, page ranges, and
# parent refs in the canonical file based on the diff. We do not try to
# guess page ranges here (Marker's --paginate_output gives us
# `<page>...</page>` markers; the reconciler reads those).
INDEX_OUT="$RAW_DIR/manual_index.raw.toml"
awk '
  BEGIN {
    print "# Auto-generated draft index from the extractor output."
    print "# Hand-reconciled values live in content/manual/manual_index.toml."
    print ""
  }
  /^# / || /^## / || /^### / {
    line = $0
    # Strip the leading hashes and the optional {#anchor}
    sub(/^#+ */, "", line)
    sub(/ *\{#[^}]*\}.*/, "", line)
    # Try to pull a "1.2.3"-style number prefix.
    if (match(line, /^[A-Z]?[0-9][0-9.]*/)) {
      num = substr(line, RSTART, RLENGTH)
      title = substr(line, RSTART + RLENGTH)
      sub(/^[ :\-—]+/, "", title)
    } else {
      num = ""
      title = line
    }
    slug = num
    gsub(/\./, "-", slug)
    if (slug == "") slug = tolower(title)
    gsub(/[^a-zA-Z0-9-]/, "-", slug)
    print "[[entry]]"
    print "number = \"" num "\""
    print "slug   = \"sec-" slug "\""
    print "title  = \"" title "\""
    print ""
  }
' "$RAW_DIR/closeout_manual.raw.md" > "$INDEX_OUT"

echo "✓ wrote $RAW_DIR/closeout_manual.raw.md"
echo "✓ wrote $INDEX_OUT"
echo
echo "Next: make reconcile YEAR=$YEAR"
