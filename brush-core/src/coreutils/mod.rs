//! Coreutils dispatch - routes external commands to built-in coreutils implementations
//!
//! This module provides a busybox-style integration where coreutils are compiled
//! directly into the brush shell binary.

use std::collections::HashMap;
use std::io::{Read, Write};

/// Trait for coreutil implementations
pub trait Coreutil: Send + Sync {
    fn name(&self) -> &'static str;
    fn run(
        &self,
        args: &[String],
        env: &[(String, String)],
        cwd: &std::path::Path,
        stdin: &mut dyn Read,
        stdout: &mut dyn Write,
        stderr: &mut dyn Write,
    ) -> i32;
}

/// Registry of available coreutils
pub struct CoreutilsRegistry {
    commands: HashMap<String, Box<dyn Coreutil>>,
}

impl CoreutilsRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            commands: HashMap::new(),
        };
        registry.register_builtins();
        registry
    }

    fn register_builtins(&mut self) {
        // Register each coreutil here
        // These are basic implementations for MVP
        self.register(Box::new(LsCommand));
        self.register(Box::new(CatCommand));
        self.register(Box::new(EchoCommand));
        self.register(Box::new(MkdirCommand));
        self.register(Box::new(TouchCommand));
        self.register(Box::new(RmCommand));
        self.register(Box::new(CpCommand));
        self.register(Box::new(MvCommand));
        self.register(Box::new(PwdCommand));
        self.register(Box::new(EnvCommand));
        self.register(Box::new(HeadCommand));
    }

    pub fn register(&mut self, cmd: Box<dyn Coreutil>) {
        self.commands.insert(cmd.name().to_string(), cmd);
    }

    pub fn dispatch(
        &self,
        name: &str,
        args: &[String],
        env: &[(String, String)],
        cwd: &std::path::Path,
        stdin: &mut dyn Read,
        stdout: &mut dyn Write,
        stderr: &mut dyn Write,
    ) -> Option<i32> {
        self.commands
            .get(name)
            .map(|cmd| cmd.run(args, env, cwd, stdin, stdout, stderr))
    }

    pub fn has_command(&self, name: &str) -> bool {
        self.commands.contains_key(name)
    }
}

// Helper function to resolve paths relative to cwd
fn resolve_path(cwd: &std::path::Path, path: &str) -> std::path::PathBuf {
    let p = std::path::Path::new(path);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    }
}
