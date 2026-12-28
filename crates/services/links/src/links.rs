//! The OBS and smart light widgets. The engine does the talking; the state here is
//! shared by the settings window and the touch display.
use super::attempt::{Attempt, Fault, View};
use super::used::{Service, Used};
use super::*;
use serde_json::{Value, json};
use std::{
    io::Write,
    sync::{Arc, Mutex},
};
use ytm::{Engine, LAUNCHES};

pub const OBS: usize = kinds::OBS;
pub const LIGHTS: usize = kinds::LIGHTS;
/// How long a chat goes on while nobody sees it. Twitch does not tell later what was written.
pub const AWAY: Duration = Duration::from_mins(5);
pub const FILE: &str = "links.json";
/// Where OBS listens when it runs on this computer.
pub const HERE: &str = "127.0.0.1:4455";
/// How long a second tap counts as a yes.
pub const SURE: Duration = Duration::from_secs(4);
pub type Shared = Arc<Mutex<Hub>>;

#[derive(Clone, Default, PartialEq, Debug, serde::Deserialize)]
#[serde(default)]
pub struct Output {
    pub on: bool,
    pub paused: bool,
    pub ms: f64,
    pub dropped: f64,
    pub frames: f64,
}

#[derive(Clone, Default, PartialEq, Debug, serde::Deserialize)]
#[serde(default)]
pub struct Studio {
    /// ready, setup, closed, stopped or password. Empty while connecting.
    pub state: String,
    pub scenes: Vec<String>,
    pub scene: Option<String>,
    pub record: Output,
    pub stream: Output,
    /// Whether the microphone is muted, when OBS has one.
    pub mic: Option<bool>,
}

#[derive(Clone, Default, PartialEq, Debug, serde::Deserialize)]
#[serde(default)]
pub struct Lamp {
    pub id: String,
    pub name: String,
    pub room: bool,
    pub on: bool,
    /// Brightness from 1 to 100, unless it only switches.
    pub level: Option<f32>,
    /// Something in a socket, which may not be a light at all.
    pub plug: bool,
}

#[derive(Clone, Default, PartialEq, Debug, serde::Deserialize)]
#[serde(default)]
pub struct Lamps {
    /// ready, lost, stopped, setup, search or press. Empty while connecting.
    pub state: String,
    pub note: String,
    /// The name of that text.
    pub why: String,
    /// Philips Hue, or else Home Assistant, once that is known.
    pub hue: Option<bool>,
    /// Where Home Assistant or the bridge is.
    pub address: String,
    pub rows: Vec<Lamp>,
    /// Nobody answers now, and `rows` are from before.
    #[serde(skip)]
    pub away: bool,
}

#[derive(Default)]
pub struct Hub {
    pub engine: Option<Engine>,
    pub started: Option<Instant>,
    /// How often the engine was started without staying.
    pub launches: u8,
    /// Which of the two the engine was asked for.
    pub open: [bool; 2],
    /// Where OBS listens. Empty until the person connects it.
    pub host: String,
    /// Whether the file with connections was read.
    pub loaded: bool,
    /// The services that may connect.
    pub used: Used,
    /// The address of the calendar, also while it is paused.
    pub calendar: String,
    pub view: View,
    pub attempt: Option<Attempt>,
    pub attempts: u64,
    /// What was removed, and when.
    pub leaving: Vec<(Service, Instant)>,
    /// Every order for the helper program.
    #[cfg(any(test, feature = "testing"))]
    pub orders: Vec<Value>,
    pub studio: Studio,
    pub lamps: Lamps,
    pub house: house::House,
    /// Whether somebody sees the rest of the house, and what the helper was told about it.
    pub in_house: bool,
    pub housed: bool,
    /// Whether somebody sees OBS and the lights, and what the helper was told about it.
    pub in_view: [bool; 2],
    pub viewed: [bool; 2],
    pub twitch: twitch::Twitch,
    /// What the screens need of Twitch. None while it should not connect.
    pub streams: Option<twitch::Wants>,
    /// When each chat was last in view.
    pub seen: std::collections::HashMap<String, Instant>,
    pub unifi: unifi::Unifi,
    /// The same for the UniFi console.
    pub home: Option<unifi::Wants>,
    pub note: Option<(Instant, String)>,
    pub busy: Option<Instant>,
    pub sure: Option<Instant>,
    pub page: usize,
    pub drag: Option<(String, f32)>,
    pub sent: Option<Instant>,
    /// Someone is in a Discord call. Kept here because the display knows and the
    /// settings window asks.
    pub call: bool,
    /// Something needs Discord. The settings window knows and the display connects.
    pub voice: bool,
    pub ask_discord: bool,
    pub forget_discord: bool,
    pub forget_music: bool,
    /// What the display knows about Discord: ready, connect, asking, closed, stopped or
    /// broken. Empty while connecting.
    pub discord: &'static str,
    /// Whether somebody is signed in to Music, while it is open.
    pub music: Option<bool>,
    /// The song that the display should play does not play.
    pub music_failed: bool,
    /// What the log was last told about OBS, the lights, Twitch and UniFi.
    pub told: [String; 4],
    /// Which of them were connected since Margo started.
    pub met: [bool; 4],
    /// Whose lights they were when that was last known, as in `Lamps`.
    pub hue: Option<bool>,
}

