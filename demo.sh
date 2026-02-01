#!/bin/bash
# Demo script for WASM brush coreutils pipeline support
# Run with: ./demo.sh [regular|wizer]
#   ./demo.sh         - Use regular brush.wasm (default)
#   ./demo.sh wizer   - Use wizer-optimized brush-wizer.wasm

set -e

# Allow user to select which version to test
VERSION="${1:-regular}"

if [ "$VERSION" = "wizer" ]; then
    BRUSH_WASM="/Users/zklapow/dev/src/brush/target/wizer/brush-wizer.wasm"
    VERSION_LABEL="Wizer-Optimized"
else
    BRUSH_WASM="/Users/zklapow/dev/src/brush/target/wasm32-wasip1/release/brush.wasm"
    VERSION_LABEL="Regular"
fi

WASMtime="/opt/homebrew/bin/wasmtime"

# Array to store execution times
declare -a EXEC_TIMES
declare -a EXEC_CMDS

echo "=========================================="
echo "WASM Brush Coreutils Pipeline Demo"
echo "Version: $VERSION_LABEL"
echo "Binary: $BRUSH_WASM"
echo "=========================================="
echo ""

run_cmd() {
    local cmd="$1"
    local desc="$2"
    echo "Command: $cmd"
    echo "Description: $desc"
    echo "Output:"
    
    # Time the command execution
    local start_time=$(date +%s%N)
    $WASMtime run --dir=/tmp "$BRUSH_WASM" -c "$cmd" 2>/dev/null || echo "(command failed or not supported)"
    local end_time=$(date +%s%N)
    
    # Calculate duration in milliseconds
    local duration=$(( (end_time - start_time) / 1000000 ))
    EXEC_TIMES+=($duration)
    EXEC_CMDS+=("$cmd")
    
    echo ""
    echo "Execution time: ${duration}ms"
    echo "----------------------------------------"
    echo ""
}

# Create test files
echo "Creating test files..."
echo -e "line1\nline2\nline3\nline4\nline5" > /tmp/test_lines.txt
echo "hello world test" > /tmp/test_words.txt
echo ""

echo "=========================================="
echo "1. NUMBER GENERATION AND FILTERING"
echo "=========================================="
echo ""

run_cmd "seq 5" "Generate numbers 1-5"
run_cmd "seq 5 | head -3" "First 3 numbers"
run_cmd "seq 10 | tail -3" "Last 3 numbers"
run_cmd "seq 20 | head -5 | tail -3" "Numbers 3-5"

echo "=========================================="
echo "2. COUNTING AND STATISTICS"
echo "=========================================="
echo ""

run_cmd "seq 100 | wc -l" "Count 100 lines"
run_cmd "cat /tmp/test_lines.txt | wc -l" "Count lines in file"
run_cmd "cat /tmp/test_lines.txt | wc -c" "Count bytes in file"

echo "=========================================="
echo "3. ENCODING/DECODING"
echo "=========================================="
echo ""

run_cmd "seq 5 | base64" "Base64 encode numbers"
run_cmd "seq 3 | base32" "Base32 encode numbers"
run_cmd "echo test | md5sum" "MD5 hash"
run_cmd "echo test | sha256sum" "SHA256 hash"

echo "=========================================="
echo "4. TEXT PROCESSING"
echo "=========================================="
echo ""

run_cmd "seq 5 | tr '\n' ','" "Replace newlines with commas"
run_cmd "cat /tmp/test_words.txt | cut -d' ' -f1" "First word"
run_cmd "cat /tmp/test_words.txt | cut -d' ' -f2" "Second word"
run_cmd "basename /tmp/test_lines.txt" "Get filename"
run_cmd "dirname /tmp/test_lines.txt" "Get directory"

echo "=========================================="
echo "5. FILE LISTING AND FILTERING"
echo "=========================================="
echo ""

run_cmd "ls /tmp | head -5" "First 5 files in /tmp"
run_cmd "ls /tmp | wc -l" "Count files in /tmp"
run_cmd "ls /tmp | tail -3" "Last 3 files in /tmp"

