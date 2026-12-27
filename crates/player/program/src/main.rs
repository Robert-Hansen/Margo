use margo_player_engine::{
    audio::{self, Player},
    catalog::{self, Catalog},
    emit, follow_language,
};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead},
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const SESSION: &str = "deck-audio-session.json";

fn restore(catalog: &Catalog) -> Option<Value> {
    let saved: Value = serde_json::from_slice(&fs::read(SESSION).ok()?).ok()?;
    if saved["root"].as_str()? != catalog.root.to_str()? {
        return None;
    }
    let mut snapshot = saved["snapshot"].clone();
    let queue = snapshot["queue"].as_array()?;
    if queue.get(snapshot["index"].as_u64()? as usize).is_none()
        || queue.iter().any(|t| {
            t["id"]
                .as_str()
                .and_then(|id| catalog.resolve(id))
                .is_none()
        })
    {
        return None;
    }
    snapshot["resume"] = snapshot["queue"].take();
    Some(snapshot)
}

struct Worker {
    catalog: Catalog,
    player: Player,
    generation: u64,
    playing: String,
    snapshot: Value,
    last_save: Instant,
}

impl Worker {
    fn save(&mut self) {
        if self.snapshot.is_null() {
            return;
        }
        self.last_save = Instant::now();
        let data = json!({"root":self.catalog.root,"snapshot":self.snapshot});
        let tmp = format!("{SESSION}.tmp");
        if let Err(e) = fs::write(&tmp, data.to_string()).and_then(|_| fs::rename(tmp, SESSION)) {
            eprintln!("Cannot save audio session: {e}");
        }
    }

    fn progress(&mut self) -> io::Result<()> {
        let Some(s) = self.player.current() else {
            return Ok(());
        };
        let ended = s.empty();
        let ms = if ended { 0 } else { self.player.position() };
        if !self.snapshot.is_null() {
            self.snapshot["ms"] = json!(ms)
        }
        if ended {
            self.player.stop();
            self.save();
            return emit(json!({"g":self.generation,"state":"end"}));
        }
        let playing = !s.is_paused();
        if playing && self.last_save.elapsed() >= Duration::from_secs(5) {
            self.save()
        }
        if let Some(bands) = self.player.bands() {
            emit(json!({"g":self.generation,"spectrum":bands}))?;
        }
        emit(json!({"g":self.generation,"ms":ms,"playing":playing}))
    }

    /// Play the current file from `at`, paused if it was.
    fn reopen(&mut self, at: u64) {
        let paused = self.player.current().is_some_and(|s| s.is_paused());
        let path = self.catalog.resolve(&self.playing);
        if let Some(Err(e)) = path.map(|path| self.player.start(path, at)) {
            eprintln!("Cannot continue: {e}")
        }
        if paused && let Some(s) = self.player.current() {
            s.pause()
        }
    }

