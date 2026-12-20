# PIG Lab site.
#
#   make build    write the static site into dist/ (OUT=docs to put it elsewhere)
#   make dev      preview at http://127.0.0.1:3000; edits to content/ and static/ show on reload
#   make test     run every test
#
# The site's address comes from SITE_URL, else from `url` in content/site.toml:
#   make build SITE_URL=https://example.github.io/lab
#
# rustup's toolchain comes first: it has the wasm32 target, a Homebrew `cargo` does not.
export PATH := $(HOME)/.cargo/bin:$(PATH)

WASM_IN  := target/wasm32-unknown-unknown/wasm/fx.wasm
WASM_OUT := static/wasm
WASM_OPT := -Os --strip-debug --strip-producers \
            --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
            --enable-mutable-globals --enable-reference-types --enable-multivalue

OUT ?= dist

.PHONY: build dev wasm test clean

build: wasm
	cargo run -p server -- build $(OUT)

dev: wasm
	cargo run -p server -- serve

# The wasm-bindgen CLI must be the same version as the crate (pinned in crates/fx/Cargo.toml).
wasm:
	cargo build -p fx --target wasm32-unknown-unknown --profile wasm
	wasm-bindgen --target web --no-typescript --out-dir $(WASM_OUT) --out-name fx $(WASM_IN)
	@if command -v wasm-opt >/dev/null; then \
		wasm-opt $(WASM_OPT) $(WASM_OUT)/fx_bg.wasm -o $(WASM_OUT)/fx_bg.wasm; \
	else \
		echo "wasm-opt not found: skipping (the module will be a little larger)"; \
	fi

test:
	cargo test --workspace

clean:
	cargo clean
	rm -rf $(WASM_OUT) dist
