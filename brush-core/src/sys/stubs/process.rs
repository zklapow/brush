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

    // First, check if this is a coreutils command (WASM only)
    #[cfg(target_family = "wasm")]
    {
        use crate::coreutils::CoreutilsRegistry;
        static COREUTILS: std::sync::OnceLock<CoreutilsRegistry> = std::sync::OnceLock::new();

        let coreutils = COREUTILS.get_or_init(CoreutilsRegistry::new);

        if coreutils.has_command(&program) {
            // Get command arguments (skip argv[0] which is the program name)
            let args: Vec<String> = std::iter::once(program.clone())
                .chain(command.get_args().map(|s| s.to_string_lossy().to_string()))
                .collect();

            // Execute the coreutil with captured output
            return spawn_coreutils_command(&program, args, coreutils);
        }
    }

    // Second, check if this is a host command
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

#[cfg(target_family = "wasm")]
fn spawn_coreutils_command(
    program: &str,
    args: Vec<String>,
    coreutils: &crate::coreutils::CoreutilsRegistry,
) -> std::io::Result<Child> {
    // Execute the coreutil with captured output using uucore's output capture API
    let (exit_code, stdout, stderr) =
        coreutils
            .execute_with_capture(program, args)
            .unwrap_or((1, Vec::new(), Vec::new()));

    // Create exit status from the exit code
    let status = std::process::ExitStatus::default();

    Ok(Child {
        output: Some(std::process::Output {
            status,
            stdout,
            stderr,
        }),
    })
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

            // Parse and write output directly to stdout/stderr
            return parse_and_write_host_response(&response);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    Err(std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        "Host command timed out",
    ))
}

fn parse_and_write_host_response(response: &str) -> std::io::Result<Child> {
    use std::io::Write;
    let mut lines = response.lines();

    // First line is exit code
    let exit_code = lines
        .next()
        .and_then(|l| l.parse::<i32>().ok())
        .unwrap_or(1);

    // Write stdout directly to shell stdout
    for line in &mut lines {
        if line == "--STDOUT--" {
            break;
        }
        println!("{line}");
    }

    // Write stderr directly to shell stderr
    let mut stderr_output = Vec::new();
    for line in &mut lines {
        if line == "--END--" {
            break;
        }
        eprintln!("{line}");
        stderr_output.extend_from_slice(line.as_bytes());
        stderr_output.push(b'\n');
    }

    // Flush output
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();

    // Create output with exit code
    let output = Output {
        status: ExitStatus::default(),
        stdout: Vec::new(),
        stderr: stderr_output,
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
