//! Process management utilities

pub(crate) type ProcessId = i32;

/// Provides access to a child process.
pub struct Child {
    _dummy: (),
}

pub(crate) use std::process::ExitStatus;
pub(crate) use std::process::Output;

impl Child {
    /// Returns the process ID of the child process, if available.
    pub fn id(&self) -> Option<u32> {
        None
    }

    /// Asynchronously waits for the child process to exit.
    pub async fn wait(&mut self) -> std::io::Result<ExitStatus> {
        Ok(std::process::ExitStatus::default())
    }

    /// Asynchronously waits for the child process to exit and collects its
    /// output.
    pub async fn wait_with_output(self) -> std::io::Result<Output> {
        Ok(std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        })
    }
}

pub(crate) fn spawn(command: std::process::Command) -> std::io::Result<Child> {
    let program = command.get_program().to_string_lossy().to_string();

    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!(
            "Command '{}' not found (external commands not supported in WASM yet)",
            program
        ),
    ))
}
