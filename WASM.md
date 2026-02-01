# WASM/WASI Support for Brush Shell

This document describes the WASM/WASI support for the brush shell, including how to build, run, and extend it.

## Overview

Brush can be compiled to WebAssembly (WASM) using the WASI Preview 1 target (`wasm32-wasip1`). This allows brush to run in WASM runtimes like wasmtime, wasmer, or embedded in applications using WASM engines like Chicory (Java).

## Building

### Prerequisites

1. **Rust toolchain** with WASM target:
```bash
rustup target add wasm32-wasip1
```

2. **wasmtime** (recommended runtime):
```bash
# macOS with Homebrew
brew install wasmtime

# Or download from https://wasmtime.dev/
curl https://wasmtime.dev/install.sh -sSf | bash

# Verify installation
wasmtime --version
```

### Build Commands

```bash
# Debug build
cargo build --target wasm32-wasip1 --no-default-features --features minimal

# Release build (recommended)
cargo build --release --target wasm32-wasip1 --no-default-features --features minimal
```

The compiled binary will be at:
`target/wasm32-wasip1/release/brush.wasm` (release) or 
`target/wasm32-wasip1/debug/brush.wasm` (debug)

## Testing with wasmtime

### Installation

wasmtime is the recommended WebAssembly runtime for testing brush:

```bash
# macOS
brew install wasmtime

# Linux
curl https://wasmtime.dev/install.sh -sSf | bash

# Windows
winget install BytecodeAlliance.Wasmtime
```

### Basic Testing

#### Test Built-in Commands

```bash
# Test echo
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "echo hello world"
# Output: hello world

# Test pwd
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "pwd"
# Output: /

# Test cd
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "cd / && pwd"
# Output: /
```

#### Test Shell Features

```bash
# Variables
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "FOO=bar; echo \$FOO"

# Arithmetic
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "echo \$((2 + 3))"

# Command substitution (built-ins only)
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "RESULT=\$(echo test); echo \$RESULT"

# Pipelines (built-ins only)
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "echo hello | cat"

# Control structures
wasmtime run --dir=. target/wasm32-wasip1/release/brush.wasm -c "if true; then echo yes; fi"
```

### Testing with Host Commands

Host commands require:
1. `/tmp` directory mapped
2. `BRUSH_HOST_COMMANDS` environment variable set
3. Host command handler running (or pre-created response files for testing)

#### Manual Testing

Create a test response file:

```bash
# Pre-create a response
{
  echo "0"
  echo "Output from host"
  echo "--STDOUT--"
  echo ""
  echo "--END--"
} > /tmp/.brush_host_result

# Run brush with the host command
wasmtime run \
  --env "BRUSH_HOST_COMMANDS=testcmd" \
  --dir=. --dir=/tmp \
  target/wasm32-wasip1/release/brush.wasm \
  -c "testcmd"
```

#### Testing with Live Host Handler

Run a host handler in another terminal:

```bash
# Terminal 1 - Host handler
while true; do
  if [ -f /tmp/.brush_host_cmd ]; then
    cat /tmp/.brush_host_cmd
    rm -f /tmp/.brush_host_cmd
    
    # Create response
    {
      echo "0"
      git log --oneline -1
      echo "--STDOUT--"
      echo ""
      echo "--END--"
    } > /tmp/.brush_host_result
  fi
  sleep 0.1
done
```

Then in Terminal 2:

```bash
wasmtime run \
  --env "BRUSH_HOST_COMMANDS=git" \
  --dir=. --dir=/tmp \
  target/wasm32-wasip1/release/brush.wasm \
  -c "git log --oneline -1"
```

### Common wasmtime Flags

```bash
# Map multiple directories
wasmtime run \
  --dir=. \                    # Current directory as /
  --dir=/tmp \                 # /tmp directory
  --dir=/home/user:/home \     # Map host /home/user to guest /home
  brush.wasm

# Pass environment variables
wasmtime run \
  --env "FOO=bar" \
  --env "BRUSH_HOST_COMMANDS=git,node" \
  brush.wasm -c "echo \$FOO"

# Enable debug output
wasmtime run -D debug-info --dir=. brush.wasm -c "command"

# Set memory limits
wasmtime run --max-memory-size=128MB --dir=. brush.wasm -c "command"
```

