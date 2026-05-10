.PHONY: all site islands clean serve fmt ci check clippy test wasm-build

all: site islands

site:
	cargo run --bin build-site

islands:
	cd islands && wasm-pack build --target web --release --no-typescript --out-dir ../dist/islands-pkg

clean:
	rm -rf dist/* target/wasm32-unknown-unknown islands/dist islands/pkg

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

wasm-build:
	cd islands && wasm-pack build --target web --release --no-typescript --out-dir ../dist/islands-pkg

# Full local CI chain, mirrors .github/workflows/ci.yml.
ci: check clippy test wasm-build site