    fn handle(&mut self, m: Value) -> io::Result<()> {
        let op = m["op"].as_str().unwrap_or_default();
        let id = m["id"].as_str().unwrap_or_default();
        match op {
            "home" | "search" => {
                if op == "home" {
                    self.catalog = Catalog::open(&self.catalog.root)?;
                }
                let q = if op == "search" {
                    m["q"].as_str().unwrap_or_default()
                } else {
                    ""
                };
                emit(json!({"request":m["request"],"rows":self.catalog.search(q)}))?;
            }
            "play" => {
                self.generation = m["g"].as_u64().unwrap_or_default();
                self.player.stop();
                self.snapshot = Value::Null;
                self.playing = id.into();
                let at = m["at"].as_u64().unwrap_or_default();
                let result = self
                    .catalog
                    .resolve(id)
                    .and_then(|path| self.player.start(path, at).ok());
                if let Some(duration) = result {
                    emit(json!({"g":self.generation,"state":"playing","duration":duration}))?;
                } else {
                    emit(json!({"g":self.generation,"state":"failed"}))?
                }
            }
            "preferences" => self.player.controls.preferences(&m),
            "duck" => self.player.duck(m["value"].as_f64().unwrap_or(1.) as f32),
            "output" => {
                let at = self.player.current().map(|_| self.player.position());
                self.player.disconnect();
                if let Some(at) = at {
                    self.reopen(at)
                }
            }
            "spectrum" => self.player.controls.set_spectrum(m["enabled"] == true),
            "remember" => {
                self.snapshot = m;
                self.save()
            }
            "volume" => {
                if let Some(v) = m["value"].as_f64() {
                    self.player.volume(v as f32);
                    if !self.snapshot.is_null() {
                        self.snapshot["muted"] = json!(v <= 0.);
                        if v > 0. {
                            self.snapshot["volume"] = json!(v.min(1.))
                        }
                    }
                }
            }
            "stop" => {
                self.progress()?;
                self.save();
                self.player.stop()
            }
            "pause" | "resume" | "seek" => {
                if let Some(s) = self.player.current() {
                    match op {
                        "pause" => s.pause(),
                        "resume" => s.play(),
                        _ => {
                            if let Some(at) = m["at"].as_u64() {
                                self.reopen(at)
                            }
                        }
                    }
                    self.progress()?;
                    self.save();
                } else if op == "seek" && !self.snapshot.is_null() {
                    self.snapshot["ms"] = m["at"].clone();
                    self.save()
                }
            }
            "lyrics" => {
                let text = self.catalog.lyrics(id);
                let lines = catalog::timed_lines(&text);
                let plain = if lines.is_empty() {
                    text
                } else {
                    lines
                        .iter()
                        .map(|(_, line)| line.as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                emit(json!({"g":m["g"],"token":m["token"],"lyrics":plain,"timed":lines}))?
            }
            _ => {}
        }
        Ok(())
    }
}

/// A panic tells only its place. Margo logs what this program says, and the message could have the
/// title of a song in it.
fn keep_titles_private() {
    std::panic::set_hook(Box::new(|panic| {
        let Some(at) = panic.location() else { return };
        // The end of the path says enough. All of it could name a person.
        let mut parts: Vec<_> = at.file().rsplit(['/', '\\']).take(3).collect();
        parts.reverse();
        let _ = std::io::Write::write_fmt(
            &mut std::io::stderr(),
            format_args!("Panic at {}:{}\n", parts.join("/"), at.line()),
        );
    }))
}

fn main() -> io::Result<()> {
    keep_titles_private();
    let folder = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::other("Choose a music folder"))?;
    if folder == "--online" {
        margo_player_youtube::run();
        return Ok(());
    }
    if folder == "--links" {
        margo_player_links::devices::run();
        return Ok(());
    }
    if folder == "--own" {
        margo_player_own::run();
        return Ok(());
    }
    if folder == "--discord" {
        margo_player_discord::call::run(&std::env::args().nth(2).unwrap_or_default());
        return Ok(());
    }
    let catalog = Catalog::open(Path::new(&folder))?;
    let mut snapshot = Value::Null;
    if let Some(mut loaded) = restore(&catalog) {
        emit(loaded.clone())?;
        loaded["queue"] = loaded["resume"].take();
        snapshot = loaded;
    }
    let mut worker = Worker {
        catalog,
        player: Player::new(),
        generation: 0,
        playing: String::new(),
        snapshot,
        last_save: Instant::now(),
    };
    let (tx, rx) = mpsc::sync_channel(64);
    let output = tx.clone();
    audio::watch(worker.player.lost.clone(), move || {
        output.send(json!({"op":"output"})).is_ok()
    });
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(msg) = serde_json::from_str::<Value>(&line) {
                follow_language(&msg);
                if tx.send(msg).is_err() {
                    break;
                }
            }
        }
        // The device watch keeps the channel open, so closing has to be said.
        let _ = tx.send(json!({"op":"exit"}));
    });
    let interval = Duration::from_millis(100);
    let mut tick = Instant::now() + interval;
    loop {
        let active = worker.player.current().is_some_and(|s| !s.is_paused());
        let wait = if active {
            tick.saturating_duration_since(Instant::now())
        } else {
            Duration::from_secs(60)
        };
        match rx.recv_timeout(wait) {
            Ok(m) if m["op"] == "exit" => break,
            Ok(m) => worker.handle(m)?,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if Instant::now() >= tick {
            if worker.player.current().is_some_and(|s| !s.is_paused()) {
                worker.progress()?
            }
            tick = Instant::now() + interval
        }
    }
    worker.save();
    Ok(())
}
