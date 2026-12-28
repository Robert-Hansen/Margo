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

/// Runs curl, and says what the service answered instead: a code such as 404, or 0 when nothing
/// came back.
pub fn answer(args: &[&str]) -> Result<String, u16> {
    // The code stands behind the answer, also when `-f` leaves the answer out.
    let mut all = vec!["-q", "-w", "%{http_code}"];
    all.extend(args);
    let reply = command("curl.exe").and_then(|mut c| c.args(all).output());
    let reply = reply.map_err(|_| 0_u16)?;
    split(reply.status.success(), &reply.stdout)
}

fn split(good: bool, said: &[u8]) -> Result<String, u16> {
    let (body, code) = said.split_at(said.len().saturating_sub(3));
    let code = std::str::from_utf8(code).ok().and_then(|c| c.parse().ok());
    match code {
        Some(200..=299) if good => Ok(String::from_utf8_lossy(body).into_owned()),
        // It began well, and then broke off.
        Some(200..=299) | None => Err(0),
        Some(code) => Err(code),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_stands_behind_the_answer() {
        assert_eq!(split(true, b"{\"a\":1}200"), Ok("{\"a\":1}".into()));
        assert_eq!(split(true, b"204"), Ok(String::new()));
        assert_eq!(split(false, b"404"), Err(404));
        assert_eq!(split(false, b"000"), Err(0));
        // The time was up in the middle of it.
        assert_eq!(split(false, b"{\"a\"200"), Err(0));
        assert_eq!(split(false, b""), Err(0));
    }
}
