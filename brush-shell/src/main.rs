//! Main entry for the `brush` shell.

/// Wizer initialization function - pre-initializes coreutils registry
/// This is called by wizer at build time to snapshot initialized state
#[cfg(all(target_family = "wasm", feature = "coreutils"))]
#[unsafe(export_name = "wizer.initialize")]
pub extern "C" fn wizer_initialize() {
    // Pre-build the coreutils registry to initialize all 38 commands
    // This gets snapshotted into the pre-initialized wasm module
    let _registry = brush_core::coreutils::CoreutilsRegistry::new();
}

fn main() {
    brush_shell::entry::run();
}
