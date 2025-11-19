#!/bin/bash

echo "Building InputShare for $(uname -s)..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "Rust not found. Installing..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Build
cargo build --release

if [ $? -eq 0 ]; then
    echo ""
    echo "========================================"
    echo "Build successful!"
    echo "========================================"
    echo "Binary: target/release/inputshare"
    echo ""
    
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        echo "Linux detected:"
        echo "Run with: sudo ./target/release/inputshare server"
        echo "Or add user to input group: sudo usermod -a -G input \$USER"
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        echo "macOS detected:"
        echo "Grant Accessibility permissions in System Preferences"
        echo "Run with: ./target/release/inputshare server"
    fi
else
    echo "Build failed!"
    exit 1
fi
