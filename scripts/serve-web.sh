#!/usr/bin/env bash
# Serve ./dist locally (wasm must be served over HTTP, not file://)
set -euo pipefail
cd "$(dirname "$0")/.."
PORT="${PORT:-8765}"
[ -d dist ] || ./scripts/build-web.sh
echo "Open http://localhost:${PORT}  (Ctrl-C to stop)"
python3 -m http.server "$PORT" -d dist