pub(crate) fn stored() -> Option<Value> {
    if voice::preview() {
        return None;
    }
    profiles::json(0, FILE)
}

/// One entry of the file with connections. None when it was never saved.
pub fn saved(name: &str) -> Option<String> {
    stored()?[name].as_str().map(String::from)
}

pub fn remember(name: &str, value: impl Into<Value>) -> bool {
    if voice::preview() {
        return true;
    }
    let old = stored().filter(Value::is_object);
    let mut all = old.unwrap_or_else(|| json!({}));
    all[name] = value.into();
    profiles::write(0, FILE, all.to_string().as_bytes()).is_ok()
}

/// What a button in a folder or a scene can ask for.
#[derive(Clone, Copy)]
pub enum Order<'a> {
    Record,
    Stream,
    Mic,
    Scene(&'a str),
}

/// The fields and questions of the Connections page.
#[derive(Default)]
pub struct Form {
    pub address: rune::TextEdit,
    pub secret: rune::TextEdit,
    /// What was wrong with the fields before anything was contacted.
    pub fault: Option<Fault>,
    pub picking: bool,
    pub query: rune::TextEdit,
    pub removing: bool,
}

/// The calendar that widgets may read. None when none was ever saved.
pub fn calendar() -> Option<String> {
    if Used::load().is_some_and(|u| !u.on(Service::Calendar)) {
        return Some(String::new());
    }
    saved("calendar")
}

impl Hub {
    pub fn prepare(&mut self, need: [bool; 2]) {
        if voice::preview() {
            return;
        }
        let mut need = self.set_up(need);
        // An attempt goes its own way.
        match self.trying() {
            Some(Service::Obs) => need[0] = self.open[0],
            Some(s) if s.lights() => need[1] = self.open[1],
            _ => {}
        }
        let twitch = self.streams.is_some() || self.trying() == Some(Service::Twitch);
        let unifi = self.home.is_some() || self.trying() == Some(Service::Unifi);
        if need == [false; 2] && !twitch && !unifi && !self.leaves(Service::helped) {
            self.stop();
            return;
        }
        if self.engine.is_none() {
            let started = self.started.map(|at| at.elapsed());
            if started.is_some_and(|t| t < Duration::from_secs(10)) {
                return;
            }
            if self.launches == LAUNCHES {
                self.give_up(need);
                return;
            }
            self.launch()
        }
        if need[0] != self.open[0] {
            self.studio = Default::default();
            let op = if need[0] { "connect" } else { "close" };
            self.send(json!({"to":"obs","op":op,"host":self.host,"saved":true}));
        }
        if need[1] != self.open[1] {
            self.lamps = Default::default();
            let op = if need[1] { "open" } else { "close" };
            self.send(json!({"to":"lights","op":op}));
        }
        self.open = need;
        if self.in_house != self.housed {
            self.housed = self.in_house;
            self.send(json!({"to":"lights","op":"house","on":self.housed}));
        }
        for (at, to) in ["obs", "lights"].into_iter().enumerate() {
            if self.in_view[at] != self.viewed[at] {
                self.viewed[at] = self.in_view[at];
                self.send(json!({"to":to,"op":"seen","on":self.viewed[at]}));
            }
        }
        self.tell_twitch();
        self.tell_unifi()
    }

