//! `vmshim`: copied to `<folder>\shim\<command>.exe`; runs the pinned or `current` version of that command.

use std::process::{Command, ExitCode};

use vmanager::error::Result;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("vmanager shim: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode> {
    let exe = std::env::current_exe()?;
    let cwd = std::env::current_dir()?;
    let launch = vmanager::shim::resolve(&exe, &cwd)?;

    let mut command = Command::new(&launch.program);
    command.args(&launch.args).args(std::env::args_os().skip(1));
    spawn(command)
}

#[cfg(unix)]
fn spawn(mut command: Command) -> Result<ExitCode> {
    use std::os::unix::process::CommandExt;

    // `exec` only returns on failure.
    Err(command.exec().into())
}

#[cfg(not(unix))]
fn spawn(mut command: Command) -> Result<ExitCode> {
    // Ctrl+C reaches every process on the console; the child handles it and the shim waits for its exit code.
    let _ = ctrlc::set_handler(|| {});
    let status = command.status()?;
    // `ExitCode` is only 8 bits wide; Windows exit codes are 32.
    std::process::exit(status.code().unwrap_or(1));
}
