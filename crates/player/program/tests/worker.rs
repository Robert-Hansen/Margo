use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, channel},
    time::Duration,
};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("margo-player-{}-{name}", std::process::id()));
        fs::create_dir(&p).unwrap();
        let mut wav = b"RIFF".to_vec();
        let bytes = 48000u32;
        wav.extend((36 + bytes).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(8000u32.to_le_bytes());
        wav.extend(16000u32.to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(bytes.to_le_bytes());
        wav.resize(wav.len() + bytes as usize, 0);
        fs::write(p.join(ID), wav).unwrap();
        fs::write(
            p.join("Test - Quiet.lrc"),
            "[00:02.30]second\n[00:00.15]first",
        )
        .unwrap();
        Self(p)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const ID: &str = "Test - Quiet.wav";
struct App(Child, Receiver<Value>);

impl App {
    fn open(root: &Path) -> Self {
        let mut c = Command::new(env!("CARGO_BIN_EXE_margo-player"))
            .arg(root)
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = c.stdout.take().unwrap();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(serde_json::from_str(&line).unwrap()).is_err() {
                    break;
                }
            }
        });
        Self(c, rx)
    }

    fn send(&mut self, v: Value) {
        writeln!(self.0.stdin.as_mut().unwrap(), "{v}").unwrap()
    }

    fn until(&self, p: impl Fn(&Value) -> bool) -> Value {
        let start = std::time::Instant::now();
        loop {
            let v = self
                .1
                .recv_timeout(Duration::from_secs(8).saturating_sub(start.elapsed()))
                .unwrap();
            if p(&v) {
                return v;
            }
        }
    }

    fn close(mut self) {
        drop(self.0.stdin.take());
        assert!(self.0.wait().unwrap().success())
    }
}

/// Text that is not Unicode, on which reading the arguments panics with all of it.
fn broken_text(text: &str) -> std::ffi::OsString {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;

        let wide: Vec<_> = text.encode_utf16().chain([0xD800]).collect();
        std::ffi::OsString::from_wide(&wide)
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;

        std::ffi::OsString::from_vec([text.as_bytes(), b"\xFF"].concat())
    }
}

#[test]
fn a_panic_tells_its_place_and_no_title() {
    let ended = Command::new(env!("CARGO_BIN_EXE_margo-player"))
        .arg("--discord")
        .arg(broken_text("Blue Monday"))
        .output()
        .unwrap();
    assert_eq!(ended.status.code(), Some(101));
    let said = String::from_utf8_lossy(&ended.stderr);
    assert!(
        said.starts_with("Panic at ") && said.contains(".rs:"),
        "{said}"
    );
    assert!(!said.contains("Monday"), "{said}");
    assert_eq!(said.lines().count(), 1, "{said}");
}

#[test]
fn catalog_lyrics_restore_and_invalid_tracks() {
    let dir = Fixture::new("catalog");
    let mut app = App::open(&dir.0);
    app.send(json!({"op":"search","request":6,"q":"qui TEST"}));
    let page = app.until(|v| v["request"] == 6);
    fs::copy(dir.0.join(ID), dir.0.join("Added.wav")).unwrap();
    app.send(json!({"op":"home","request":7}));
    assert_eq!(
        app.until(|v| v["request"] == 7)["rows"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(page["rows"][0]["title"], "Quiet");
    app.send(json!({"op":"lyrics","id":ID,"token":7,"g":3}));
    let lyrics = app.until(|v| v["token"] == 7);
    assert_eq!(lyrics["timed"], json!([[150, "first"], [2300, "second"]]));
    app.send(json!({"op":"play","id":"../other.wav","g":8}));
    assert_eq!(app.until(|v| v["g"] == 8)["state"], "failed");
    app.send(json!({"op":"remember","index":0,"queue":page["rows"],"ms":890}));
    app.close();
    let app = App::open(&dir.0);
    let restored = app.until(|v| v.get("resume").is_some());
    assert_eq!(restored["ms"], 890);
    assert_eq!(restored["resume"][0]["id"], ID);
    app.close()
}

#[test]
#[ignore = "uses the system audio device with a silent PCM fixture"]
fn silent_device() {
    let dir = Fixture::new("play");
    let mut app = App::open(&dir.0);
    app.send(json!({"op":"volume","value":0}));
    app.send(json!({"op":"play","id":ID,"g":15,"at":250}));
    let start = app.until(|v| v["g"] == 15);
    assert_eq!(start["state"], "playing");
    assert_eq!(start["duration"], 3);
    app.until(|v| v["ms"].as_u64().unwrap_or(0) > 320);
    app.send(json!({"op":"pause"}));
    app.until(|v| v["playing"] == false);
    app.send(json!({"op":"seek","at":1500}));
    app.until(|v| v["playing"] == false && v["ms"].as_u64().unwrap_or(0) >= 1490);
    app.send(json!({"op":"volume","value":0.2}));
    app.send(json!({"op":"resume"}));
    app.until(|v| v["playing"] == true);
    app.until(|v| v["state"] == "end");
    app.close()
}