    /// Nobody needs the helper program now.
    fn stop(&mut self) {
        self.engine = None;
        self.launches = 0;
        self.twitch.rest();
        self.unifi.rest();
        // Buttons in folders must not think that somebody still listens.
        let [obs, lights] = std::mem::take(&mut self.open);
        if obs {
            self.studio = Default::default()
        }
        if lights {
            self.lamps = Lamps {
                hue: self.lamps.hue,
                address: std::mem::take(&mut self.lamps.address),
                ..Default::default()
            }
        }
    }

    fn launch(&mut self) {
        self.launches += 1;
        self.started = Some(Instant::now());
        self.engine = Engine::launch("connections", ["--links"]).ok();
        self.open = [false; 2];
        self.housed = false;
        self.viewed = [true; 2];
        self.twitch.wants = None;
        self.unifi.wants = None
    }

    /// Starts the helper program now if it does not run, because somebody waits for it.
    pub(crate) fn start(&mut self) -> bool {
        if voice::preview() {
            return true;
        }
        if self.engine.is_none() {
            self.launches = 0;
            self.launch()
        }
        self.engine.is_some()
    }

    /// Leaves out OBS while there is no address for it.
    fn set_up(&mut self, need: [bool; 2]) -> [bool; 2] {
        let missing = need[0] && self.host.is_empty();
        if missing {
            self.studio = Studio {
                state: "setup".into(),
                ..Default::default()
            }
        }
        [need[0] && !missing, need[1]]
    }

    fn give_up(&mut self, need: [bool; 2]) {
        if need[0] {
            self.studio.state = "stopped".into();
            self.log(OBS, "stopped")
        }
        if need[1] {
            self.lamps.state = "stopped".into();
            self.log(LIGHTS, "stopped")
        }
        if self.streams.is_some() {
            self.twitch.state = "stopped".into();
            self.log(kinds::TWITCH_LIVE, "stopped")
        }
        if self.home.is_some() {
            self.unifi.state = "stopped".into();
            self.log(kinds::UNIFI_INTERNET, "stopped")
        }
    }

    /// Logs when OBS, the lights, Twitch or UniFi come or go, but not each try.
    fn log(&mut self, kind: usize, state: &str) {
        let at = match kind {
            OBS => 0,
            LIGHTS => 1,
            kinds::UNIFI_INTERNET => 3,
            _ => 2,
        };
        self.met[at] |= state == "ready";
        let what = match state {
            "ready" => "is connected",
            "password" => "refuses the password",
            "expired" => "wants a new sign-in",
            "refused" => "refuses the key",
            "changed" => "has another certificate",
            "old" => "is too old",
            "closed" | "lost" | "stopped" if self.met[at] => "is gone",
            "closed" | "lost" | "stopped" => "does not answer",
            _ => return,
        };
        let name = match self.hue {
            _ if kind == OBS => "OBS",
            _ if kind == kinds::UNIFI_INTERNET => "UniFi",
            _ if kind != LIGHTS => "Twitch",
            Some(true) => "Hue",
            Some(false) => "Home Assistant",
            None => "The light system",
        };
        let text = format!("{name} {what}");
        let told = &mut self.told[at];
        if *told == text {
            return;
        }
        if state == "ready" {
            margo_log::info("connections", &text)
        } else {
            margo_log::warning("connections", &text)
        }
        *told = text
    }

    /// Look once more for something that was given up.
    pub fn again(&mut self, kind: usize) {
        if kinds::is_twitch(kind) {
            self.twitch.wants = None;
            self.twitch.state.clear()
        } else if kinds::is_unifi(kind) {
            self.unifi.wants = None;
            self.unifi.state.clear()
        } else if kind == OBS {
            self.studio = Default::default();
            self.open[0] = false
        } else {
            self.lamps = Default::default();
            self.open[1] = false
        }
        self.launches = 0;
        self.busy = Some(Instant::now())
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
            .is_some_and(|n| n.0.elapsed() > Duration::from_secs(5))
        {
            self.note = None;
            news = true
        }
        if self.sure.is_some_and(|at| at.elapsed() > SURE) {
            self.sure = None;
            news = true
        }
        news |= self.house.tick();
        news |= self.twitch.tick();
        news |= self.unifi.tick();
        for mac in self.unifi.due() {
            self.to_unifi(json!({"op":"allow","id":mac}));
            news = true
        }
        self.keep_unifi();
        self.look();
        news
    }

