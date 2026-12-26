//! The Discord widget: who is in the call, who is talking, and buttons for the
//! microphone, the sound and favorite voice channels. The Discord app does the calling.
pub use margo_services_player::voice::*;

use super::*;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use ytm::{Engine, LAUNCHES};

pub const KIND: usize = kinds::DISCORD;
pub const FAVORITES: &str = "discord-favorites.json";
pub const SETTINGS: &str = "discord-settings.json";
/// How long a message stays on screen, and how many fit.
pub const MESSAGE: Duration = Duration::from_secs(7);
pub const MESSAGES: usize = 3;

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq, Debug)]
pub struct Channel {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub server: String,
}

#[derive(Clone, serde::Deserialize)]
pub struct Server {
    pub id: String,
    pub name: String,
}

#[derive(Clone, serde::Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub mute: bool,
    pub deaf: bool,
    /// How loud this person is for the user alone, from 0 to 200.
    #[serde(default = "normal")]
    pub volume: f32,
    /// Muted for the user alone.
    #[serde(default)]
    pub quiet: bool,
}

pub fn normal() -> f32 {
    100.
}

#[derive(Clone, serde::Deserialize)]
pub struct Call {
    #[serde(default)]
    pub id: String,
    pub name: Option<String>,
    pub server: Option<String>,
    pub people: Vec<Person>,
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Status {
    #[default]
    Starting,
    /// Discord is not running.
    Closed,
    /// Discord was not found for a while, so nobody looks for it now.
    Stopped,
    /// Discord needs the user's permission first.
    Connect,
    Asking,
    Ready,
    /// The engine is missing.
    Broken,
}

impl Status {
    /// How the settings window hears about it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Starting => "",
            Self::Closed => "closed",
            Self::Stopped => "stopped",
            Self::Connect => "connect",
            Self::Asking => "asking",
            Self::Ready => "ready",
            Self::Broken => "broken",
        }
    }
}

/// What the user chose for Discord.
#[derive(Clone, Copy, Default, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Options {
    /// Lower the music while someone talks.
    pub hush: bool,
    /// Show new messages for a moment.
    pub messages: bool,
}

pub struct Message {
    pub at: Instant,
    pub serial: u64,
    pub title: String,
    pub body: String,
    pub icon: Option<String>,
}

/// What a button elsewhere in the app can ask for.
#[derive(Clone, Copy)]
pub enum Order<'a> {
    Mute,
    Deafen,
    Leave,
    Join(&'a str),
}

#[derive(Default)]
pub struct State {
    pub engine: Option<Engine>,
    pub started: Option<Instant>,
    /// How often the engine was started without staying.
    pub launches: u8,
    pub status: Status,
    pub note: Option<(Instant, String)>,
    /// Follow Discord closely until then, because a button was pressed.
    pub busy: Option<Instant>,
    pub mute: bool,
    pub deaf: bool,
    pub call: Option<Call>,
    pub speaking: HashSet<String>,
    pub avatars: HashMap<String, rune::Pixels>,
    pub favorites: Vec<Channel>,
    pub loaded: bool,
    pub open: bool,
    pub servers: Vec<Server>,
    /// The server whose channels are shown. None shows the favorites.
    pub server: Option<String>,
    pub channels: Option<Vec<Channel>>,
    /// The page with settings is open instead of a list of channels.
    pub setup: bool,
    pub options: Options,
    /// Whether Discord allows reading messages.
    pub allowed: bool,
    pub me: Option<String>,
    /// The person whose volume is on screen, and the volume while it is dragged.
    pub person: Option<String>,
    pub adjust: Option<f32>,
    pub sent: Option<Instant>,
    /// When someone else last talked.
    pub heard: Option<Instant>,
    pub messages: Vec<Message>,
    pub serial: u64,
}

/// Channels the user marked with a heart, for buttons in folders.
pub fn favorites() -> Vec<(String, String)> {
    let all: Vec<Channel> = if preview() {
        Vec::new()
    } else {
        stored(FAVORITES)
    };
    all.into_iter().map(|c| (c.id, c.name)).collect()
}

pub fn stored<T: serde::de::DeserializeOwned + Default>(file: &str) -> T {
    profiles::json(0, file).unwrap_or_default()
}

impl State {
    /// Connect when a Discord widget is on a screen.
    pub fn prepare(&mut self) {
        if !self.loaded {
            self.loaded = true;
            if !preview() {
                self.favorites = stored(FAVORITES);
                self.options = stored(SETTINGS)
            }
        }
        let waiting = self
            .started
            .is_some_and(|at| at.elapsed() < Duration::from_secs(10));
        if self.engine.is_some() || waiting || self.launches == LAUNCHES || preview() {
            return;
        }
        self.launches += 1;
        self.started = Some(Instant::now());
        match Engine::launch("connections", ["--discord", ytm::DISCORD_APP]) {
            Ok(engine) => {
                self.engine = Some(engine);
                self.status = Status::Starting
            }
            Err(_) => self.status = Status::Broken,
        }
    }

