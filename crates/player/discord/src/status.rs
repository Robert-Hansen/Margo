//! Discord activity over its local connection. Discord shows it under a registered
//! application, whose ID the app sends with each presence message.
use crate::pipe::{CLOSE, FRAME, HELLO, PING, PONG, packet, places};
use margo_player_engine::{t, tries::Tries};
use serde_json::{Value, json};
use std::{
    io::{self, Read, Write},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Discord accepts five updates in twenty seconds.
const SPACING: Duration = Duration::from_secs(4);

const BADGE: &str = "app_icon";

trait Pipe: Read + Write + Send {}
impl<T: Read + Write + Send> Pipe for T {}

#[cfg(windows)]
fn open() -> Option<Box<dyn Pipe>> {
    places().find_map(|path| {
        let pipe = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .ok()?;
        Some(Box::new(pipe) as Box<dyn Pipe>)
    })
}

#[cfg(unix)]
fn open() -> Option<Box<dyn Pipe>> {
    places().find_map(|path| {
        let socket = std::os::unix::net::UnixStream::connect(path).ok()?;
        socket.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        Some(Box::new(socket) as Box<dyn Pipe>)
    })
}

fn send(pipe: &mut (impl Write + ?Sized), code: u32, body: &[u8]) -> io::Result<()> {
    pipe.write_all(&packet(code, body))
}

/// Sends one message and waits for its answer. The error kind is `InvalidInput` when
/// Discord hangs up because it does not know the application.
fn exchange(pipe: &mut (impl Read + Write + ?Sized), code: u32, body: &Value) -> io::Result<Value> {
    send(pipe, code, body.to_string().as_bytes())?;
    loop {
        let mut head = [0; 8];
        pipe.read_exact(&mut head)?;
        let kind = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
        let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        if size > 65536 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut reply = vec![0; size];
        pipe.read_exact(&mut reply)?;
        match kind {
            FRAME => return Ok(serde_json::from_slice(&reply)?),
            PING => send(pipe, PONG, &reply)?,
            CLOSE => {
                let reason: Value = serde_json::from_slice(&reply).unwrap_or_default();
                return Err(if reason["code"] == 4000 {
                    io::ErrorKind::InvalidInput.into()
                } else {
                    io::ErrorKind::ConnectionAborted.into()
                });
            }
            _ => return Err(io::ErrorKind::InvalidData.into()),
        }
    }
}

/// The address of an application's own icon, if it has one.
fn icon(app: &str) -> Option<String> {
    let info: Value = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .ok()?
        .get(format!(
            "https://discord.com/api/v10/applications/{app}/rpc"
        ))
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .ok()?;
    let hash = info["icon"].as_str()?;
    Some(format!(
        "https://cdn.discordapp.com/app-icons/{app}/{hash}.png"
    ))
}

/// Discord refuses text shorter than 2 or longer than 128 characters.
fn fit(s: &str) -> Option<String> {
    let s: String = s.trim().chars().take(128).collect();
    match s.chars().count() {
        0 => None,
        1 => Some(format!("{s}\u{200b}")),
        _ => Some(s),
    }
}

/// The activity for a presence message, or nothing when it should be hidden.
fn activity(m: &Value, now: i64) -> Option<Value> {
    let prefs = m.get("prefs")?;
    let paused = m["paused"] == true;
    if prefs["enabled"] != true || paused && prefs["when_paused"] != true {
        return None;
    }
    let mut out = json!({"type":2});
    if let Some(name) = prefs["app_name"].as_str().and_then(fit) {
        out["name"] = json!(name);
    }
    let track = &m["track"];
    let field = |key: &str| track[key].as_str().filter(|s| !s.is_empty());
    let Some(id) = field("id") else {
        return Some(out);
    };
    let page = |id: &str| format!("https://music.youtube.com/browse/{id}");
    let link = |kind: &str| match kind {
        "song" | "title" => Some(format!("https://music.youtube.com/watch?v={id}")),
        "artist" => field("artist_id").map(page),
        "album" => field("album_id").map(page),
        _ => None,
    };
    let line = |n: usize| {
        let kind = prefs["lines"][n].as_str().unwrap_or("nothing");
        let key = if kind == "album" { "album_title" } else { kind };
        (field(key).and_then(fit), link(kind))
    };
    for (n, key) in ["details", "state"].into_iter().enumerate() {
        let (text, url) = line(n);
        if let Some(text) = text {
            out[key] = json!(text);
            if prefs["links"][n] == true
                && let Some(url) = url
            {
                out[format!("{key}_url")] = json!(url);
            }
        }
    }
    out["status_display_type"] = json!(match prefs["status"].as_str() {
        Some("line1" | "both") if out.get("details").is_some() => 2,
        Some("line2") if out.get("state").is_some() => 1,
        _ => 0,
    });
    if prefs["art"] == true
        && let Some(url) = field("art").filter(|u| u.starts_with("https://") && u.len() <= 256)
    {
        out["assets"] = json!({"large_image":url});
        if let Some(text) = line(2).0 {
            out["assets"]["large_text"] = json!(text);
        }
        if prefs["badge"] == "app_icon" {
            // Replaced by the icon's address before sending.
            out["assets"]["small_image"] = json!(BADGE);
        }
        if prefs["art_link"] == true {
            out["assets"]["large_url"] = json!(link("album").or_else(|| link("song")));
        }
    }
    if prefs["progress"] == true && !paused {
        let start = now - m["ms"].as_i64().unwrap_or(0);
        out["timestamps"] = json!({"start":start});
        if let Some(len) = track["len"].as_i64().filter(|n| *n > 0) {
            out["timestamps"]["end"] = json!(start + len * 1000);
        }
    }
    if prefs["show_buttons"] == true {
        let buttons: Vec<_> = prefs["buttons"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|b| {
                let kind = b.as_str()?;
                let label = match kind {
                    "song" => t!("player-play-on-youtube"),
                    "artist" => t!("player-view-artist"),
                    "album" => t!("player-view-album"),
                    _ => return None,
                };
                Some(json!({"label":label,"url":link(kind)?}))
            })
            .collect();
        if !buttons.is_empty() {
            out["buttons"] = json!(buttons);
        }
    }
    Some(out)
}

/// An application ID and the activity to show for it, or none to clear it.
type Update = (String, Option<Value>);

pub struct Discord(Option<Sender<Update>>);

impl Discord {
    pub fn new() -> Self {
        Self(None)
    }

    pub fn update(&mut self, m: &Value) {
        let app = m["app"].as_str().unwrap_or_default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64);
        let next = activity(m, now).filter(|_| !app.is_empty());
        if self.0.is_none() {
            if next.is_none() {
                return;
            }
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                run(&rx, Tries::default(), SPACING, open, |link| {
                    let _ = margo_player_engine::emit(json!({"discord":link}));
                })
            });
            self.0 = Some(tx);
        }
        if let Some(tx) = &self.0 {
            let _ = tx.send((app.into(), next));
        }
    }
}

