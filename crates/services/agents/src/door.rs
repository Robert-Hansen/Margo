//! Where the commands of the agents knock: a socket in a folder that only this person can open.
//! Others on the same computer can neither talk to it nor take its place while Margo is closed.
use super::*;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::{
    fs,
    io::{self, Read, Write},
    net::Shutdown,
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};
#[cfg(windows)]
use uds_windows::{UnixListener, UnixStream};

/// More at once would not be agents.
const GUESTS: usize = 64;
const HEAD: usize = 16 * 1024;
/// What a tool found comes along, and can be long.
const BODY: usize = 32 * 1024 * 1024;
/// How long a request for permission may wait. Then the terminal asks.
const PATIENCE: Duration = Duration::from_secs(590);

/// Listens until it is dropped.
pub struct Door {
    open: Arc<AtomicBool>,
    path: PathBuf,
}

/// Why nobody can knock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shut {
    /// Another Margo listens there.
    Taken,
    /// The folder cannot be written, or its path is too long for a socket.
    Failed,
}

impl Shut {
    pub fn why(e: &io::Error) -> Self {
        if e.kind() == io::ErrorKind::AddrInUse {
            Self::Taken
        } else {
            Self::Failed
        }
    }
}

/// Makes the folder, for this person only.
fn folder(path: &Path) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(folder)?;
    // On Windows everything in the home folder is like that already.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?
    }
    Ok(())
}

impl Door {
    pub fn open(path: PathBuf, agents: Shared) -> io::Result<Self> {
        folder(&path)?;
        // Another Margo may be there already. After a crash only the file is left.
        if UnixStream::connect(&path).is_ok() {
            return Err(io::ErrorKind::AddrInUse.into());
        }
        let _ = fs::remove_file(&path);
        let listener = UnixListener::bind(&path)?;
        let open = Arc::new(AtomicBool::new(true));
        let still = open.clone();
        std::thread::spawn(move || {
            let guests = Arc::new(AtomicUsize::new(0));
            for guest in listener.incoming() {
                if !still.load(Ordering::Relaxed) {
                    return;
                }
                let Ok(guest) = guest else {
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                };
                if guests.load(Ordering::Relaxed) >= GUESTS {
                    continue;
                }
                guests.fetch_add(1, Ordering::Relaxed);
                let (agents, still) = (agents.clone(), still.clone());
                let guests = guests.clone();
                std::thread::spawn(move || {
                    // Who hangs up too early misses nothing.
                    let _ = serve(guest, &agents, &still);
                    guests.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        Ok(Self { open, path })
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        self.open.store(false, Ordering::Relaxed);
        // Wakes the thread that waits for the next guest.
        let _ = UnixStream::connect(&self.path);
        let _ = fs::remove_file(&self.path);
    }
}

/// The path and what was sent.
fn read(guest: &mut UnixStream) -> io::Result<Option<(String, Vec<u8>)>> {
    guest.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut bytes = Vec::new();
    let mut part = [0; 4096];
    let end = loop {
        if let Some(at) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        let count = guest.read(&mut part)?;
        if count == 0 || bytes.len() > HEAD {
            return Ok(None);
        }
        bytes.extend(&part[..count])
    };
    let head = String::from_utf8_lossy(&bytes[..end]).into_owned();
    let mut lines = head.lines();
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, path) = (first.next(), first.next().unwrap_or_default().to_owned());
    let headers: HashMap<String, &str> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(name, value)| (name.to_lowercase(), value.trim()))
        .collect();
    if method != Some("POST") {
        return Ok(None);
    }
    let length = headers.get("content-length").and_then(|n| n.parse().ok());
    let Some(length) = length.filter(|n: &usize| *n <= BODY) else {
        return Ok(None);
    };
    // Curl asks first before it sends much.
    if headers.contains_key("expect") {
        guest.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?
    }
    let mut body = bytes.split_off(end + 4);
    let rest = length.saturating_sub(body.len()) as u64;
    guest.take(rest).read_to_end(&mut body)?;
    Ok((body.len() == length).then_some((path, body)))
}

/// Answers and waits until the other side is done. Closing with something unread would take the
/// answer away again.
fn reply(guest: &mut UnixStream, status: &str, body: &str) -> io::Result<()> {
    let length = body.len();
    let all = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    );
    guest.write_all(all.as_bytes())?;
    guest.shutdown(Shutdown::Write)?;
    io::copy(&mut guest.take(BODY as u64), &mut io::sink())?;
    Ok(())
}

fn serve(mut guest: UnixStream, agents: &Shared, open: &AtomicBool) -> io::Result<()> {
    let Some((path, body)) = read(&mut guest)? else {
        return reply(&mut guest, "400 Bad Request", "");
    };
    let Ok(v) = serde_json::from_slice::<Value>(&body) else {
        return reply(&mut guest, "400 Bad Request", "");
    };
    let tool = match path.as_str() {
        "/limits" => {
            agents.lock().unwrap().hear_limits(&v);
            return reply(&mut guest, "200 OK", "");
        }
        "/claude" => Tool::Claude,
        "/codex" => Tool::Codex,
        _ => return reply(&mut guest, "404 Not Found", ""),
    };
    let asked = agents.lock().unwrap().hear(tool, &v);
    let Some((id, wait)) = asked else {
        return reply(&mut guest, "200 OK", "");
    };
    let answer = until(&mut guest, &wait, open);
    agents.lock().unwrap().leave(id);
    // Without a decision the terminal goes on asking.
    let body = answer.map(decision).unwrap_or_default();
    reply(&mut guest, "200 OK", &body)
}

/// Waits for the answer, or until the agent hangs up because somebody was faster.
fn until(guest: &mut UnixStream, wait: &mpsc::Receiver<bool>, open: &AtomicBool) -> Option<bool> {
    let start = Instant::now();
    while start.elapsed() < PATIENCE && open.load(Ordering::Relaxed) {
        match wait.recv_timeout(Duration::from_millis(300)) {
            Ok(yes) => return Some(yes),
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
            Err(mpsc::RecvTimeoutError::Timeout) if gone(guest) => return None,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
    None
}

/// Whether nobody listens any more. Who waits for an answer says nothing, so there is only an
/// end to read.
fn gone(guest: &mut UnixStream) -> bool {
    let look = guest
        .set_nonblocking(true)
        .and_then(|()| guest.read(&mut [0]));
    let back = guest.set_nonblocking(false);
    let waits = matches!(&look, Err(e) if e.kind() == io::ErrorKind::WouldBlock);
    back.is_err() || !waits && !matches!(look, Ok(1..))
}

fn decision(yes: bool) -> String {
    let mut decision = serde_json::json!({"behavior": if yes { "allow" } else { "deny" }});
    if !yes {
        // The agent reads this, not a person.
        decision["message"] = "The user denied this on their touch display.".into()
    }
    let output = serde_json::json!({"hookEventName": "PermissionRequest", "decision": decision});
    serde_json::json!({ "hookSpecificOutput": output }).to_string()
}
