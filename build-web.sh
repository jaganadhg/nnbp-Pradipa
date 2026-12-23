#!/bin/sh
# Builds the compiler for the browser (web/pkg) and for the Node tests (target/node).
set -eu
cd "$(dirname "$0")"
cargo build --release --lib --target wasm32-unknown-unknown
wasm=target/wasm32-unknown-unknown/release/pradipa.wasm
wasm-bindgen --target web --no-typescript --out-dir web/pkg "$wasm"
wasm-bindgen --target nodejs --no-typescript --out-dir target/node "$wasm"
