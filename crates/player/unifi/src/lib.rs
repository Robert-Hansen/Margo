//! Talks to a UniFi console for the app: reads what the widgets on the screens need, listens for
//! the doorbell, and does what their buttons ask for. The key stays in the credential store of the
//! system.
mod api;
mod meter;
mod orders;
mod read;
mod shape;
mod socket;
#[cfg(test)]
mod tests;

use api::{Api, Why, address};
use margo_player_engine::{emit, t, tries::Tries, vault::Vault};
use margo_player_trust::Trust;
use meter::Meter;
use serde::Deserialize;
use serde_json::{Value, json};
use shape::Flow;
use socket::{Heard, Socket};
use std::{
    collections::{BTreeSet, HashMap},
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    time::{Duration, Instant},
};

const VAULT: Vault = Vault("Margo - UniFi");
/// How long to sleep while nobody needs anything.
const IDLE: Duration = Duration::from_hours(1);

/// What wakes the thread.
enum News {
    App(Value),
    Socket(u64, Heard),
    /// Whether the internet answers.
    Reached(bool),
}

/// Leads the orders of the app to the console.
pub struct Door(Sender<News>);

impl Door {
    pub fn send(&self, order: Value) {
        // Without the thread there is nobody who could do it.
        let _ = self.0.send(News::App(order));
    }
}

/// The safe place for the address and the key.
#[derive(Clone, Copy)]
struct Store {
    /// An error means that the password store does not open.
    load: fn() -> Result<Option<String>, ()>,
    save: fn(&str),
    clear: fn(),
}

/// What tests do in their own way.
#[derive(Clone, Copy)]
struct Ways {
    store: Store,
    address: fn(&str) -> Option<String>,
    /// Whether the internet answers.
    reach: fn() -> bool,
    /// How long until the speed is read again.
    flow: Duration,
}

pub fn start() -> Door {
    let (tx, rx) = channel();
    let store = Store {
        load: || VAULT.load(),
        save: |text| {
            let _ = VAULT.save(text);
        },
        clear: || {
            let _ = VAULT.clear();
        },
    };
    let ways = Ways {
        store,
        address,
        reach: read::reach,
        flow: read::FLOW,
    };
    let mut worker = Worker::new(tx.clone(), ways, Box::new(tell));
    std::thread::spawn(move || worker.run(&rx));
    Door(tx)
}

fn tell(v: Value) {
    let _ = emit(v);
}

/// What the widgets on the screens need, as the app says it.
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
struct Wants {
    flow: bool,
    gear: bool,
    clients: bool,
    /// What each device does, and when it was heard last.
    traffic: bool,
    blocked: bool,
    /// The devices whose ports are shown.
    ports: Vec<String>,
    /// The device that is open.
    one: Option<String>,
    /// The WiFi for guests. An empty name lets Margo find it.
    wifi: Option<String>,
    cameras: bool,
    /// The cameras whose pictures are shown.
    stills: Vec<String>,
    events: bool,
    sensors: bool,
}

struct Worker {
    news: Sender<News>,
    ways: Ways,
    /// Tells the app something.
    tell: Box<dyn Fn(Value) + Send>,
    /// The attempt that the app is waiting for.
    attempt: u64,
    api: Option<Api>,
    /// The parts of the console that answer: the network, and cameras with sensors.
    parts: [bool; 2],
    ready: bool,
    wants: Wants,
    /// When something is to be done next.
    due: HashMap<&'static str, Instant>,
    /// What the app was told last, so that it only hears what changed.
    told: HashMap<&'static str, Value>,
    /// What the console was asked for and does not have.
    none: BTreeSet<&'static str>,
    tries: Tries,
    flow: Flow,
    /// When the internet did not answer for the first time, and whether somebody asks it now.
    missed: Option<i64>,
    asking: bool,
    /// The devices of the network, as the app knows them.
    gear: Vec<Value>,
    /// Their hardware addresses, and the place of each in that list.
    macs: HashMap<String, usize>,
    /// What each device sent and got so far, by its hardware address.
    meters: HashMap<String, Meter>,
    /// This computer, which must not lock itself out.
    me: Option<String>,
    line: Option<Socket>,
    /// How many lines were opened, so that each has a number of its own.
    opened: u64,
}

impl Worker {
    fn new(news: Sender<News>, ways: Ways, tell: Box<dyn Fn(Value) + Send>) -> Self {
        Self {
            news,
            ways,
            tell,
            attempt: 0,
            api: None,
            parts: [false; 2],
            ready: false,
            wants: Wants::default(),
            due: HashMap::new(),
            told: HashMap::new(),
            none: BTreeSet::new(),
            tries: Tries::default(),
            flow: Flow::default(),
            missed: None,
            asking: false,
            gear: Vec::new(),
            macs: HashMap::new(),
            meters: HashMap::new(),
            me: None,
            line: None,
            opened: 0,
        }
    }

