//! Coreutils integration for brush shell
//!
//! This module integrates uutils/coreutils into brush for WASM targets.
//! Commands like cat, ls, echo, etc. are executed directly by calling
//! their uumain() functions instead of spawning external processes.

use std::collections::HashSet;
use std::ffi::OsString;

/// Registry of available coreutils commands
pub struct CoreutilsRegistry {
    commands: HashSet<String>,
}

impl CoreutilsRegistry {
    /// Create a new registry with all available coreutils registered
    pub fn new() -> Self {
        let mut commands = HashSet::new();

        // Register all available coreutils
        // Each utility is conditionally compiled based on feature flags

        #[cfg(feature = "uu_cat")]
        commands.insert("cat".to_string());

        #[cfg(feature = "uu_cp")]
        commands.insert("cp".to_string());

        #[cfg(feature = "uu_echo")]
        commands.insert("echo".to_string());

        #[cfg(feature = "uu_head")]
        commands.insert("head".to_string());

        #[cfg(feature = "uu_ls")]
        commands.insert("ls".to_string());

        #[cfg(feature = "uu_mkdir")]
        commands.insert("mkdir".to_string());

        #[cfg(feature = "uu_mv")]
        commands.insert("mv".to_string());

        #[cfg(feature = "uu_pwd")]
        commands.insert("pwd".to_string());

        #[cfg(feature = "uu_rm")]
        commands.insert("rm".to_string());

        #[cfg(feature = "uu_rmdir")]
        commands.insert("rmdir".to_string());

        #[cfg(feature = "uu_sleep")]
        commands.insert("sleep".to_string());

        #[cfg(feature = "uu_tail")]
        commands.insert("tail".to_string());

        #[cfg(feature = "uu_touch")]
        commands.insert("touch".to_string());

        #[cfg(feature = "uu_wc")]
        commands.insert("wc".to_string());

        Self { commands }
    }

    /// Check if a command is available in coreutils
    pub fn has_command(&self, name: &str) -> bool {
        self.commands.contains(name)
    }

    /// Execute a coreutils command by name
    /// Returns the exit code from the command (0 for success, non-zero for error)
    pub fn execute(&self, name: &str, args: Vec<String>) -> Option<i32> {
        if !self.commands.contains(name) {
            return None;
        }

        // Convert args to OsString iterator
        let os_args: Vec<OsString> = args.into_iter().map(Into::into).collect();

        // Dispatch to the appropriate utility
        // uumain returns i32 directly due to #[uucore::main] attribute
        let exit_code: i32 = match name {
            #[cfg(feature = "uu_cat")]
            "cat" => uu_cat::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_cp")]
            "cp" => uu_cp::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_echo")]
            "echo" => uu_echo::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_head")]
            "head" => uu_head::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_ls")]
            "ls" => uu_ls::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_mkdir")]
            "mkdir" => uu_mkdir::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_mv")]
            "mv" => uu_mv::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_pwd")]
            "pwd" => uu_pwd::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_rm")]
            "rm" => uu_rm::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_rmdir")]
            "rmdir" => uu_rmdir::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_sleep")]
            "sleep" => uu_sleep::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_tail")]
            "tail" => uu_tail::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_touch")]
            "touch" => uu_touch::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_wc")]
            "wc" => uu_wc::uumain(os_args.into_iter()),

            _ => return None,
        };

        Some(exit_code)
    }
}

impl Default for CoreutilsRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if coreutils support is available (WASM target only)
pub fn is_coreutils_available() -> bool {
    cfg!(target_family = "wasm")
}

/// Get list of available coreutils commands
pub fn list_coreutils() -> Vec<String> {
    let registry = CoreutilsRegistry::new();
    registry.commands.iter().cloned().collect()
}
