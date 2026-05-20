.PHONY: all site search clean serve fmt ci check clippy test ingest reconcile ingest-clean

# Convenience: `make` and `make all` both produce the website ready to serve.
# `search` is appended so the deployed dist/ ships with the Pagefind index.
all: site search

site:
	cargo run --bin build-site

# Pagefind: crawls dist/*.html and writes dist/pagefind/ so the header
# search box can do full-text lookup. Requires `npm install -g pagefind`.
# Soft-fails (with a warning) if pagefind isn't installed so contributors
# without Node can still run `make site`.
search:
	@if command -v pagefind >/dev/null 2>&1; then \
		pagefind --site dist --output-subdir pagefind; \
	else \
		echo "warning: 'pagefind' not on PATH — header search box will be inert."; \
		echo "         install with: npm install -g pagefind"; \
	fi

clean:
	rm -rf dist/*

serve: all
	@echo "Open file://$(PWD)/$${COE_DIST_DIR:-dist}/index.html"
	@open $${COE_DIST_DIR:-dist}/index.html 2>/dev/null || true

# Developer hygiene targets — run before pushing.
fmt:
	cargo fmt --all

check:
	cargo fmt --all --check

clippy:
	cargo clippy --workspace --all-targets -- -D warnings -A clippy::pedantic

test:
	cargo test --workspace

# Full local CI chain, mirrors .github/workflows/ci.yml.
ci: check clippy test site

# ── PDF ingestion (operator-only, see content/ingest/) ───────────────
# Usage: make ingest PDF=/path/to/2026_manual.pdf YEAR=2026
ingest:
	@test -n "$(PDF)"  || (echo "error: pass PDF=/path/to/file.pdf" >&2; exit 1)
	@test -n "$(YEAR)" || (echo "error: pass YEAR=YYYY" >&2; exit 1)
	./content/ingest/extractors/run.sh "$(PDF)" "$(YEAR)"

# Usage: make reconcile YEAR=2026
reconcile:
	@test -n "$(YEAR)" || (echo "error: pass YEAR=YYYY" >&2; exit 1)
	cargo run --bin reconcile -- --year $(YEAR)

ingest-clean:
	@test -n "$(YEAR)" || (echo "error: pass YEAR=YYYY" >&2; exit 1)
	rm -rf content/ingest/raw/$(YEAR)
