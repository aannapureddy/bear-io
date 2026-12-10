# bear-io developer commands. One-time setup: rustup target add wasm32-unknown-unknown
WASM_TARGET := wasm32-unknown-unknown
PORT ?= 8080

.PHONY: smoke run run-greybox playthrough demos sprites audio dist web test fmt lint check clean

run: ## Native window (fastest dev loop)
	cargo run -p bear-io

playthrough: ## Slow bot playthroughs: prove each part of Level 1 is beatable (release build)
	cargo test --release -p bear-core playthrough -- --ignored --nocapture --test-threads=1

sprites: ## Regenerate assets/sprites/ (PNG sheets + manifest) from tools/spritelib
	python3 tools/gen_sprites.py

audio: ## Regenerate assets/audio/*.wav (sound effects and music) from tools/gen_audio.py
	python3 tools/gen_audio.py

run-greybox: ## Native window on the greybox test level instead of Level 1
	BEARIO_LEVEL=greybox cargo run -p bear-io

dist: ## Build the wasm release and assemble dist/
	cargo build --release --target $(WASM_TARGET) -p bear-io
	rm -rf dist && mkdir -p dist
	cp target/$(WASM_TARGET)/release/bear-io.wasm dist/
	cp web/index.html web/mq_js_bundle.js dist/
	python3 tools/check_size.py

web: dist ## Build wasm and serve at http://localhost:$(PORT)
	@echo "Serving http://localhost:$(PORT)  (Ctrl-C to stop)"
	python3 -m http.server $(PORT) -d dist

test: ## Run unit tests (Rust and the Python art checks)
	cargo test --workspace
	python3 tools/test_sprites.py && python3 tools/test_audio.py

fmt:
	cargo fmt --all

lint: ## fmt check + clippy (native and wasm)
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo clippy -p bear-io --target $(WASM_TARGET) -- -D warnings

check: lint test dist ## Everything CI runs

clean:
	cargo clean
	rm -rf dist

demos: ## Record the bot's runs that "Watch the bot" plays (slow: minutes; DEMO_ONLY=docks for one level)
	cargo test --release -p bear-core record_demos -- --ignored --nocapture

# Play every level's bot run in the real game, with pictures (opens windows; a few minutes).
smoke:
	tools/smoke.sh