    pub fn receive(&mut self, v: &Value) {
        if v.is_null() {
            self.engine = None;
            if ytm::stayed(self.started) {
                self.launches = 0
            }
            self.studio = Default::default();
            self.lamps = Default::default();
            self.twitch.wants = None;
            self.twitch.state.clear();
            self.unifi.wants = None;
            self.unifi.state.clear();
            if self.trying().is_some_and(Service::helped) {
                self.fail(Fault::Part)
            }
            return;
        }
        if let Some(new) = v.get("obs") {
            // Something unexpected in one message must not end the connection.
            if let Ok(new) = serde_json::from_value::<Studio>(new.clone()) {
                self.log(OBS, &new.state);
                self.studio = new
            }
        }
        if let Some(new) = v.get("lights") {
            let new: Lamps = serde_json::from_value(new.clone()).unwrap_or_default();
            if new.hue.is_some() && new.hue != self.hue {
                self.hue = new.hue;
                self.met[1] = false
            }
            self.log(LIGHTS, &new.state);
            if new.hue == Some(true) || new.state == "setup" {
                self.house.forget()
            }
            if self.attempt.is_none() && (new.hue.is_some() || new.state == "setup") {
                self.used.met_lights(new.hue);
            }
            // Lights stay on screen while the connection is lost for a moment.
            if new.state == "lost" && !self.lamps.rows.is_empty() {
                self.lamps.away = true
            } else {
                self.lamps = new
            }
        }
        if let Some(new) = v.get("twitch") {
            self.twitch.receive(new);
            if let Some(state) = new["state"].as_str() {
                self.log(kinds::TWITCH_LIVE, state)
            }
        }
        if let Some(new) = v.get("unifi") {
            self.unifi.receive(new);
            if let Some(state) = new["state"].as_str() {
                self.log(kinds::UNIFI_INTERNET, state)
            }
        }
        if let Some(new) = v.get("house") {
            self.house.receive(new)
        }
        if let Some(id) = v["house_failed"].as_str() {
            self.house.refuse(id)
        }
        self.follow(v);
        for key in ["obs_note", "lights_note"] {
            if let Some(note) = v[key].as_str() {
                self.say(note)
            }
        }
    }

    pub fn say(&mut self, note: &str) {
        self.note = Some((Instant::now(), note.into()))
    }

    pub fn send(&mut self, v: Value) {
        self.busy = Some(Instant::now());
        #[cfg(any(test, feature = "testing"))]
        self.orders.push(v.clone());
        if let Some(e) = &mut self.engine
            && writeln!(e.input, "{v}").is_err()
        {
            self.receive(&Value::Null)
        }
    }

    pub fn state(&self, kind: usize) -> (String, String) {
        let (a, b) = if kinds::is_twitch(kind) {
            streams::state(&self.twitch)
        } else if kinds::is_unifi(kind) {
            console::state(&self.unifi)
        } else if kind == OBS {
            match self.studio.state.as_str() {
                "ready" => (t!("common-connected"), self.host.as_str()),
                "password" => (t!("obs-wrong-password"), t!("obs-enter-password")),
                "closed" => (t!("common-not-found"), t!("obs-how-to-open")),
                "setup" => (t!("common-not-set-up"), t!("obs-how-to-connect")),
                "stopped" => (t!("common-not-running"), t!("obs-how-to-retry")),
                _ => (t!("common-connecting"), ""),
            }
        } else {
            match self.lamps.state.as_str() {
                "ready" if kind == kinds::HOUSE => (t!("common-connected"), ""),
                "ready" => {
                    let count = t!("lights-count", count = self.lamps.rows.len());
                    return (t!("common-connected").into(), count);
                }
                "setup" => (t!("common-not-set-up"), self.lamps.note.as_str()),
                "press" => (t!("lights-press-button"), self.lamps.note.as_str()),
                "search" => (t!("common-searching"), self.lamps.note.as_str()),
                "lost" | "stopped" => (t!("common-not-found"), self.lamps.note.as_str()),
                _ => (t!("common-connecting"), ""),
            }
        };
        (a.into(), b.into())
    }