    /// Says whether something changed.
    pub fn tick(&mut self) -> bool {
        let mut news = false;
        while let Some(v) = self.engine.as_ref().and_then(|e| e.events.try_recv().ok()) {
            self.receive(&v);
            news = true
        }
        if self
            .note
            .as_ref()
            .is_some_and(|(at, _)| at.elapsed() > Duration::from_secs(4))
        {
            self.note = None;
            news = true
        }
        let count = self.messages.len();
        self.messages.retain(|m| m.at.elapsed() < MESSAGE);
        if self.others_talk() {
            self.heard = Some(Instant::now())
        }
        news || self.messages.len() != count
    }

    /// Ask for permission, or look again for what was given up.
    pub fn connect(&mut self) {
        if matches!(self.status, Status::Stopped | Status::Broken) {
            self.status = Status::Starting;
            self.launches = 0
        }
        self.send(json!({"op":"connect"}))
    }

    pub fn in_call(&self) -> bool {
        self.call.is_some()
    }

    pub fn others_talk(&self) -> bool {
        self.call.is_some() && self.speaking.iter().any(|id| Some(id) != self.me.as_ref())
    }

    /// Whether music should step back. It stays low through short pauses.
    pub fn hushes(&self) -> bool {
        self.options.hush
            && self.call.is_some()
            && self
                .heard
                .is_some_and(|at| at.elapsed() < Duration::from_millis(1500))
    }

    pub fn set_options(&mut self, edit: impl Fn(&mut Options)) {
        edit(&mut self.options);
        if !preview()
            && profiles::write(0, SETTINGS, &serde_json::to_vec(&self.options).unwrap()).is_err()
        {
            self.note = Some((Instant::now(), t!("calls-settings-not-saved").into()))
        }
    }

    pub fn toggle_messages(&mut self) {
        self.set_options(|o| o.messages = !o.messages);
        self.messages.clear();
        self.send(json!({"op":"messages","on":self.options.messages}))
    }

