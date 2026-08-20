#!/usr/bin/env bash
# Build the browser version of the game into ./dist
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --target wasm32-unknown-unknown

rm -rf dist
mkdir -p dist
cp web/* dist/
cp target/wasm32-unknown-unknown/release/arcade-adventures.wasm dist/arcade-adventures.wasm

echo "Built dist/ ($(du -sh dist | cut -f1)). Run scripts/serve-web.sh to try it."