    pub fn order(&mut self, order: Order) -> Result<(), &'static str> {
        if self.studio.state == "stopped" {
            self.again(OBS)
        }
        if self.studio.state != "ready" {
            return Err(t!("obs-not-connected"));
        }
        match order {
            Order::Record => self.send(json!({"to":"obs","op":"record"})),
            Order::Stream => self.send(json!({"to":"obs","op":"stream"})),
            Order::Mic => self.send(json!({"to":"obs","op":"mic"})),
            Order::Scene(name) => self.send(json!({"to":"obs","op":"scene","name":name})),
        }
        Ok(())
    }

    /// Going live or ending a stream cannot be taken back, so ask first.
    pub fn stream(&mut self) {
        if self.sure.take().is_some() {
            let _ = self.order(Order::Stream);
        } else {
            self.sure = Some(Instant::now());
            self.busy = self.sure
        }
    }

    /// Tells the helper what the house should do.
    pub fn to_house(&mut self, order: Option<Value>) {
        if let Some(mut order) = order {
            order["to"] = json!("lights");
            self.send(order)
        }
    }

    pub fn scenes(&self) -> Vec<String> {
        self.studio.scenes.clone()
    }

    pub fn lights_ready(&self) -> bool {
        self.lamps.state == "ready"
    }

    /// Whether a light is on now.
    pub fn lit(&self) -> bool {
        self.lamps.rows.iter().any(|l| l.on && !l.plug)
    }

    pub fn all(&mut self, on: bool, level: Option<f32>) -> Result<(), &'static str> {
        if self.lamps.state == "stopped" {
            self.again(LIGHTS)
        }
        if !self.lights_ready() {
            return Err(t!("lights-not-connected"));
        }
        // The order for all of them leaves out what is in a socket.
        for lamp in self.lamps.rows.iter_mut().filter(|l| !l.plug) {
            lamp.on = on;
            if let (Some(old), Some(new)) = (&mut lamp.level, level) {
                *old = new
            }
        }
        self.send(
            json!({"to":"lights","op":"set","id":"all","on":on,"level":level.map(|l|l as u64)}),
        );
        Ok(())
    }

    pub fn lamp(&mut self, id: &str, on: bool, level: Option<f32>) {
        if let Some(l) = self.lamps.rows.iter_mut().find(|l| l.id == id) {
            l.on = on;
            if level.is_some() {
                l.level = level
            }
        }
        self.sent = Some(Instant::now());
        self.send(json!({"to":"lights","op":"set","id":id,"on":on,"level":level.map(|l|l as u64)}))
    }

    pub fn dragged(&mut self, id: &str, level: f32, done: bool) {
        let level = level.clamp(1., 100.).round();
        self.drag = (!done).then(|| (id.into(), level));
        self.busy = Some(Instant::now());
        let due = self
            .sent
            .is_none_or(|at| at.elapsed() > Duration::from_millis(300));
        if done || due {
            self.lamp(id, true, Some(level))
        }
    }
}

