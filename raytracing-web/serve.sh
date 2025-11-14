#!/bin/bash

# 检查是否已构建
if [ ! -d "pkg" ]; then
    echo "pkg directory not found. Building first..."
    ./build.sh
fi

echo "Starting HTTP server on http://localhost:8000"
echo "Press Ctrl+C to stop"
echo ""

# 尝试使用不同的服务器
if command -v python3 &> /dev/null; then
    python3 -m http.server 8000
elif command -v python &> /dev/null; then
    python -m SimpleHTTPServer 8000
elif command -v php &> /dev/null; then
    php -S localhost:8000
elif command -v npx &> /dev/null; then
    npx serve . -p 8000
else
    echo "Error: No HTTP server found. Please install one of:"
    echo "  - Python 3 (python3 -m http.server)"
    echo "  - PHP (php -S)"
    echo "  - Node.js (npx serve)"
fi