/// When to try again. After too many failures only the next song tries once more.
fn missed(
    tries: &mut Tries,
    pending: &mut Option<Update>,
    spacing: Duration,
    tell: &mut impl FnMut(&'static str),
) -> Instant {
    let wait = tries.failed();
    if wait.is_none() {
        *pending = None
    }
    tell(if wait.is_some() { "closed" } else { "stopped" });
    Instant::now() + wait.unwrap_or(spacing)
}

/// Keeps Discord showing the newest update. `tell` hears how the connection is doing.
fn run(
    rx: &Receiver<Update>,
    mut tries: Tries,
    spacing: Duration,
    open: impl Fn() -> Option<Box<dyn Pipe>>,
    mut tell: impl FnMut(&'static str),
) {
    let mut pipe: Option<Box<dyn Pipe>> = None;
    let mut joined = String::new();
    let mut badge: Option<(String, Option<String>)> = None;
    let mut pending: Option<Update> = None;
    let mut next = Instant::now();
    let mut count = 0u64;
    loop {
        let wait = if pending.is_some() {
            next.saturating_duration_since(Instant::now())
        } else {
            Duration::from_secs(3600)
        };
        match rx.recv_timeout(wait) {
            Ok(v) => {
                // A corrected ID should not wait for the retry of the previous one.
                if v.1.is_some() && v.0 != joined {
                    pipe = None;
                    tries.reset();
                    next = Instant::now();
                }
                pending = Some(v);
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        let Some((app, wanted)) = &mut pending else {
            continue;
        };
        if pipe.is_none() {
            if wanted.is_none() {
                pending = None;
                continue;
            }
            joined.clone_from(app);
            let Some(mut fresh) = open() else {
                next = missed(&mut tries, &mut pending, spacing, &mut tell);
                continue;
            };
            match exchange(&mut *fresh, HELLO, &json!({"v":1,"client_id":app})) {
                Ok(_) => pipe = Some(fresh),
                Err(e) if e.kind() == io::ErrorKind::InvalidInput => {
                    tell("unknown");
                    pending = None;
                    continue;
                }
                Err(_) => {
                    next = missed(&mut tries, &mut pending, spacing, &mut tell);
                    continue;
                }
            }
        }
        if let Some(assets) = wanted.as_mut().and_then(|w| w["assets"].as_object_mut())
            && assets.get("small_image").is_some_and(|v| v == BADGE)
        {
            if badge.as_ref().is_none_or(|(id, _)| id != app) {
                badge = Some((app.clone(), icon(app)));
            }
            match badge.as_ref().and_then(|(_, url)| url.as_ref()) {
                Some(url) => assets.insert("small_image".into(), json!(url)),
                None => assets.remove("small_image"),
            };
        }
        let Some(p) = &mut pipe else { continue };
        count += 1;
        let request = json!({"cmd":"SET_ACTIVITY","nonce":count.to_string(),
            "args":{"pid":std::process::id(),"activity":wanted}});
        if let Ok(reply) = exchange(&mut **p, FRAME, &request) {
            tell(if reply["evt"] == "ERROR" {
                "refused"
            } else {
                "connected"
            });
            pending = None;
            tries.reset();
            next = Instant::now() + spacing
        } else {
            // Discord may have restarted, so connect again soon.
            pipe = None;
            next = missed(&mut tries, &mut pending, spacing, &mut tell)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message() -> Value {
        json!({"op":"presence","paused":false,"ms":5000,
            "track":{"id":"abcdefghijk","title":"X","artist":"Band","artist_id":"UC1","album_title":"LP",
                "album_id":"MPREb_1","art":"https://lh3.googleusercontent.com/a","len":60},
            "prefs":{"enabled":true,"when_paused":false,"app_name":"Deck","status":"line1",
                "lines":["title","artist","album"],"art":true,"badge":"nothing","progress":true,
                "links":[true,false],"art_link":false,"show_buttons":true,"buttons":["song","none"]}})
    }

    #[test]
    fn full_card() {
        let a = activity(&message(), 100_000).unwrap();
        assert_eq!(a["details"], "X\u{200b}");
        assert_eq!(a["state"], "Band");
        assert!(a.get("details_url").is_some() && a.get("state_url").is_none());
        assert_eq!(a["timestamps"], json!({"start":95_000,"end":155_000}));
        assert_eq!(a["assets"]["large_text"], "LP");
        assert_eq!(a["buttons"].as_array().unwrap().len(), 1);
        assert_eq!(
            (&a["name"], &a["status_display_type"]),
            (&json!("Deck"), &json!(2))
        );
    }

    #[test]
    fn privacy_choices() {
        let mut m = message();
        m["paused"] = json!(true);
        assert!(activity(&m, 0).is_none());
        assert!(activity(&json!({"op":"presence"}), 0).is_none());
        let mut m = message();
        m.as_object_mut().unwrap().remove("track");
        assert_eq!(activity(&m, 0).unwrap(), json!({"type":2,"name":"Deck"}));
    }

    #[test]
    fn packets() {
        struct Fake(Vec<u8>, io::Cursor<Vec<u8>>);

        impl Read for Fake {
            fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
                self.1.read(b)
            }
        }

        impl Write for Fake {
            fn write(&mut self, b: &[u8]) -> io::Result<usize> {
                self.0.write(b)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let fake = |b: &[u8]| Fake(vec![], io::Cursor::new(b.to_vec()));
        let mut f = fake(b"\x01\0\0\0\x02\0\0\0{}");
        assert_eq!(exchange(&mut f, 0, &json!({"v":1})).unwrap(), json!({}));
        assert_eq!(f.0, b"\0\0\0\0\x07\0\0\0{\"v\":1}");
        assert!(exchange(&mut f, 0, &json!({})).is_err());
        let mut f = fake(b"\x03\0\0\0\x01\0\0\x007\x01\0\0\0\x02\0\0\0{}");
        exchange(&mut f, 1, &json!({})).unwrap();
        assert!(f.0.ends_with(b"\x04\0\0\0\x01\0\0\x007"), "no pong");
        let mut f = fake(b"\x02\0\0\0\x0d\0\0\0{\"code\":4000}");
        let e = exchange(&mut f, 0, &json!({})).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
    }

    /// Stands in for Discord. Knows one application and records what it is sent.
    #[derive(Default)]
    struct Stand {
        reply: io::Cursor<Vec<u8>>,
        log: std::sync::Arc<std::sync::Mutex<Vec<Value>>>,
    }

    impl Read for Stand {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.reply.read(b)
        }
    }

    impl Write for Stand {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            let v: Value = serde_json::from_slice(&b[8..])?;
            let known = v.get("client_id").is_none_or(|id| id == "2");
            self.log.lock().unwrap().push(v);
            let mut packet = Vec::new();
            if known {
                send(&mut packet, FRAME, b"{}")?;
            } else {
                send(&mut packet, CLOSE, b"{\"code\":4000}")?;
            }
            self.reply = io::Cursor::new(packet);
            Ok(b.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_corrected_id_connects_and_shares() {
        let log = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let seen = log.clone();
        let (tx, rx) = mpsc::channel();
        let (heard, links) = mpsc::channel();
        let worker = thread::spawn(move || {
            run(
                &rx,
                Tries::default(),
                SPACING,
                || {
                    Some(Box::new(Stand {
                        log: seen.clone(),
                        ..Default::default()
                    }))
                },
                |link| heard.send(link).unwrap(),
            )
        });
        let card = activity(&message(), 0);
        let wait = Duration::from_secs(3);
        tx.send(("1".into(), card.clone())).unwrap();
        assert_eq!(links.recv_timeout(wait).unwrap(), "unknown");
        tx.send(("2".into(), card.clone())).unwrap();
        assert_eq!(links.recv_timeout(wait).unwrap(), "connected");
        drop(tx);
        worker.join().unwrap();
        let log = log.lock().unwrap();
        assert_eq!(log.len(), 3);
        assert_eq!(log[2]["cmd"], "SET_ACTIVITY");
        assert_eq!(Some(&log[2]["args"]["activity"]), card.as_ref());
    }

    #[test]
    fn it_gives_up_and_a_new_song_tries_once() {
        const QUICK: [Duration; 2] = [Duration::from_millis(1); 2];
        let (tx, rx) = mpsc::channel();
        let (heard, links) = mpsc::channel();
        let worker = thread::spawn(move || {
            run(
                &rx,
                Tries::new(&QUICK),
                Duration::from_millis(100),
                || None,
                |link| heard.send(link).unwrap(),
            )
        });
        let card = activity(&message(), 0);
        tx.send(("1".into(), card.clone())).unwrap();
        let wait = Duration::from_secs(8);
        for link in ["closed", "closed", "stopped"] {
            assert_eq!(links.recv_timeout(wait).unwrap(), link);
        }
        let quiet = Duration::from_millis(300);
        assert!(links.recv_timeout(quiet).is_err());
        tx.send(("1".into(), card)).unwrap();
        assert_eq!(links.recv_timeout(wait).unwrap(), "stopped");
        assert!(links.recv_timeout(quiet).is_err());
        drop(tx);
        worker.join().unwrap();
    }
}
