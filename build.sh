#!/usr/bin/env bash
set -euo pipefail

echo "Building snake-game WASM..."
wasm-pack build --target web --out-dir web/pkg --no-typescript

echo ""
echo "Build complete! To play:"
echo "  cd web && python3 -m http.server 8080"
echo "  then open http://localhost:8080"