    fn run(&mut self, news: &Receiver<News>) {
        loop {
            let next = self.due.values().min();
            let wait = next.map_or(IDLE, |at| at.saturating_duration_since(Instant::now()));
            match news.recv_timeout(wait) {
                Ok(News::App(m)) => self.order(&m),
                Ok(News::Socket(number, heard)) => self.hear(number, heard),
                Ok(News::Reached(yes)) => self.reached(yes),
                Err(RecvTimeoutError::Timeout) => self.work(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn say(&self, part: &str, v: Value) {
        let mut parts = json!({});
        parts[part] = v;
        (self.tell)(json!({"unifi":parts,"try":self.attempt}))
    }

    /// Tells the app about one part, if it changed.
    fn show(&mut self, part: &'static str, v: Value) {
        if self.told.get(part) != Some(&v) {
            self.say(part, v.clone());
            self.told.insert(part, v);
        }
    }

    fn state(&self, state: &str) {
        self.say("state", json!(state))
    }

    fn after(&mut self, what: &'static str, wait: Duration) {
        self.due.insert(what, Instant::now() + wait);
    }

    /// Whether something is to be done now. Then it is not any more.
    fn is_due(&mut self, what: &'static str) -> bool {
        let now = self.due.get(what).is_some_and(|at| *at <= Instant::now());
        if now {
            self.due.remove(what);
        }
        now
    }

    /// Lets go of the connection. The key stays in its place.
    fn rest(&mut self) {
        self.api = None;
        self.pause();
        self.told.clear();
        self.none.clear()
    }

    /// Nothing is read until the console answers again.
    fn pause(&mut self) {
        self.ready = false;
        self.due.clear();
        self.line = None;
        self.missed = None
    }

    /// Something failed. The rest of the work waits until the connection is back.
    fn failed(&mut self, why: Why) {
        match why {
            Why::Refused | Why::Changed => {
                self.rest();
                let new = why == Why::Changed;
                self.state(if new { "changed" } else { "refused" })
            }
            Why::Lost => {
                self.pause();
                let (wait, away) = self.tries.failed();
                self.state(if away { "stopped" } else { "lost" });
                self.after("enter", wait)
            }
            // One thing that a console does not know says nothing about the others.
            Why::Not => {}
        }
    }

    /// Does what is due, one thing after the other.
    fn work(&mut self) {
        if self.is_due("enter")
            && let Err(why) = self.enter()
        {
            self.failed(why)
        }
        if self.ready
            && let Err(why) = self.read()
        {
            self.failed(why)
        }
    }

    /// Finds out what the console is made of. Some only have cameras, others only a network.
    fn enter(&mut self) -> Result<(), Why> {
        let Some(api) = &mut self.api else {
            return Ok(());
        };
        let network = match api.network("/sites") {
            Ok(v) => {
                let site = shape::text(&v["data"][0]["id"]);
                site.clone_into(&mut api.site);
                let inner = shape::text(&v["data"][0]["internalReference"]);
                if api::is_id(inner) {
                    inner.clone_into(&mut api.inner)
                }
                !site.is_empty()
            }
            Err(Why::Not) => false,
            Err(why) => return Err(why),
        };
        let protect = match api.protect("/meta/info") {
            Ok(_) => true,
            // A key may count for the network alone.
            Err(Why::Not) => false,
            Err(_) if network => false,
            Err(why) => return Err(why),
        };
        if !network && !protect {
            self.rest();
            self.state("old");
            return Ok(());
        }
        let shown = json!({"address":api.base,"network":network,"protect":protect});
        self.parts = [network, protect];
        self.ready = true;
        self.tries.reset();
        self.show("console", shown);
        self.state("ready");
        self.look();
        Ok(())
    }

    fn begin(&mut self, api: Api) {
        self.rest();
        self.api = Some(api);
        self.tries.reset();
        self.after("enter", Duration::ZERO)
    }

    /// The address and key that were saved.
    fn kept(&self) -> Result<Option<Api>, ()> {
        let read = |saved: String| {
            let v: Value = serde_json::from_str(&saved).ok()?;
            let text = |key: &str| v[key].as_str().map(str::to_owned);
            // Written without one, it would trust whoever answers first.
            let trust = Trust::only(text("print")?);
            Some(Api::new(text("base")?, text("key")?, trust))
        };
        Ok((self.ways.store.load)()?.and_then(read))
    }

    fn order(&mut self, m: &Value) {
        let op = m["op"].as_str().unwrap_or_default();
        if matches!(op, "connect" | "open" | "close" | "forget") {
            self.attempt = m["try"].as_u64().unwrap_or_default()
        }
        if let Ok(wants) = Wants::deserialize(&m["wants"])
            && wants != self.wants
        {
            self.wants = wants;
            if self.ready {
                self.look()
            }
        }
        match op {
            "connect" => self.connect(m),
            "open" => match self.kept() {
                Ok(Some(api)) => self.begin(api),
                kept => {
                    self.rest();
                    self.state(if kept.is_err() { "locked" } else { "refused" })
                }
            },
            "close" => self.rest(),
            // The app added it, so it takes the place of the old one.
            "keep" => {
                if let Some(api) = &self.api {
                    let v = json!({"base":api.base,"key":api.key,"print":api.trust.print().unwrap_or_default()});
                    (self.ways.store.save)(&v.to_string())
                }
            }
            "forget" => {
                self.rest();
                (self.ways.store.clear)();
                self.flow = Flow::default();
                self.gear.clear();
                self.macs.clear();
                self.meters.clear();
                self.me = None
            }
            "wants" => {}
            _ if self.ready => self.act(op, m),
            // Whoever pressed a button should not wait for something that never happens.
            _ => self.refuse(m, t!("player-unifi-lost")),
        }
    }

    fn connect(&mut self, m: &Value) {
        self.rest();
        let host = m["host"].as_str().unwrap_or_default();
        let Some(base) = (self.ways.address)(host) else {
            return self.state("address");
        };
        let key = match m["key"].as_str().map(str::trim) {
            Some(key) if !key.is_empty() => Some(key.to_owned()),
            // Changing the address does not ask for the key again.
            _ => self.kept().ok().flatten().map(|api| api.key),
        };
        match key {
            Some(key) => self.begin(Api::new(base, key, Trust::default())),
            None => self.state("refused"),
        }
    }
}