    /// Carry out what a folder button or macro asks for.
    pub fn order(&mut self, order: Order) -> Result<(), &'static str> {
        if self.status != Status::Ready {
            return Err(match self.status {
                Status::Closed | Status::Stopped => t!("calls-discord-closed"),
                _ => t!("calls-connect-first"),
            });
        }
        match order {
            Order::Mute => self.toggle_mute(),
            Order::Deafen => self.toggle_deaf(),
            Order::Leave => self.send(json!({"op":"leave"})),
            Order::Join(id) => self.join(id),
        }
        Ok(())
    }

    pub fn chosen(&self) -> Option<&Person> {
        let people = &self.call.as_ref()?.people;
        people.iter().find(|p| Some(&p.id) == self.person.as_ref())
    }

    pub fn set_volume(&mut self, level: f32, done: bool) {
        // Easy to find the normal volume again.
        let level = if (level - 100.).abs() < 5. {
            100.
        } else {
            level.round()
        };
        let Some(id) = self.person.clone() else {
            return;
        };
        self.adjust = (!done).then_some(level);
        if done && let Some(p) = self.person_mut(&id) {
            p.volume = level
        }
        // Discord hears about a drag a few times a second.
        let due = self
            .sent
            .is_none_or(|at| at.elapsed() > Duration::from_millis(120));
        if done || due {
            self.sent = Some(Instant::now());
            self.send(json!({"op":"person","id":id,"volume":level as u32}))
        }
    }

    pub fn toggle_person(&mut self) {
        let Some(id) = self.person.clone() else {
            return;
        };
        if let Some(p) = self.person_mut(&id) {
            p.quiet = !p.quiet;
            let quiet = p.quiet;
            self.send(json!({"op":"person","id":id,"mute":quiet}))
        }
    }

    pub fn person_mut(&mut self, id: &str) -> Option<&mut Person> {
        let people = &mut self.call.as_mut()?.people;
        people.iter_mut().find(|p| p.id == id)
    }

    pub fn send(&mut self, v: Value) {
        self.busy = Some(Instant::now());
        if let Some(e) = &mut self.engine
            && writeln!(e.input, "{v}").is_err()
        {
            self.lost(Status::Broken)
        }
    }

    pub fn lost(&mut self, status: Status) {
        self.status = status;
        self.call = None;
        self.person = None;
        self.adjust = None;
        self.speaking.clear();
        if status == Status::Broken {
            self.engine = None
        }
    }

    pub fn receive(&mut self, v: &Value) {
        if v.is_null() {
            if ytm::stayed(self.started) {
                self.launches = 0
            }
            self.lost(Status::Broken);
            return;
        }
        if let Some(note) = v["note"].as_str() {
            self.note = Some((Instant::now(), note.into()))
        }
        match v["state"].as_str() {
            Some("ready") => {
                self.status = Status::Ready;
                if let Some(id) = v["me"].as_str() {
                    self.me = Some(id.into())
                }
                self.allowed = v["messages"] == true;
                if self.options.messages && !self.allowed {
                    self.set_options(|o| o.messages = false)
                } else if self.allowed && !self.options.messages {
                    self.send(json!({"op":"messages","on":false}))
                }
            }
            Some("connect") => self.lost(Status::Connect),
            Some("asking") => self.status = Status::Asking,
            Some("closed") => self.lost(Status::Closed),
            Some("stopped") => self.lost(Status::Stopped),
            _ => {}
        }
        if let (Some(mute), Some(deaf)) = (v["mute"].as_bool(), v["deaf"].as_bool()) {
            (self.mute, self.deaf) = (mute, deaf)
        }
        if let Some(call) = v.get("call") {
            let call: Option<Call> = serde_json::from_value(call.clone()).unwrap_or_default();
            if call.as_ref().map(|c| &c.id) != self.call.as_ref().map(|c| &c.id) {
                self.speaking.clear()
            }
            if let Some(call) = &call {
                self.speaking
                    .retain(|id| call.people.iter().any(|p| &p.id == id))
            }
            self.call = call;
            if self.chosen().is_none() {
                self.person = None;
                self.adjust = None
            }
        }
        if let Some(text) = v["message"]["title"]
            .as_str()
            .filter(|_| self.options.messages)
        {
            self.serial += 1;
            if self.messages.len() == MESSAGES {
                self.messages.remove(0);
            }
            self.messages.push(Message {
                at: Instant::now(),
                serial: self.serial,
                title: text.into(),
                body: v["message"]["body"].as_str().unwrap_or_default().into(),
                icon: v["message"]["icon"].as_str().map(str::to_owned),
            })
        }
        if let Some(id) = v["speaking"].as_str() {
            if v["on"] == true {
                self.speaking.insert(id.into());
            } else {
                self.speaking.remove(id);
            }
        }
        if let Some(name) = v["avatar"].as_str()
            && let Some(p) = ytm::decode_art(v, 128)
        {
            self.avatars.insert(name.into(), p);
        }
        if let Ok(all) = serde_json::from_value(v["servers"].clone()) {
            self.servers = all
        }
        if let Ok(mut all) = serde_json::from_value::<Vec<Channel>>(v["channels"].clone())
            && v["server"].as_str() == self.server.as_deref()
        {
            let server = self
                .servers
                .iter()
                .find(|s| Some(&s.id) == self.server.as_ref());
            for c in &mut all {
                c.server = server.map_or_default(|s| s.name.clone())
            }
            self.channels = Some(all)
        }
    }

    pub fn toggle_mute(&mut self) {
        // As in Discord: speaking again also means hearing again.
        self.mute = !(self.mute || self.deaf);
        self.deaf = false;
        self.send(json!({"op":"voice","mute":self.mute,"deaf":false}))
    }

    pub fn toggle_deaf(&mut self) {
        self.deaf = !self.deaf;
        self.send(json!({"op":"voice","deaf":self.deaf}))
    }

    pub fn join(&mut self, id: &str) {
        self.open = false;
        if self.call.as_ref().is_none_or(|c| c.id != id) {
            self.note = Some((Instant::now(), t!("calls-joining").into()));
            self.send(json!({"op":"join","id":id}))
        }
    }

    pub fn browse(&mut self, server: Option<String>) {
        self.setup = false;
        self.channels = None;
        if let Some(id) = &server {
            let ask = json!({"op":"channels","id":id});
            self.server = server;
            self.send(ask)
        } else {
            self.server = None
        }
    }

    pub fn show(&mut self) {
        self.open = true;
        self.browse(None);
        self.send(json!({"op":"servers"}))
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.iter().any(|c| c.id == id)
    }

    pub fn toggle_favorite(&mut self, channel: &Channel) {
        if self.is_favorite(&channel.id) {
            self.favorites.retain(|c| c.id != channel.id)
        } else {
            self.favorites.push(channel.clone())
        }
        if !preview()
            && profiles::write(0, FAVORITES, &serde_json::to_vec(&self.favorites).unwrap()).is_err()
        {
            self.note = Some((Instant::now(), t!("calls-favorites-not-saved").into()))
        }
    }

    /// How a widget looks in use, for previews.
    pub fn sample() -> Self {
        let person = |id: &str, name: &str, mute| Person {
            id: id.into(),
            name: name.into(),
            avatar: None,
            mute,
            deaf: false,
            volume: 100.,
            quiet: false,
        };
        Self {
            status: Status::Ready,
            call: Some(Call {
                id: "1".into(),
                name: Some("Gaming".into()),
                server: Some("My server".into()),
                people: vec![
                    person("1", "Alex", false),
                    person("2", "Sam", false),
                    person("3", "Mia", true),
                    person("4", "You", false),
                ],
            }),
            speaking: ["1".to_string()].into(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_others_make_the_music_quieter() {
        let mut m = State::sample();
        m.options.hush = true;
        m.me = Some("1".into());
        m.tick();
        assert!(!m.hushes());
        m.receive(&json!({"speaking":"2","on":true}));
        m.tick();
        assert!(m.hushes());
        m.options.hush = false;
        assert!(!m.hushes());
        m.options.hush = true;
        m.receive(&json!({"call":null}));
        assert!(!m.hushes());
    }
}