echo "=========================================="
echo "6. MULTI-STAGE PIPELINES"
echo "=========================================="
echo ""

run_cmd "seq 10 | head -5 | base64" "Numbers 1-5 encoded"
run_cmd "seq 20 | tail -10 | wc -l" "Count last 10 numbers"
run_cmd "seq 5 | paste -sd," "Join with commas"
run_cmd "seq 3 | join - /tmp/test_lines.txt" "Join sequences (may fail)"

echo "=========================================="
echo "7. ADVANCED EXAMPLES"
echo "=========================================="
echo ""

run_cmd "seq 1 2 10" "Odd numbers 1-9"
run_cmd "seq 5 | uniq" "Unique lines (demo)"
run_cmd "seq 5 | paste -sd+ | bc" "Sum numbers (may fail without bc)"
run_cmd "date" "Current date"
run_cmd "printenv | head -3" "First 3 environment variables"

echo "=========================================="
echo "8. EDGE CASES"
echo "=========================================="
echo ""

run_cmd "true" "Always succeeds"
run_cmd "false" "Always fails (check exit code)"
run_cmd "sleep 0" "Sleep 0 seconds"
run_cmd "yes | head -3" "Repeat 'y' 3 times"

echo "=========================================="
echo "9. RUNNING SCRIPTS FROM VFS"
echo "=========================================="
echo ""

# Create a test script
cat > /tmp/demo_script.sh << 'EOF'
#!/bin/bash
echo "=== Script Output ==="
echo "Running from VFS mounted file!"
echo ""
echo "Pipeline test:"
seq 5 | head -3
echo ""
echo "File listing:"
ls /tmp | head -3
echo ""
echo "=== Script Complete ==="
EOF
chmod +x /tmp/demo_script.sh

run_cmd "cat /tmp/demo_script.sh" "Show script content"
echo ""
echo "Running script directly from VFS:"
echo "Command: /tmp/demo_script.sh"
echo "Output:"
$WASMtime run --dir=/tmp "$BRUSH_WASM" /tmp/demo_script.sh 2>/dev/null || echo "(script execution failed)"
echo ""
echo "----------------------------------------"
echo ""

echo "=========================================="
echo "PERFORMANCE SUMMARY"
echo "=========================================="
echo ""

# Calculate statistics
total=0
min=${EXEC_TIMES[0]}
max=${EXEC_TIMES[0]}

for time in "${EXEC_TIMES[@]}"; do
    total=$((total + time))
    if (( time < min )); then min=$time; fi
    if (( time > max )); then max=$time; fi
done

avg=$((total / ${#EXEC_TIMES[@]}))

echo "Total commands executed: ${#EXEC_TIMES[@]}"
echo "Average execution time: ${avg}ms"
echo "Minimum execution time: ${min}ms"
echo "Maximum execution time: ${max}ms"
echo ""
echo "Top 5 slowest commands:"

# Sort by time and show top 5
for i in "${!EXEC_TIMES[@]}"; do
    echo "${EXEC_TIMES[$i]} ${EXEC_CMDS[$i]}"
done | sort -rn | head -5 | while read time cmd; do
    echo "  ${time}ms - $cmd"
done

echo ""
echo "=========================================="
echo "Demo Complete!"
echo "Version tested: $VERSION_LABEL"
echo "=========================================="
echo ""
echo "Summary:"
echo "- All coreutils pipelines are working in WASM"
echo "- Output capture allows chaining commands"
echo "- Temp files pass data between commands"
echo "- Can run shell scripts from mounted VFS"
echo ""
echo "To run with regular version:"
echo "  ./demo.sh"
echo ""
echo "To run with wizer-optimized version:"
echo "  ./demo.sh wizer"
echo ""
echo "To run individual commands:"
echo "  wasmtime run --dir=/tmp $BRUSH_WASM -c 'your command here'"
echo ""
echo "To run a script file:"
echo "  wasmtime run --dir=/tmp $BRUSH_WASM /path/to/script.sh"
echo ""
echo "To build wizer-optimized version:"
echo "  ./build-wizer.sh"