### Debug Mode

For debugging issues:

```bash
# Build debug version
cargo build --target wasm32-wasip1 --no-default-features --features minimal

# Run with debug info
wasmtime run -D debug-info --dir=. target/wasm32-wasip1/debug/brush.wasm -c "command"

# Enable WASI tracing
wasmtime run -D wasi-modules=preview1 --dir=. brush.wasm -c "command"
```

## Running

### Basic Usage with wasmtime

```bash
wasmtime run --dir=. brush.wasm -c "echo hello"
```

### With Host Command Support

To enable host command execution (see below):

```bash
export BRUSH_HOST_COMMANDS="git,node,npm"
wasmtime run \
  --env "BRUSH_HOST_COMMANDS=$BRUSH_HOST_COMMANDS" \
  --dir=. --dir=/tmp \
  brush.wasm -c "git status"
```

### Using the Wrapper Script

A convenience wrapper script is provided at `scripts/brush-host-wrapper.sh`:

```bash
./scripts/brush-host-wrapper.sh -c "echo built-in; git log; echo done"
```

This script:
- Sets up the `BRUSH_HOST_COMMANDS` environment variable
- Starts a background handler for host command execution
- Manages cleanup on exit

## Features

### What Works

- **Built-in commands**: `echo`, `pwd`, `cd`, `export`, `unset`, `alias`, etc.
- **Shell arithmetic**: `$((1 + 2))`
- **Variable expansion**: `$VAR`, `${VAR}`
- **Command substitution**: `$(command)` (built-ins only)
- **Pipelines**: `echo hello | cat` (built-ins only)
- **Redirections**: `>`, `>>`, `<` (file system permitting)
- **Control structures**: `if`, `for`, `while`, `case`
- **Functions**: Define and call shell functions

### Host Command Execution

External commands (like `git`, `npm`, etc.) cannot run directly in WASM. Instead, brush supports a host command protocol where specified commands are executed on the host system via a file-based communication channel.

#### How It Works

1. Shell detects a command in `BRUSH_HOST_COMMANDS` list
2. Shell writes request to `/tmp/.brush_host_cmd`:
   ```
   program
   arg1
   arg2
   --END--
   ```
3. Host wrapper monitors for request file
4. Host wrapper executes command and writes response to `/tmp/.brush_host_result`:
   ```
   <exit_code>
   <stdout line 1>
   <stdout line 2>
   --STDOUT--
   <stderr line 1>
   --END--
   ```
5. Shell reads response and displays output

#### Configuration

Set the `BRUSH_HOST_COMMANDS` environment variable with comma-separated command names:

```bash
export BRUSH_HOST_COMMANDS="git,ssh,curl,wget,npm,node,python,docker,kubectl"
```

Only commands in this list will be delegated to the host. All other external commands will fail with "command not found".

## Limitations

### Not Supported

1. **Direct process spawning**: Cannot spawn child processes via `fork()`/`exec()` (WASI limitation)
2. **Signals**: No Unix signal handling (SIGINT, SIGTERM, etc.)
3. **Job control**: No background jobs (`&`, `fg`, `bg`)
4. **Terminal control**: No raw mode, no interactive line editing
5. **Unix sockets**: Cannot create or connect to Unix domain sockets
6. **Permissions**: Cannot query or set Unix file permissions
7. **Users/groups**: No user/group ID queries

### Partial Support

1. **File system**: Read/write works, but some metadata operations fail
2. **Current directory**: Defaults to `/` if not specified, use `--dir=` to map directories
3. **Environment variables**: Must be explicitly passed via runtime

## Architecture

### Key Changes

#### 1. Process Management (`brush-core/src/sys/stubs/process.rs`)

