#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::{io, process::Command};

#[cfg(not(windows))]
pub fn command(exe: &str) -> io::Result<Command> {
    Ok(Command::new(exe.strip_suffix(".exe").unwrap_or(exe)))
}

#[cfg(windows)]
pub fn command(exe: &str) -> io::Result<Command> {
    let root = std::env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?;
    let path = std::path::PathBuf::from(root).join("System32").join(exe);
    let mut command = Command::new(path);
    command.creation_flags(0x08000000);
    Ok(command)
}

pub fn run(exe: &str, args: &[&str]) -> Option<String> {
    let r = command(exe).ok()?.args(args).output().ok()?;
    r.status
        .success()
        .then(|| String::from_utf8_lossy(&r.stdout).into_owned())
}

/// Asks a service over HTTPS, for a megabyte and ten seconds at most. `more` are further
/// arguments for curl.
pub fn fetch(agent: &str, more: &[&str], url: &str) -> Option<String> {
    let mut args = vec!["-q", "-sS", "--proto", "=https", "--max-time", "10"];
    args.extend(["--max-filesize", "1048576", "--globoff", "-A", agent]);
    args.extend(more);
    args.extend(["--", url]);
    run("curl.exe", &args)
}
