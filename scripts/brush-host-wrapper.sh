#!/bin/bash
# Host wrapper for brush WASM shell
# This script runs brush in wasmtime and handles host command execution

# Usage: ./brush-host-wrapper.sh [brush-args...]

# Track the original directory where the wrapper was invoked
ORIGINAL_DIR="$(pwd)"

# Set host commands that should be executed on the host system
# Add more commands as needed, separated by commas
export BRUSH_HOST_COMMANDS="git,ssh,curl,wget,npm,node,python,python3,cargo,go,rustc,docker,kubectl"

# Temporary files for host command protocol
REQUEST_FILE="/tmp/.brush_host_cmd"
RESPONSE_FILE="/tmp/.brush_host_result"

# Clean up any stale files
rm -f "$REQUEST_FILE" "$RESPONSE_FILE"

# Function to handle host commands
handle_host_commands() {
    while true; do
        if [[ -f "$REQUEST_FILE" ]]; then
            # Read the request
            local request
            request=$(cat "$REQUEST_FILE")
            rm -f "$REQUEST_FILE"
            
            # Parse request: first line is program, rest are args
            local program
            local args=()
            local reading_args=false
            
            while IFS= read -r line; do
                if [[ "$reading_args" == false ]]; then
                    program="$line"
                    reading_args=true
                elif [[ "$line" == "--END--" ]]; then
                    break
                else
                    args+=("$line")
                fi
            done <<< "$request"
            
            # Execute the command in the original directory
            local stdout_file=$(mktemp)
            local stderr_file=$(mktemp)
            
            if command -v "$program" &> /dev/null; then
                (cd "$ORIGINAL_DIR" && "$program" "${args[@]}" > "$stdout_file" 2> "$stderr_file")
                local exit_code=$?
            else
                echo "Command not found: $program" > "$stderr_file"
                local exit_code=127
            fi
            
            # Build response
            {
                echo "$exit_code"
                cat "$stdout_file"
                echo "--STDOUT--"
                cat "$stderr_file"
                echo "--END--"
            } > "$RESPONSE_FILE"
            
            # Cleanup
            rm -f "$stdout_file" "$stderr_file"
        fi
        
        # Small delay to prevent busy-waiting
        sleep 0.01
    done
}

# Start host command handler in background
handle_host_commands &
HOST_HANDLER_PID=$!

# Wait for handler to be ready
sleep 0.1

# Cleanup function
cleanup() {
    kill "$HOST_HANDLER_PID" 2>/dev/null
    rm -f "$REQUEST_FILE" "$RESPONSE_FILE"
}
trap cleanup EXIT

# Run brush in wasmtime
# Allow access to current directory and pass through BRUSH_HOST_COMMANDS
/opt/homebrew/bin/wasmtime run \
    --env "BRUSH_HOST_COMMANDS=$BRUSH_HOST_COMMANDS" \
    --dir="." \
    --dir="/tmp" \
    "/Users/zklapow/dev/src/brush/target/wasm32-wasip1/release/brush.wasm" \
    "$@"