The WASM process stub:
- Returns a mock `Child` struct for compatibility
- Implements host command detection and execution protocol
- Falls back to "command not found" for non-host commands

#### 2. Path Search (`brush-core/src/shell/fs.rs`)

Modified `find_first_executable_in_path()`:
- On WASM, returns `None` for non-host commands
- Returns a dummy path for host commands (so they're recognized as executable)

#### 3. Working Directory (`brush-core/src/shell.rs`)

Added `get_default_working_dir()`:
- WASI: Returns `"/"` (std::env::current_dir() panics on WASI)
- Native: Calls `std::env::current_dir()`

#### 4. Filesystem Stubs (`brush-core/src/sys/stubs/fs.rs`)

Returns sensible defaults for filesystem operations:
- `executable()`: Returns `true` (path search handles restrictions)
- `readable()`/`writable()`: Returns `true`
- Device/socket checks: Returns `false`

## Integrating with Other Runtimes

### Chicory (Java)

See the Java implementation guide in the examples directory. Key points:

1. Setup WASI with preopened directories (`/tmp`, `.`)
2. Pass `BRUSH_HOST_COMMANDS` environment variable
3. Run host command handler in separate thread
4. Monitor `/tmp/.brush_host_cmd` for requests
5. Write responses to `/tmp/.brush_host_result`

Example structure:
```java
// Start handler thread
HostCommandHandler handler = new HostCommandHandler();
new Thread(handler).start();

try {
    // Run brush WASM
    WasiPreview1 wasi = WasiPreview1.builder()
        .withEnvironment("BRUSH_HOST_COMMANDS", "git,node")
        .withPreopenedDirs(Arrays.asList("/tmp:/tmp", ".:."))
        .build();
    
    Module module = Module.builder(wasmBytes).build();
    Instance instance = module.instantiate(wasi.toHostImports());
    instance.exports().function("_start").apply();
} finally {
    handler.stop();
}
```

### Other Runtimes

The protocol is simple enough to implement in any language:

1. **Setup**: Preopen `/tmp` and working directory
2. **Environment**: Set `BRUSH_HOST_COMMANDS`  
3. **Handler Thread**: Poll `/tmp/.brush_host_cmd` every 10ms
4. **Execute**: Run requested command, capture stdout/stderr
5. **Respond**: Write formatted response to `/tmp/.brush_host_result`

## Troubleshooting

### "no filesystem on wasm" panic

Cause: Code is trying to access files without proper WASI directory mapping

Fix: Add `--dir=/path` flags to wasmtime

### "command not found" for external commands

Cause: Command not in `BRUSH_HOST_COMMANDS` or host handler not running

Fix: Add command to whitelist and ensure handler is active

### Commands hang/time out

Cause: Host handler not responding

Fix: Check that handler is running and writing response file

### Empty output from host commands

Cause: Response file not properly formatted

Fix: Ensure format includes all markers (`--STDOUT--`, `--END--`)

## Development

### Testing Changes

```bash
# Quick test
cd brush
./scripts/brush-host-wrapper.sh -c "echo test"

# Full test
cargo test --target wasm32-wasip1 --no-default-features --features minimal
```

### Debug Mode

Build with debug symbols for better stack traces:
```bash
cargo build --target wasm32-wasip1 --no-default-features --features minimal
wasmtime run --dir=. target/wasm32-wasip1/debug/brush.wasm -c "command"
```

## Future Improvements

- [ ] Coreutils integration (busybox-style built-ins)
- [ ] WASI Preview 2 support (when available)
- [ ] Better exit code handling
- [ ] Pipes between host and WASM commands
- [ ] Environment variable synchronization
- [ ] Working directory synchronization

## Related Files

- `brush-core/src/sys/stubs/process.rs` - Process spawning and host commands
- `brush-core/src/sys/stubs/fs.rs` - Filesystem operations
- `brush-core/src/shell.rs` - Shell initialization
- `brush-core/src/shell/fs.rs` - Path search
- `scripts/brush-host-wrapper.sh` - Bash wrapper script
