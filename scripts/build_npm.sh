#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
target=wasm32-unknown-unknown
out=target/npm

rm -rf "$out"
cargo build --locked -p volun-wasm --profile wasm --target "$target" --target-dir target
wasm-bindgen --target web --out-dir "$out" --out-name volun_forge \
  "target/$target/wasm/volun_wasm.wasm"
wasm-opt -Os "$out/volun_forge_bg.wasm" -o "$out/volun_forge_bg.wasm"
cp crates/volun-wasm/npm/package.json LICENSE-MIT LICENSE-APACHE "$out"
