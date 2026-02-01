#!/bin/bash
# Build script to create wizer-optimized brush wasm binary
# Usage: ./build-wizer.sh

set -e

echo "=========================================="
echo "Building Wizer-Optimized Brush WASM"
echo "=========================================="
echo ""

# Configuration
BRUSH_DIR="/Users/zklapow/dev/src/brush"
COREUTILS_DIR="/Users/zklapow/dev/src/coreutils"
WASM_TARGET="wasm32-wasip1"
RELEASE_DIR="$BRUSH_DIR/target/$WASM_TARGET/release"
OUTPUT_DIR="$BRUSH_DIR/target/wizer"

# Check for wizer
if ! command -v wizer &> /dev/null; then
    echo "❌ wizer not found! Installing..."
    cargo install wizer --all-features
fi

echo "✓ wizer found: $(which wizer)"
echo ""

# Step 1: Build brush wasm with coreutils
echo "Step 1: Building brush WASM with coreutils..."
cd "$BRUSH_DIR"
cargo build --release --target "$WASM_TARGET" \
    --manifest-path=brush-shell/Cargo.toml \
    --no-default-features \
    --features "minimal coreutils"

echo "✓ Build complete"
echo ""

# Step 2: Run wizer to pre-initialize
echo "Step 2: Running wizer pre-initialization..."
mkdir -p "$OUTPUT_DIR"

# Run wizer with WASI support (needed for temp file operations)
wizer "$RELEASE_DIR/brush.wasm" \
    -o "$OUTPUT_DIR/brush-wizer.wasm" \
    --allow-wasi \
    --init-func wizer.initialize

echo "✓ Wizer optimization complete"
echo ""

# Step 3: Compare file sizes
echo "Step 3: Comparing outputs..."
echo ""
echo "Original: $(ls -lh "$RELEASE_DIR/brush.wasm" | awk '{print $5}')"
echo "Wizer:    $(ls -lh "$OUTPUT_DIR/brush-wizer.wasm" | awk '{print $5}')"
echo ""

# Step 4: Test the optimized binary
echo "Step 4: Testing optimized binary..."
echo ""
echo "Running: seq 5 | head -3"
wasmtime run --dir=/tmp "$OUTPUT_DIR/brush-wizer.wasm" -c "seq 5 | head -3"
echo ""

echo "=========================================="
echo "Build Complete!"
echo "=========================================="
echo ""
echo "Output: $OUTPUT_DIR/brush-wizer.wasm"
echo ""
echo "To use the optimized version:"
echo "  wasmtime run --dir=/tmp $OUTPUT_DIR/brush-wizer.wasm -c 'your command'"
echo ""
echo "Expected speedup: 1.35x to 6.00x faster startup"
