.PHONY: all site clean serve fmt ci check clippy test

# Convenience: `make` and `make all` both produce the website.
all: site

site:
	cargo run --bin build-site

clean:
	rm -rf dist/*

serve: site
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
