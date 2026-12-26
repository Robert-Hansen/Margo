use super::*;
use std::sync::mpsc::{Receiver, Sender};

impl Setup {
    pub fn data(&self) -> serde_json::Value {
        serde_json::json!([self.keys, self.block])
    }

    pub fn restore(&mut self, v: serde_json::Value) {
        if let Ok((keys, block)) = serde_json::from_value::<([Chord; 3], bool)>(v)
            && keys.iter().all(|&key| fits(key))
        {
            self.keys = keys;
            self.block = block;
            if let Some(send) = &self.send {
                let _ = send.send(keys.into_iter().chain(self.extra.iter().copied()).collect());
            }
            if !cfg!(any(test, feature = "testing")) {
                let _ = profiles::write(0, "shortcuts.json", self.data().to_string().as_bytes());
            }
        }
    }
}

pub type Chord = (u32, u32);

/// Whether something can be a shortcut on the whole system. Without a key it is none.
pub fn fits((mods, key): Chord) -> bool {
    !commands::reserved((mods, key))
        && mods <= 7
        && (key == 0 || mods & 3 != 0 && matches!(key,37..=40|48..=57|65..=90))
}

pub enum Notice {
    Action(usize),
    Conflict(usize),
}

#[derive(Default)]
pub struct Setup {
    pub startup: startup::Startup,
    pub pending_output: Option<output::Preference>,
    pub keys: [Chord; 3],
    pub block: bool,
    pub send: Option<Sender<Vec<Chord>>>,
    pub extra: Vec<Chord>,
    pub events: Option<Receiver<Notice>>,
    pub utility: bool,
    pub last: Option<(i32, i32)>,
}
