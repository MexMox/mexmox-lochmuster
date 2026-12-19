#!/usr/bin/env sh
# Baut dist/mexmox-lochmuster-<version>.zip (Rust + wasm32-unknown-unknown + wasm-tools nötig).
set -eu
cd "$(dirname "$0")"
VERSION=$(python3 -c "import json;print(json.load(open('package/plugin.json'))['version'])")
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mexmox_lochmuster.wasm -o package/mexmox-lochmuster.wasm
wasm-tools validate package/mexmox-lochmuster.wasm
mkdir -p dist
(cd package && zip -X -r "../dist/mexmox-lochmuster-$VERSION.zip" plugin.json mexmox-lochmuster.wasm icons ATTRIBUTION.md)
sha256sum "dist/mexmox-lochmuster-$VERSION.zip"