impl Hub {
    pub fn sample() -> Self {
        let lamp = |name: &str, room, on, level| Lamp {
            id: name.into(),
            name: name.into(),
            room,
            on,
            level,
            plug: level.is_none(),
        };
        Self {
            studio: Studio {
                state: "ready".into(),
                scenes: ["Starting soon", "Game", "Camera", "Be right back"]
                    .map(String::from)
                    .into(),
                scene: Some("Game".into()),
                record: Output {
                    on: true,
                    ms: 754_000.,
                    ..Default::default()
                },
                mic: Some(false),
                ..Default::default()
            },
            lamps: Lamps {
                state: "ready".into(),
                note: String::new(),
                why: String::new(),
                hue: Some(true),
                address: "http://192.168.1.20".into(),
                rows: vec![
                    lamp("Office", true, true, Some(70.)),
                    lamp("Bedroom", true, false, Some(40.)),
                    lamp("Desk lamp", false, true, Some(45.)),
                    lamp("Ceiling", false, false, Some(100.)),
                    lamp("Fan", false, true, None),
                ],
                away: false,
            },
            house: house::House::sample(),
            twitch: twitch::Twitch::sample(),
            unifi: unifi::Unifi::sample(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Tests that write to the log about connections take turns, as they share it.
    pub static LOG: Mutex<()> = Mutex::new(());

    #[test]
    fn nothing_entered_means_no_connection() {
        let mut hub = Hub::default();
        assert_eq!(hub.set_up([true; 2]), [false, true]);
        assert_eq!(hub.state(OBS).0, "Not set up");
        hub.host = HERE.into();
        assert_eq!(hub.set_up([true; 2]), [true; 2]);
    }

    #[test]
    fn a_plug_is_no_light() {
        let mut hub = Hub::sample();
        hub.all(false, None).unwrap();
        // The fan still runs.
        assert!(!hub.lit() && hub.lamps.rows.iter().any(|l| l.plug && l.on));
        hub.all(true, None).unwrap();
        assert!(hub.lit());
    }

    #[test]
    fn lights_from_before_say_so() {
        let _turn = LOG.lock();
        let mut hub = Hub::sample();
        let rows = hub.lamps.rows.len();
        hub.receive(&json!({"lights":{"state":"lost","hue":true}}));
        assert_eq!((hub.lamps.away, hub.lamps.rows.len()), (true, rows));
        hub.receive(&json!({"lights":{"state":"ready","hue":true}}));
        assert!(!hub.lamps.away);
    }

    #[test]
    fn a_pause_is_no_connection() {
        let mut hub = Hub {
            open: [true; 2],
            ..Hub::sample()
        };
        hub.stop();
        assert!(hub.order(Order::Record).is_err());
        assert!(hub.all(true, None).is_err());
        // Changing them starts from the address they have.
        assert_eq!(hub.lamps.address, "http://192.168.1.20");
        // What the page says about something that was never set up stays.
        hub.set_up([true, false]);
        hub.stop();
        assert_eq!(hub.studio.state, "setup");
    }

    #[test]
    fn a_refused_token_still_says_whose_lights_they_are() {
        let _turn = LOG.lock();
        let mut hub = Hub {
            used: Used::first(&[], true),
            ..Default::default()
        };
        hub.receive(&json!({"lights":{"state":"stopped"}}));
        assert!(hub.used.lights_on());
        hub.receive(&json!({"lights":{"state":"setup","hue":false,"address":"http://home:8123"}}));
        assert!(hub.used.on(Service::Home));
        assert_eq!(hub.lamps.address, "http://home:8123");
    }

    #[test]
    fn what_was_given_up_can_be_tried_again() {
        let _turn = LOG.lock();
        let mut hub = Hub {
            host: HERE.into(),
            open: [true; 2],
            launches: LAUNCHES,
            ..Default::default()
        };
        hub.give_up([true; 2]);
        hub.again(LIGHTS);
        assert_eq!((hub.open, hub.launches), ([true, false], 0));
        assert_eq!(hub.studio.state, "stopped");
        // A button for OBS also looks for it.
        assert!(hub.order(Order::Record).is_err());
        assert_eq!((hub.open, hub.studio.state.as_str()), ([false; 2], ""));
    }

    #[test]
    fn a_connection_is_logged_when_it_comes_or_goes() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        let logged = || {
            let lines = margo_log::lines().into_iter();
            let ours = lines.filter(|l| l.part == "connections");
            ours.map(|l| l.text).collect::<Vec<_>>()
        };
        let mut told = |v: Value| {
            let before = logged().len();
            hub.receive(&v);
            logged().split_off(before)
        };
        let obs = |state: &str| json!({"obs":{"state":state}});
        let lights = |state: &str, hue| json!({"lights":{"state":state,"hue":hue}});
        // Closed from the start counts, each try after it does not.
        assert_eq!(told(obs("closed")), ["OBS does not answer"]);
        for quiet in [obs("closed"), Value::Null, obs("closed"), obs("stopped")] {
            assert!(told(quiet).is_empty());
        }
        assert_eq!(told(obs("ready")), ["OBS is connected"]);
        assert!(told(obs("ready")).is_empty());
        assert_eq!(told(obs("closed")), ["OBS is gone"]);
        assert_eq!(told(obs("password")), ["OBS refuses the password"]);
        assert_eq!(told(lights("lost", true)), ["Hue does not answer"]);
        assert_eq!(told(lights("ready", true)), ["Hue is connected"]);
        assert_eq!(told(lights("lost", true)), ["Hue is gone"]);
        // Without the name of the system it is still the one from before.
        assert!(told(json!({"lights":{"state":"stopped"}})).is_empty());
        // Another system was not connected yet.
        assert_eq!(
            told(lights("lost", false)),
            ["Home Assistant does not answer"]
        );
        assert_eq!(
            told(lights("ready", false)),
            ["Home Assistant is connected"]
        );
    }

    #[test]
    fn a_stream_needs_two_taps() {
        let mut hub = Hub::sample();
        hub.stream();
        assert!(hub.sure.is_some());
        hub.stream();
        assert!(hub.sure.is_none());
        hub.sure = Instant::now().checked_sub(SURE * 2);
        hub.tick();
        assert!(hub.sure.is_none());
    }
}
