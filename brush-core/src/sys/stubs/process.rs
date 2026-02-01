//! Process management utilities

pub(crate) type ProcessId = i32;

/// Provides access to a child process.
pub struct Child {
    output: Option<std::process::Output>,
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
        Ok(self.output.as_ref().map(|o| o.status).unwrap_or_default())
    }

    /// Asynchronously waits for the child process to exit and collects its
    /// output.
    pub async fn wait_with_output(mut self) -> std::io::Result<Output> {
        Ok(self.output.take().unwrap_or_else(|| Output {
            status: ExitStatus::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        }))
    }
}

pub(crate) fn spawn(command: std::process::Command) -> std::io::Result<Child> {
    let program = command.get_program().to_string_lossy().to_string();

    // Check if this is a host command
    if host_commands::is_host_command(&program) {
        return spawn_host_command(&program, &command);
    }

    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!(
            "Command '{}' not found (external commands not supported in WASM)",
            program
        ),
    ))
}

fn spawn_host_command(program: &str, command: &std::process::Command) -> std::io::Result<Child> {
    use std::io::Write;

    // Get command arguments
    let args: Vec<String> = command
        .get_args()
        .map(|s| s.to_string_lossy().to_string())
        .collect();

    // Create request file
    let request_file = "/tmp/.brush_host_cmd";
    let response_file = "/tmp/.brush_host_result";

    // Build request: program\narg1\narg2\n...\n--END--\n
    let mut request = format!("{program}\n");
    for arg in &args {
        request.push_str(arg);
        request.push('\n');
    }
    request.push_str("--END--\n");

    // Write request
    std::fs::write(request_file, request)?;

    // Wait for response (poll for file existence)
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_secs(30);

    while start.elapsed() < timeout {
        if std::path::Path::new(response_file).exists() {
            // Read response
            let response = std::fs::read_to_string(response_file)?;
            let _ = std::fs::remove_file(response_file);

            // Parse response: exit_code\nstdout\n--STDOUT--\nstderr\n--END--\n
            return parse_host_response(&response);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    Err(std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        "Host command timed out",
    ))
}

fn parse_host_response(response: &str) -> std::io::Result<Child> {
    let mut lines = response.lines();

    // First line is exit code
    let exit_code = lines
        .next()
        .and_then(|l| l.parse::<i32>().ok())
        .unwrap_or(1);

    // Collect stdout until --STDOUT-- marker
    let mut stdout = Vec::new();
    for line in &mut lines {
        if line == "--STDOUT--" {
            break;
        }
        stdout.extend_from_slice(line.as_bytes());
        stdout.push(b'\n');
    }

    // Collect stderr until --END-- marker
    let mut stderr = Vec::new();
    for line in &mut lines {
        if line == "--END--" {
            break;
        }
        stderr.extend_from_slice(line.as_bytes());
        stderr.push(b'\n');
    }

    // Create exit status (simulate with default if needed)
    let output = Output {
        status: ExitStatus::default(),
        stdout,
        stderr,
    };

    Ok(Child {
        output: Some(output),
    })
}

mod host_commands {
    use std::collections::HashSet;
    use std::sync::OnceLock;

    const HOST_COMMANDS_ENV: &str = "BRUSH_HOST_COMMANDS";
    static HOST_COMMANDS: OnceLock<HashSet<String>> = OnceLock::new();

    pub fn is_host_command(name: &str) -> bool {
        HOST_COMMANDS
            .get_or_init(|| {
                let mut cmds = HashSet::new();
                if let Ok(val) = std::env::var(HOST_COMMANDS_ENV) {
                    for cmd in val.split(',') {
                        let cmd = cmd.trim().to_lowercase();
                        if !cmd.is_empty() {
                            cmds.insert(cmd);
                        }
                    }
                }
                cmds
            })
            .contains(&name.to_lowercase())
    }
}

/// Check if a command name is in the host commands list
pub fn is_host_command(name: &str) -> bool {
    host_commands::is_host_command(name)
}
