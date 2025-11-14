#!/bin/bash
set -e

echo "Building raytracing-web..."

# 构建 WebAssembly
wasm-pack build --target web --out-dir pkg

echo "Build complete! Files are in ./pkg/"
echo ""
echo "To start a local server, run one of:"
echo "  python3 -m http.server 8000"
echo "  or"
echo "  npx serve ."
echo "  or"
echo "  php -S localhost:8000"

