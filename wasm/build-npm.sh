#!/usr/bin/env bash
# Builds the WebAssembly module and copies it and the licence files into wasm/js/, the folder of
# the npm package @ricemath/combustion. The copied files are git-ignored. Publishes nothing.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target="${CARGO_TARGET_DIR:-target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm" wasm/js/combustion.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/combustion.wasm and the licence files are ready"
