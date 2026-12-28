//! What Margo knows about a UniFi console. The helper program talks to it and sends the parts
//! that changed. The state here is shared by the settings window and the touch display.
mod grid;
mod kept;
mod sample;
mod traffic;

pub use grid::*;
pub use kept::*;
pub use traffic::*;

use margo_services_player::{language, t, ytm::decode_picture};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// How long somebody at the door is shown, in seconds.
const RINGS: i64 = 60;
/// How many rings are listed.
const LAST: usize = 12;
/// How long a restart may take before Margo no longer waits for it.
const RESTART: i64 = 5 * 60;
/// How long a port is without power.
const CYCLE: i64 = 12;
/// How long the picture of a camera counts as now. A new one comes every few seconds.
const FRESH: Duration = Duration::from_secs(30);
/// How long to wait for a new code.
const MAKING: Duration = Duration::from_secs(20);

/// Seconds since 1970, as all times here are.
pub fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs() as i64
}

/// What the widgets on the screens need. The helper program reads nothing else.
#[derive(Clone, Default, PartialEq, Debug, Serialize)]
pub struct Wants {
    /// What comes in and goes out.
    pub flow: bool,
    pub gear: bool,
    pub clients: bool,
    /// What each device does, and when it was heard last.
    pub traffic: bool,
    pub blocked: bool,
    /// The devices whose ports are shown.
    pub ports: Vec<String>,
    /// The device that is open.
    pub one: Option<String>,
    /// The WiFi for guests. An empty name lets the helper program find it.
    pub wifi: Option<String>,
    pub cameras: bool,
    /// The cameras whose pictures are shown.
    pub stills: Vec<String>,
    /// Who rings, and what cameras notice.
    pub events: bool,
    pub sensors: bool,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Console {
    pub address: String,
    pub network: bool,
    /// Whether it has cameras or sensors.
    pub protect: bool,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Flow {
    /// In megabits a second, as `up` and `peak` are.
    pub down: f32,
    pub up: f32,
    pub peak: f32,
    /// When the gateway started.
    pub since: Option<i64>,
    /// The last hour, oldest first: when, down and up.
    pub trail: Vec<(i64, f32, f32)>,
    /// When the internet stopped answering.
    pub out: Option<i64>,
}

#[derive(Clone, Copy, Default, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Online,
    Offline,
    /// It starts or gets an update.
    Busy,
}

/// A device of UniFi itself.
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Gear {
    pub id: String,
    pub name: String,
    /// gateway, switch, wifi or other.
    pub kind: String,
    pub state: State,
    pub ports: bool,
    /// When it was last heard, while it is offline.
    pub seen: Option<i64>,
}

/// Somebody or something that is connected.
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Client {
    pub mac: String,
    /// Empty when nobody named it.
    pub name: String,
    pub wifi: bool,
    /// The id of what it is connected to.
    pub at: Option<String>,
    pub ip: String,
    pub since: Option<i64>,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Port {
    pub number: u64,
    pub up: bool,
    /// In megabits a second.
    pub speed: Option<u64>,
    /// Whether it can give power, and whether it does.
    pub poe: bool,
    pub power: bool,
}

/// How the device that is open does.
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct One {
    pub id: String,
    pub since: Option<i64>,
    pub cpu: Option<f32>,
    pub memory: Option<f32>,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Wifi {
    /// Every WiFi that is on, to choose from.
    pub names: Vec<String>,
    /// The one for guests. Empty when there is none.
    pub name: String,
    pub secret: Option<String>,
    pub open: bool,
    pub hidden: bool,
    /// Whether guests need a code on its page.
    pub portal: bool,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Code {
    pub code: String,
    pub minutes: u64,
    /// When it ends, once somebody used it.
    pub until: Option<i64>,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub online: bool,
    /// Whether it is a doorbell.
    pub bell: bool,
    /// The lamp that belongs to it, and whether it is on.
    pub light: Option<String>,
    pub lit: bool,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Sensor {
    pub id: String,
    pub name: String,
    /// door, window, garage, leak or none.
    pub kind: String,
    pub online: bool,
    pub temperature: Option<f32>,
    pub humidity: Option<f32>,
    pub open: Option<bool>,
    /// When it was opened or closed.
    pub changed: Option<i64>,
    /// When there was water, while there is.
    pub leak: Option<i64>,
    pub battery: Option<f32>,
    pub low: bool,
}

impl Sensor {
    pub fn is_door(&self) -> bool {
        matches!(self.kind.as_str(), "door" | "window" | "garage")
    }

    pub fn is_open(&self) -> bool {
        self.is_door() && self.open == Some(true)
    }
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Ring {
    pub id: String,
    pub camera: String,
    pub at: i64,
    pub seen: bool,
}

/// What a touch opened in a widget.
#[derive(Clone, PartialEq, Debug)]
pub enum Open {
    /// A point of the graph.
    Moment(i64),
    /// The numbers behind the speeds, in a small widget.
    Counts,
    Clients,
    Gear(String),
    Client(String),
    Device(String),
    /// How long a device is to be blocked.
    Block(String),
    /// The picture of the WiFi, as large as it can be.
    Large,
    /// How long a new code works.
    Times,
    Port(u64),
    Ring(String),
    Camera(String),
    Person(String),
    /// The people from this one on, where not all of them fit.
    Rest(usize),
    Sensor(String),
}

/// What is chosen and written in the settings, until it is added.
#[derive(Clone, Default)]
pub struct Form {
    /// A phone or a port.
    pub pick: String,
    pub name: rune::TextEdit,
}

#[derive(Clone, Default)]
pub struct Unifi {
    /// ready, address, refused, changed, old, lost, stopped or locked. Empty while connecting.
    pub state: String,
    pub console: Console,
    /// These are None until they were read.
    pub flow: Option<Flow>,
    pub gear: Option<Vec<Gear>>,
    pub clients: Option<Vec<Client>>,
    pub traffic: Traffic,
    pub ports: HashMap<String, Vec<Port>>,
    pub one: One,
    pub wifi: Option<Wifi>,
    pub code: Option<Code>,
    /// Since when a new code is on its way.
    pub making: Option<Instant>,
    pub cameras: Option<Vec<Camera>>,
    /// The newest pictures, by the id of a camera or a ring.
    pub stills: HashMap<String, rune::Pixels>,
    /// When the picture of each camera came.
    pub taken: HashMap<String, Instant>,
    pub sensors: Vec<Sensor>,
    /// Whether the sensors were read.
    pub sensed: bool,
    pub rings: Vec<Ring>,
    /// What cameras noticed last: person, vehicle, package or animal, and when.
    pub noticed: HashMap<String, (String, i64)>,
    pub kept: Kept,
    /// Whether what is remembered has to be saved.
    pub dirty: bool,
    pub alerts: Vec<Alert>,
    /// When each person was last there.
    last: HashMap<String, i64>,
    /// The sensors that were told about and are still wrong.
    told: HashSet<String>,
    /// The water that somebody saw.
    seen: HashMap<String, i64>,
    /// The devices that restart: since when, and whether they were gone already.
    restarts: HashMap<String, (i64, bool)>,
    /// The ports without power, and since when.
    cycles: HashMap<String, i64>,
    /// What is open, by the id of the widget.
    pub open: HashMap<u64, Open>,
    /// Which devices a widget lists, by its id.
    pub filters: HashMap<u64, Filter>,
    pub note: Option<(Instant, String)>,
    /// The parts that the console was asked for and does not have.
    pub none: HashSet<String>,
    /// The cameras that give no picture.
    pub blind: HashSet<String>,
    /// What the helper program was told last. None while it should not connect.
    pub wants: Option<Wants>,
    pub fahrenheit: bool,
}

fn read<T: DeserializeOwned>(v: &Value, to: &mut T) {
    // Something unexpected in one message keeps what was known.
    if let Ok(new) = serde_json::from_value(v.clone()) {
        *to = new
    }
}

fn picture(v: &Value) -> Option<(String, rune::Pixels)> {
    let side = |key: &str| u32::try_from(v[key].as_u64()?).ok();
    let art = decode_picture(v, side("w")?, side("h")?)?;
    Some((v["id"].as_str()?.into(), art))
}

impl Unifi {
    pub fn ready(&self) -> bool {
        self.state == "ready"
    }

    /// Whether a widget has something to show. It stays while the connection is lost for a
    /// moment.
    pub fn shows(&self) -> bool {
        self.ready() || self.state == "lost" && !self.console.address.is_empty()
    }

    /// Whether a part was not read so far, and still comes.
    pub fn awaits(&self, part: &str) -> bool {
        let known = match part {
            "flow" => self.flow.is_some(),
            "gear" => self.gear.is_some(),
            "clients" => self.clients.is_some(),
            "traffic" => self.traffic.talks.is_some(),
            "wifi" => self.wifi.is_some(),
            "cameras" => self.cameras.is_some(),
            _ => self.sensed || !self.sensors.is_empty(),
        };
        !known && !self.none.contains(part)
    }

    /// Nothing is connected now. What Margo remembers by itself stays, and so do pictures.
    pub fn rest(&mut self) {
        *self = Self {
            stills: std::mem::take(&mut self.stills),
            taken: std::mem::take(&mut self.taken),
            rings: std::mem::take(&mut self.rings),
            traffic: self.traffic.rest(),
            filters: std::mem::take(&mut self.filters),
            kept: std::mem::take(&mut self.kept),
            dirty: self.dirty,
            fahrenheit: self.fahrenheit,
            ..Default::default()
        }
    }

    /// The parts that changed, from the helper program.
    pub fn receive(&mut self, v: &Value) {
        let Some(parts) = v.as_object() else { return };
        for (part, v) in parts {
            match part.as_str() {
                "state" => read(v, &mut self.state),
                "console" => read(v, &mut self.console),
                "flow" => read(v, &mut self.flow),
                "gear" => {
                    read(v, &mut self.gear);
                    self.restarted();
                    self.check_gear()
                }
                "clients" => {
                    read(v, &mut self.clients);
                    self.meet()
                }
                "traffic" => {
                    let mut all = Vec::new();
                    read(v, &mut all);
                    self.traffic.hear(all);
                    self.follow();
                }
                "uplinks" => read(v, &mut self.traffic.uplinks),
                "blocked" => {
                    let mut all = Vec::new();
                    read(v, &mut all);
                    self.hear_blocked(all)
                }
                "ports" => read(v, &mut self.ports),
                "one" => read(v, &mut self.one),
                "wifi" => read(v, &mut self.wifi),
                "none" => read(v, &mut self.none),
                "blind" => read(v, &mut self.blind),
                "code" => {
                    read(v, &mut self.code);
                    self.making = None
                }
                "cameras" => read(v, &mut self.cameras),
                "sensors" => {
                    read(v, &mut self.sensors);
                    self.sensed = true;
                    self.check_sensors();
                }
                "ring" => {
                    let mut ring = Ring::default();
                    read(v, &mut ring);
                    self.rang(ring)
                }
                "saw" => {
                    let text = |key: &str| v[key].as_str().unwrap_or_default().to_owned();
                    let at = v["at"].as_i64().unwrap_or_else(now);
                    self.noticed.insert(text("camera"), (text("what"), at));
                }
                "still" | "face" => {
                    if let Some((id, art)) = picture(v) {
                        if part == "still" {
                            self.taken.insert(id.clone(), Instant::now());
                        }
                        self.stills.insert(id, art);
                    }
                }
                "note" => {
                    self.say(v.as_str().unwrap_or_default());
                    self.making = None
                }
                "undo" => self.undo(v.as_str().unwrap_or_default()),
                _ => {}
            }
        }
    }

    fn rang(&mut self, ring: Ring) {
        // The console may tell the same one again when it ends.
        if self.rings.iter().any(|r| r.id == ring.id) {
            return;
        }
        self.rings.insert(0, ring);
        for old in self.rings.drain(LAST.min(self.rings.len())..) {
            self.stills.remove(&old.id);
        }
    }

    /// Who is at the door now.
    pub fn ringing(&self) -> Option<&Ring> {
        let new = |r: &&Ring| !r.seen && (0..RINGS).contains(&(now() - r.at).max(0));
        self.rings.iter().find(new)
    }

    /// Whether the picture of a camera is from before, so that nobody takes it for now.
    pub fn is_old(&self, id: &str) -> bool {
        let late = |at: &Instant| at.elapsed() > FRESH;
        self.camera(id).is_some()
            && (!self.ready() || self.blind.contains(id) || self.taken.get(id).is_some_and(late))
    }

    pub fn say(&mut self, note: &str) {
        self.note = Some((Instant::now(), note.into()))
    }

    /// Lets go of what only counts for a moment. Says whether something changed.
    pub fn tick(&mut self) -> bool {
        let mut news = false;
        let old = |n: &(Instant, String)| n.0.elapsed() > Duration::from_secs(5);
        if self.note.as_ref().is_some_and(old) {
            self.note = None;
            news = true
        }
        if self.making.is_some_and(|at| at.elapsed() > MAKING) {
            self.making = None;
            news = true
        }
        let before = self.restarts.len() + self.cycles.len();
        self.restarts.retain(|_, (at, _)| now() - *at < RESTART);
        self.cycles.retain(|_, at| now() - *at < CYCLE);
        news |= before != self.restarts.len() + self.cycles.len();
        news |= self.forget_wishes();
        if self.ready() {
            self.traffic.note(now());
            // Somebody who left sends nothing either.
            news |= self.follow()
        }
        // A door that stays open sends nothing new.
        news | self.check_sensors()
    }

    pub fn restart(&mut self, id: &str) {
        self.restarts.insert(id.into(), (now(), false));
    }

    /// The devices that Margo waits for.
    pub fn restarting(&self) -> Vec<&str> {
        self.restarts.keys().map(String::as_str).collect()
    }

    pub fn restarts(&self, id: &str) -> bool {
        self.restarts.contains_key(id)
    }

    /// Which devices are back after a restart. They still answer for a moment after the order.
    fn restarted(&mut self) {
        for g in self.gear.iter().flatten() {
            let Some((_, gone)) = self.restarts.get_mut(&g.id) else {
                continue;
            };
            if g.state != State::Online {
                *gone = true
            } else if *gone {
                self.restarts.remove(&g.id);
            }
        }
    }

    pub fn cycle(&mut self, device: &str, port: u64) {
        self.cycles.insert(port_key(device, port), now());
    }

    pub fn cycles(&self, device: &str, port: u64) -> bool {
        self.cycles.contains_key(&port_key(device, port))
    }

    /// Turns the lamp of a camera on or off. Returns whether it should be on now.
    pub fn switch(&mut self, light: &str) -> bool {
        let mut on = false;
        for c in self.cameras.iter_mut().flatten() {
            if c.light.as_deref() == Some(light) {
                c.lit = !c.lit;
                on = c.lit
            }
        }
        on
    }

    /// The console did not do what the person asked for.
    fn undo(&mut self, id: &str) {
        // Not every order is about a device.
        if id.is_empty() {
            return;
        }
        self.restarts.remove(id);
        self.cycles.retain(|key, _| !key.starts_with(id));
        self.switch(id);
        self.unwish(id)
    }

    pub fn device(&self, id: &str) -> Option<&Gear> {
        self.gear.iter().flatten().find(|g| g.id == id)
    }

    /// How many are connected to a device.
    pub fn at(&self, id: &str) -> usize {
        let all = self.clients.iter().flatten();
        all.filter(|c| c.at.as_deref() == Some(id)).count()
    }

    pub fn camera(&self, id: &str) -> Option<&Camera> {
        self.cameras.iter().flatten().find(|c| c.id == id)
    }

    /// The switches whose ports can be shown.
    pub fn switches(&self) -> Vec<&Gear> {
        self.gear.iter().flatten().filter(|g| g.ports).collect()
    }

    /// The switch that a widget shows: the chosen one, or else the first real one.
    pub fn switch_of(&self, chosen: &str) -> Option<&Gear> {
        let all = self.switches();
        let real = |g: &&&Gear| g.kind == "switch";
        let one = all.iter().find(|g| g.id == chosen);
        one.or_else(|| all.iter().find(real))
            .or(all.first())
            .copied()
    }

    /// The cameras of a widget, the chosen one first.
    pub fn cameras_of(&self, chosen: &str) -> Vec<&Camera> {
        let mut all: Vec<_> = self.cameras.iter().flatten().collect();
        all.sort_by_key(|c| c.id != chosen);
        all
    }

    /// The camera of the doorbell: the chosen one, the one that rang last, or a doorbell.
    pub fn door(&self) -> Option<&Camera> {
        let last = self.rings.first().and_then(|r| self.camera(&r.camera));
        let all = || self.cameras.iter().flatten();
        last.or_else(|| all().find(|c| c.bell))
            .or_else(|| all().next())
    }

    /// A temperature as the person reads it.
    pub fn degrees(&self, celsius: f32) -> String {
        let v = if self.fahrenheit {
            (celsius * 1.8 + 32.).round()
        } else {
            celsius
        };
        let decimals = usize::from((v - v.round()).abs() > 0.04);
        format!("{}°", language::decimal(v, decimals)).replace('-', "−")
    }
}

/// The speed of a port in few characters.
pub fn speed(mbit: u64) -> String {
    if mbit < 1000 {
        return format!("{mbit}M");
    }
    let v = mbit as f64 / 1000.;
    format!("{}G", language::decimal(v, usize::from(v.fract() > 0.)))
}

/// What a phone reads from the picture to join a WiFi.
pub fn invitation(w: &Wifi) -> Option<String> {
    let safe = |text: &str| {
        let mut out = String::new();
        for c in text.chars() {
            if matches!(c, '\\' | ';' | ',' | ':' | '"') {
                out.push('\\')
            }
            out.push(c)
        }
        out
    };
    if w.name.is_empty() {
        return None;
    }
    let hidden = if w.hidden { "H:true;" } else { "" };
    let name = safe(&w.name);
    match &w.secret {
        Some(secret) => Some(format!("WIFI:T:WPA;S:{name};P:{};{hidden};", safe(secret))),
        None if w.open => Some(format!("WIFI:T:nopass;S:{name};{hidden};")),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn something_unexpected_keeps_what_was_known() {
        let mut t = Unifi::default();
        t.receive(&json!({"state":"ready","flow":{"down":41.2,"trail":[[60,1.0,2.0]]}}));
        t.receive(&json!({"flow":{"down":"fast"},"later":1}));
        assert!(t.ready() && t.flow.as_ref().unwrap().down > 41.);
        t.receive(&json!({"flow":null}));
        assert!(t.flow.is_none());
    }

    #[test]
    fn a_ring_ends_when_it_was_seen_or_is_old() {
        let mut t = Unifi::default();
        let ring = |id: &str, at: i64| json!({"ring":{"id":id,"camera":"c","at":at}});
        t.receive(&ring("old", now() - RINGS));
        assert!(t.ringing().is_none());
        t.receive(&ring("new", now()));
        t.receive(&ring("new", now()));
        assert_eq!(
            (t.rings.len(), t.ringing().unwrap().id.as_str()),
            (2, "new")
        );
        t.saw("new");
        assert!(t.ringing().is_none());
        for i in 0..20 {
            t.receive(&ring(&i.to_string(), 5))
        }
        assert_eq!(t.rings.len(), LAST);
    }

    #[test]
    fn a_restart_ends_when_the_device_was_gone() {
        let mut t = Unifi::default();
        let gear = |state: &str| json!({"gear":[{"id":"g","name":"G","state":state}]});
        t.receive(&gear("online"));
        t.restart("g");
        // It still answers for a moment.
        t.receive(&gear("online"));
        assert!(t.restarts("g"));
        t.receive(&gear("offline"));
        t.receive(&gear("online"));
        assert!(!t.restarts("g"));
    }

    #[test]
    fn a_refusal_takes_back_what_was_shown() {
        let mut t = Unifi::default();
        t.receive(&json!({"cameras":[{"id":"c","light":"l","lit":false}]}));
        assert!(t.switch("l"));
        t.restart("g");
        t.cycle("g", 5);
        t.receive(&json!({"undo":"l"}));
        t.receive(&json!({"undo":"g"}));
        assert!(!t.camera("c").unwrap().lit && !t.restarts("g") && !t.cycles("g", 5));
    }

    #[test]
    fn an_order_about_nothing_undoes_nothing() {
        let mut t = Unifi::sample();
        t.cycle("g", 5);
        t.receive(&json!({"undo":null}));
        assert!(t.cycles("g", 5));
    }

    #[test]
    fn a_picture_from_before_is_old() {
        let mut t = Unifi::sample();
        assert!(!t.is_old("garden") && !t.is_old("ring-1"));
        t.blind.insert("garden".into());
        assert!(t.is_old("garden"));
        t.taken.insert("garage".into(), Instant::now());
        assert!(!t.is_old("garage"));
        t.state = "lost".into();
        // A ring is a moment of its own, so its picture stays right.
        assert!(t.is_old("garage") && !t.is_old("ring-1"));
    }

    #[test]
    fn what_margo_remembers_outlives_the_connection() {
        let mut t = Unifi::sample();
        let kept = t.kept.clone();
        t.rest();
        assert!(!t.shows() && t.kept == kept && t.gear.is_none());
    }

    #[test]
    fn a_wifi_with_odd_letters() {
        let mut w = Wifi {
            name: "a;b".into(),
            secret: Some("x:\\".into()),
            ..Default::default()
        };
        assert_eq!(invitation(&w).unwrap(), "WIFI:T:WPA;S:a\\;b;P:x\\:\\\\;;");
        w.secret = None;
        assert_eq!(invitation(&w), None);
        w.open = true;
        assert_eq!(invitation(&w).unwrap(), "WIFI:T:nopass;S:a\\;b;;");
    }

    #[test]
    fn numbers_stay_short() {
        for (n, text) in [(100, "100M"), (1000, "1G"), (2500, "2.5G"), (10_000, "10G")] {
            assert_eq!(speed(n), text);
        }
        let mut t = Unifi::default();
        assert_eq!(t.degrees(-18.), "−18°");
        assert_eq!(t.degrees(19.5), "19.5°");
        t.fahrenheit = true;
        assert_eq!(t.degrees(20.), "68°");
    }
}
