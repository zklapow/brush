#!/bin/bash
# Benchmark script to measure wasmtime vs app initialization time
# Usage: ./benchmark-init.sh

set -e

BRUSH_WASM="/Users/zklapow/dev/src/brush/target/wasm32-wasip1/release/brush.wasm"
BRUSH_WIZER="/Users/zklapow/dev/src/brush/target/wizer/brush-wizer.wasm"
WASMtime="/opt/homebrew/bin/wasmtime"

ITERATIONS=20

echo "=========================================="
echo "Brush WASM Initialization Benchmark"
echo "=========================================="
echo ""
echo "This benchmark runs 'true' (no-op command) $ITERATIONS times"
echo "to measure initialization overhead."
echo ""

# Function to benchmark a command
benchmark_cmd() {
    local wasm_path="$1"
    local label="$2"
    local times=()
    
    echo "Testing: $label"
    echo "Path: $wasm_path"
    echo ""
    
    for i in $(seq 1 $ITERATIONS); do
        local start=$(date +%s%N)
        $WASMtime run --dir=/tmp "$wasm_path" -c "true" 2>/dev/null
        local end=$(date +%s%N)
        local duration=$(( (end - start) / 1000000 ))
        times+=($duration)
        echo -n "."
    done
    echo ""
    
    # Calculate stats
    local total=0
    local min=${times[0]}
    local max=${times[0]}
    
    for t in "${times[@]}"; do
        total=$((total + t))
        if (( t < min )); then min=$t; fi
        if (( t > max )); then max=$t; fi
    done
    
    local avg=$((total / ${#times[@]}))
    
    echo "Results for $label:"
    echo "  Average: ${avg}ms"
    echo "  Min: ${min}ms"
    echo "  Max: ${max}ms"
    echo ""
    
    # Return average for comparison
    echo "$avg"
}

echo "Running benchmark..."
echo ""

# Benchmark regular version
REGULAR_AVG=$(benchmark_cmd "$BRUSH_WASM" "Regular brush.wasm")

# Benchmark wizer version  
WIZER_AVG=$(benchmark_cmd "$BRUSH_WIZER" "Wizer-optimized brush-wizer.wasm")

echo "=========================================="
echo "Comparison Results"
echo "=========================================="
echo ""
echo "Regular version: ${REGULAR_AVG}ms"
echo "Wizer version:   ${WIZER_AVG}ms"

# Calculate speedup
if (( WIZER_AVG < REGULAR_AVG )); then
    SPEEDUP=$(echo "scale=2; $REGULAR_AVG / $WIZER_AVG" | bc 2>/dev/null || echo "N/A")
    SAVINGS=$((REGULAR_AVG - WIZER_AVG))
    echo ""
    echo "✓ Wizer is ${SPEEDUP}x faster"
    echo "✓ Saves ${SAVINGS}ms per invocation"
else
    SLOWDOWN=$(echo "scale=2; $WIZER_AVG / $REGULAR_AVG" | bc 2>/dev/null || echo "N/A")
    echo ""
    echo "⚠ Wizer is ${SLOWDOWN}x slower (unexpected)"
fi

echo ""
echo "Note: This measures total time including:"
echo "  1. Wasmtime module loading/instantiation"
echo "  2. App initialization (CoreutilsRegistry, etc.)"
echo "  3. Command execution"
echo ""
echo "To isolate just app initialization, the difference"
echo "between regular and wizer shows the overhead of"
echo "initializing the CoreutilsRegistry at runtime."
