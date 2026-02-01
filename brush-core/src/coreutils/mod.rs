//! Coreutils integration for brush shell
//!
//! This module integrates uutils/coreutils into brush for WASM targets.
//! Commands are executed directly by calling their uumain() functions
//! instead of spawning external processes.
//!
//! NOTE: This only includes utilities that brush does NOT have as built-ins.
//! Excluded: echo, pwd, cd, printf, test, true, false, sleep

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

        // === File Viewing and Manipulation ===
        #[cfg(feature = "uu_cat")]
        commands.insert("cat".to_string());

        #[cfg(feature = "uu_head")]
        commands.insert("head".to_string());

        #[cfg(feature = "uu_tail")]
        commands.insert("tail".to_string());

        #[cfg(feature = "uu_wc")]
        commands.insert("wc".to_string());

        // === File Operations ===
        #[cfg(feature = "uu_cp")]
        commands.insert("cp".to_string());

        #[cfg(feature = "uu_mv")]
        commands.insert("mv".to_string());

        #[cfg(feature = "uu_rm")]
        commands.insert("rm".to_string());

        #[cfg(feature = "uu_mkdir")]
        commands.insert("mkdir".to_string());

        #[cfg(feature = "uu_rmdir")]
        commands.insert("rmdir".to_string());

        #[cfg(feature = "uu_touch")]
        commands.insert("touch".to_string());

        // === Directory Listing ===
        #[cfg(feature = "uu_ls")]
        commands.insert("ls".to_string());

        // === Path Manipulation ===
        #[cfg(feature = "uu_basename")]
        commands.insert("basename".to_string());

        #[cfg(feature = "uu_dirname")]
        commands.insert("dirname".to_string());

        // === Text Processing ===
        #[cfg(feature = "uu_cut")]
        commands.insert("cut".to_string());

        #[cfg(feature = "uu_paste")]
        commands.insert("paste".to_string());

        #[cfg(feature = "uu_join")]
        commands.insert("join".to_string());

        #[cfg(feature = "uu_comm")]
        commands.insert("comm".to_string());

        #[cfg(feature = "uu_uniq")]
        commands.insert("uniq".to_string());

        #[cfg(feature = "uu_tr")]
        commands.insert("tr".to_string());

        #[cfg(feature = "uu_expand")]
        commands.insert("expand".to_string());

        #[cfg(feature = "uu_unexpand")]
        commands.insert("unexpand".to_string());

        #[cfg(feature = "uu_fold")]
        commands.insert("fold".to_string());

        #[cfg(feature = "uu_fmt")]
        commands.insert("fmt".to_string());

        #[cfg(feature = "uu_tee")]
        commands.insert("tee".to_string());

        // === Sequencing and Generation ===
        #[cfg(feature = "uu_seq")]
        commands.insert("seq".to_string());

        #[cfg(feature = "uu_yes")]
        commands.insert("yes".to_string());

        // === Checksums and Encoding ===
        #[cfg(feature = "uu_base32")]
        commands.insert("base32".to_string());

        #[cfg(feature = "uu_base64")]
        commands.insert("base64".to_string());

        #[cfg(feature = "uu_md5sum")]
        commands.insert("md5sum".to_string());

        #[cfg(feature = "uu_sha1sum")]
        commands.insert("sha1sum".to_string());

        #[cfg(feature = "uu_sha256sum")]
        commands.insert("sha256sum".to_string());

        #[cfg(feature = "uu_sha384sum")]
        commands.insert("sha384sum".to_string());

        #[cfg(feature = "uu_sha512sum")]
        commands.insert("sha512sum".to_string());

        // === Time and Environment ===
        #[cfg(feature = "uu_date")]
        commands.insert("date".to_string());

        #[cfg(feature = "uu_printenv")]
        commands.insert("printenv".to_string());

        Self { commands }
    }

    /// Check if a command is available in coreutils
    pub fn has_command(&self, name: &str) -> bool {
        self.commands.contains(name)
    }

    /// Execute a coreutils command by name (writes directly to stdout/stderr)
    /// Returns the exit code from the command (0 for success, non-zero for error)
    #[allow(clippy::too_many_lines)]
    pub fn execute(&self, name: &str, args: Vec<String>) -> Option<i32> {
        if !self.commands.contains(name) {
            return None;
        }

        // Convert args to OsString iterator
        let os_args: Vec<OsString> = args.into_iter().map(Into::into).collect();

        // Dispatch to the appropriate utility
        // uumain returns i32 directly due to #[uucore::main] attribute
        let exit_code: i32 = match name {
            // === File Viewing and Manipulation ===
            #[cfg(feature = "uu_cat")]
            "cat" => uu_cat::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_head")]
            "head" => uu_head::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_tail")]
            "tail" => uu_tail::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_wc")]
            "wc" => uu_wc::uumain(os_args.into_iter()),

            // === File Operations ===
            #[cfg(feature = "uu_cp")]
            "cp" => uu_cp::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_mv")]
            "mv" => uu_mv::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_rm")]
            "rm" => uu_rm::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_mkdir")]
            "mkdir" => uu_mkdir::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_rmdir")]
            "rmdir" => uu_rmdir::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_touch")]
            "touch" => uu_touch::uumain(os_args.into_iter()),

            // === Directory Listing ===
            #[cfg(feature = "uu_ls")]
            "ls" => uu_ls::uumain(os_args.into_iter()),

            // === Path Manipulation ===
            #[cfg(feature = "uu_basename")]
            "basename" => uu_basename::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_dirname")]
            "dirname" => uu_dirname::uumain(os_args.into_iter()),

            // === Text Processing ===
            #[cfg(feature = "uu_cut")]
            "cut" => uu_cut::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_paste")]
            "paste" => uu_paste::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_join")]
            "join" => uu_join::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_comm")]
            "comm" => uu_comm::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_uniq")]
            "uniq" => uu_uniq::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_tr")]
            "tr" => uu_tr::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_expand")]
            "expand" => uu_expand::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_unexpand")]
            "unexpand" => uu_unexpand::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_fold")]
            "fold" => uu_fold::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_fmt")]
            "fmt" => uu_fmt::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_tee")]
            "tee" => uu_tee::uumain(os_args.into_iter()),

            // === Sequencing and Generation ===
            #[cfg(feature = "uu_seq")]
            "seq" => uu_seq::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_yes")]
            "yes" => uu_yes::uumain(os_args.into_iter()),

            // === Checksums and Encoding ===
            #[cfg(feature = "uu_base32")]
            "base32" => uu_base32::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_base64")]
            "base64" => uu_base64::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_md5sum")]
            "md5sum" => uu_md5sum::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_sha1sum")]
            "sha1sum" => uu_sha1sum::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_sha256sum")]
            "sha256sum" => uu_sha256sum::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_sha384sum")]
            "sha384sum" => uu_sha384sum::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_sha512sum")]
            "sha512sum" => uu_sha512sum::uumain(os_args.into_iter()),

            // === Time and Environment ===
            #[cfg(feature = "uu_date")]
            "date" => uu_date::uumain(os_args.into_iter()),

            #[cfg(feature = "uu_printenv")]
            "printenv" => uu_printenv::uumain(os_args.into_iter()),

            _ => return None,
        };

        Some(exit_code)
    }

    /// Execute a coreutils command with captured output (for use in pipes)
    /// Returns (exit_code, stdout_bytes, stderr_bytes)
    #[allow(clippy::too_many_lines)]
    pub fn execute_with_capture(
        &self,
        name: &str,
        args: Vec<String>,
    ) -> Option<(i32, Vec<u8>, Vec<u8>)> {
        if !self.commands.contains(name) {
            return None;
        }

        // Convert args to OsString iterator
        let os_args: Vec<OsString> = args.into_iter().map(Into::into).collect();

        let mut stdout_buf = Vec::new();
        let mut stderr_buf = Vec::new();

        // Use uucore's output capture system
        let exit_code: i32 = match name {
            // === File Viewing and Manipulation ===
            #[cfg(feature = "uu_cat")]
            "cat" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_cat::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_head")]
            "head" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_head::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_tail")]
            "tail" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_tail::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_wc")]
            "wc" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_wc::uumain(os_args.into_iter())
            }),

            // === Directory Listing ===
            #[cfg(feature = "uu_ls")]
            "ls" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_ls::uumain(os_args.into_iter())
            }),

            // === Path Manipulation ===
            #[cfg(feature = "uu_basename")]
            "basename" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_basename::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_dirname")]
            "dirname" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_dirname::uumain(os_args.into_iter())
            }),

            // === Sequencing and Generation ===
            #[cfg(feature = "uu_seq")]
            "seq" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_seq::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_yes")]
            "yes" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_yes::uumain(os_args.into_iter())
            }),

            // === Text Processing ===
            #[cfg(feature = "uu_cut")]
            "cut" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_cut::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_paste")]
            "paste" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_paste::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_join")]
            "join" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_join::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_comm")]
            "comm" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_comm::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_uniq")]
            "uniq" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_uniq::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_tr")]
            "tr" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_tr::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_expand")]
            "expand" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_expand::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_unexpand")]
            "unexpand" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_unexpand::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_fold")]
            "fold" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_fold::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_fmt")]
            "fmt" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_fmt::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_tee")]
            "tee" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_tee::uumain(os_args.into_iter())
            }),

            // === File Operations (for completeness) ===
            #[cfg(feature = "uu_cp")]
            "cp" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_cp::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_mv")]
            "mv" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_mv::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_rm")]
            "rm" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_rm::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_mkdir")]
            "mkdir" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_mkdir::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_rmdir")]
            "rmdir" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_rmdir::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_touch")]
            "touch" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_touch::uumain(os_args.into_iter())
            }),

            // === Checksums and Encoding ===
            #[cfg(feature = "uu_base32")]
            "base32" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_base32::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_base64")]
            "base64" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_base64::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_md5sum")]
            "md5sum" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_md5sum::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_sha1sum")]
            "sha1sum" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_sha1sum::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_sha256sum")]
            "sha256sum" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_sha256sum::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_sha384sum")]
            "sha384sum" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_sha384sum::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_sha512sum")]
            "sha512sum" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_sha512sum::uumain(os_args.into_iter())
            }),

            // === Time and Environment ===
            #[cfg(feature = "uu_date")]
            "date" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_date::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_printenv")]
            "printenv" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_printenv::uumain(os_args.into_iter())
            }),

            // === Control/Status Commands (minimal output) ===
            #[cfg(feature = "uu_sleep")]
            "sleep" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_sleep::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_true")]
            "true" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_true::uumain(os_args.into_iter())
            }),

            #[cfg(feature = "uu_false")]
            "false" => uucore::output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
                uu_false::uumain(os_args.into_iter())
            }),

            // For other commands, fall back to direct execution (they'll write to terminal)
            _ => {
                return self
                    .execute(
                        name,
                        os_args
                            .into_iter()
                            .map(|s| s.to_string_lossy().to_string())
                            .collect(),
                    )
                    .map(|code| (code, Vec::new(), Vec::new()));
            }
        };

        Some((exit_code, stdout_buf, stderr_buf))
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
