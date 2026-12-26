.DEFAULT_GOAL := help
.PHONY: help check fmt lint test test-scripts bench bench-report demo npm test-npm web doc reference clean

WASM_LIMIT := 60000

help: ## list the commands
	@awk -F":.*## " '/^[a-z-]+:.*## /{printf "%-14s%s\n", $$1, $$2}' $(MAKEFILE_LIST)

check: ## format, lint, tests and docs, with and without the features, the same as the CI
	cargo fmt --all --check
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
	cargo test --locked --workspace --all-features
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --all-features
	make test-scripts

fmt: ## format the code
	cargo fmt --all

lint: ## run clippy, with and without the features
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

test: ## run the tests with every feature
	cargo test --locked --workspace --all-features

test-scripts: ## run the tests of the scripts
	for test in scripts/*_test.sh; do $$test || exit 1; done

bench: ## measure the generators and the solvers, it takes a few minutes
	cargo bench --locked --workspace --all-features

bench-report: bench ## write the results of the benchmarks to docs/generated
	mkdir -p docs/generated
	scripts/bench_report.sh > docs/generated/bench.md

demo: ## draw a maze as SVG and PNG in target/demo
	cargo run --locked -p volun-core --example draw --features svg,png -- target/demo

npm: ## build the npm package in target/npm, it needs wasm-bindgen and wasm-opt
	scripts/build_npm.sh
	scripts/wasm_size.sh target/npm/volun_forge_bg.wasm $(WASM_LIMIT) > target/npm-size.md
	@cat target/npm-size.md

test-npm: npm ## test the npm package with Node
	node --test crates/volun-wasm/tests/package.test.js

web: npm ## serve the web example on http://localhost:8000
	rm -rf target/web
	cp -r crates/volun-wasm/web target/web
	cp -r target/npm target/web/forge
	python3 -m http.server --bind 127.0.0.1 --directory target/web 8000

doc: ## build the documentation
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --all-features --open

reference: ## build the documentation of the libraries for the web in target/reference
	rm -rf target/reference
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --exclude volun-cli --no-deps --all-features --target-dir target/reference-build
	cp -r target/reference-build/doc target/reference
	rm -f target/reference/.lock
	echo '<!doctype html><title>Volun Forge</title><meta http-equiv="refresh" content="0; url=volun/">' > target/reference/index.html

clean: ## remove the build output
	cargo clean
