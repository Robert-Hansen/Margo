//! The queue and position of the last session. The file belongs to one account and
//! is never offered to another.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

const FILE: &str = "deck-online-session.json";
const EVERY: Duration = Duration::from_secs(5);

pub struct Resume {
    file: PathBuf,
    owner: String,
    entry: Value,
    dirty: bool,
    saved: Instant,
}

impl Resume {
    pub fn new() -> Self {
        Self::at(FILE.into())
    }

    pub fn at(file: PathBuf) -> Self {
        Self {
            file,
            owner: String::new(),
            entry: Value::Null,
            dirty: false,
            saved: Instant::now(),
        }
    }

    /// Load what `owner` left behind, as the event Margo restores from.
    pub fn open(&mut self, owner: &str) -> Option<Value> {
        self.owner = owner.into();
        if !self.entry.is_null() {
            // Something is already queued. Signing in moves it to the account.
            self.dirty = true;
            return None;
        }
        let saved: Value = serde_json::from_slice(&fs::read(&self.file).ok()?).ok()?;
        let entry = saved["entry"].clone();
        let index = usize::try_from(entry["index"].as_u64()?).ok()?;
        entry["queue"].as_array()?.get(index)?;
        if saved["owner"] != owner {
            return None;
        }
        self.entry = entry.clone();
        let mut event = entry;
        event["resume"] = event["queue"].take();
        event.as_object_mut()?.remove("op");
        Some(event)
    }

    pub fn remember(&mut self, m: Value) {
        self.entry = m;
        self.dirty = true;
        self.save();
    }

    pub fn position(&mut self, ms: u64) {
        let Some(song) = self.entry.as_object_mut() else {
            return;
        };
        let now = json!(ms);
        self.dirty |= song.insert("ms".into(), now.clone()) != Some(now);
        if self.dirty && self.saved.elapsed() >= EVERY {
            self.save();
        }
    }

    pub fn volume(&mut self, level: f64) {
        if !self.entry.is_null() {
            self.entry["muted"] = json!(level <= 0.);
            if level > 0. {
                self.entry["volume"] = json!(level.min(1.));
            }
            self.dirty = true;
        }
    }

    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.saved = Instant::now();
        let data = json!({"owner":self.owner,"entry":self.entry}).to_string();
        let part = self.file.with_extension("tmp");
        if fs::write(&part, data)
            .and_then(|()| fs::rename(&part, &self.file))
            .is_ok()
        {
            self.dirty = false;
        }
    }

    pub fn forget(&mut self) {
        self.entry = Value::Null;
        self.dirty = false;
        self.owner = "guest".into();
        let _ = fs::remove_file(&self.file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owner_gets_the_queue_back() {
        let file = std::env::temp_dir().join(format!("deck-resume-{}.json", std::process::id()));
        let mut r = Resume::at(file.clone());
        assert!(r.open("one").is_none());
        r.remember(json!({"op":"remember","queue":[{"id":"a"}],"index":0,"ms":5}));
        r.position(900);
        r.volume(0.);
        r.save();
        assert!(Resume::at(file.clone()).open("two").is_none());
        let mut again = Resume::at(file.clone());
        let event = again.open("one").unwrap();
        assert_eq!((&event["ms"], &event["muted"]), (&json!(900), &json!(true)));
        assert_eq!(event["resume"][0]["id"], "a");
        assert!(event.get("op").is_none());
        again.forget();
        assert!(!file.exists());
    }
}
