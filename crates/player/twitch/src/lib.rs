//! Talks to Twitch for the app: signs in, reads what the widgets on the screens need, and does
//! what their buttons ask for. The permission stays in the credential store of the system.
mod api;
mod feed;
mod orders;
mod read;
mod socket;
#[cfg(test)]
mod tests;
mod topics;

use api::{Api, Code, Places, Store, Why};
use feed::Feed;
use margo_player_engine::{emit, tries::Tries, vault::Vault};
use serde::Deserialize;
use serde_json::{Value, json};
use socket::Heard;
use std::{
    collections::{HashMap, HashSet},
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    time::{Duration, Instant},
};
use topics::Line;

const VAULT: Vault = Vault("Margo - Twitch");
/// How long to sleep while nobody needs anything.
const IDLE: Duration = Duration::from_hours(1);

/// What wakes the thread.
enum News {
    App(Value),
    Socket(u64, Heard),
}

/// Leads the orders of the app to Twitch.
pub struct Door(Sender<News>);

impl Door {
    pub fn send(&self, order: Value) {
        // Without the thread there is nobody who could do it.
        let _ = self.0.send(News::App(order));
    }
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
    let mut worker = Worker::new(tx.clone(), Places::default(), store, Box::new(tell));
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
    live: bool,
    mine: bool,
    events: bool,
    ask: bool,
    ads: bool,
    chats: Vec<String>,
    ones: Vec<String>,
}

#[derive(Clone, Default)]
struct Me {
    id: String,
    login: String,
    partner: bool,
}

struct Worker {
    news: Sender<News>,
    places: Places,
    store: Store,
    /// Tells the app something.
    tell: Box<dyn Fn(Value) + Send>,
    /// The attempt that the app is waiting for.
    attempt: u64,
    api: Option<Api>,
    /// Whether the app wants a connection.
    on: bool,
    wants: Wants,
    /// The person is asked to agree on the page of Twitch.
    code: Option<Code>,
    /// Known while the permission counts.
    me: Option<Me>,
    /// When something is to be done next.
    due: HashMap<&'static str, Instant>,
    /// What the app was told last, so that it only hears what changed.
    told: HashMap<&'static str, Value>,
    tries: Tries,
    feed: Feed,
    line: Line,
    /// How many lines were opened, so that each has a number of its own.
    opened: u64,
    /// Channels by their name in addresses. Those that do not exist are empty.
    known: HashMap<String, Value>,
    /// The next planned stream of channels that are not live.
    plans: HashMap<String, (Instant, Value)>,
    follows: u64,
    /// When they were counted. Not in `due`, where only what is always taken may wait: anything
    /// that stays there would keep the worker awake.
    counted: Option<Instant>,
    /// The channels whose pictures were loaded.
    faces: HashSet<String>,
}

impl Worker {
    fn new(
        news: Sender<News>,
        places: Places,
        store: Store,
        tell: Box<dyn Fn(Value) + Send>,
    ) -> Self {
        Self {
            news,
            places,
            store,
            tell,
            attempt: 0,
            api: None,
            on: false,
            wants: Wants::default(),
            code: None,
            me: None,
            due: HashMap::new(),
            told: HashMap::new(),
            tries: Tries::default(),
            feed: Feed::default(),
            line: Line::default(),
            opened: 0,
            known: HashMap::new(),
            plans: HashMap::new(),
            follows: 0,
            counted: None,
            faces: HashSet::new(),
        }
    }

    fn run(&mut self, news: &Receiver<News>) {
        loop {
            let next = self.due.values().min();
            let wait = next.map_or(IDLE, |at| at.saturating_duration_since(Instant::now()));
            match news.recv_timeout(wait) {
                Ok(News::App(m)) => self.order(&m),
                Ok(News::Socket(number, heard)) => self.hear(number, heard),
                Err(RecvTimeoutError::Timeout) => self.work(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn say(&self, part: &str, v: Value) {
        let mut parts = json!({});
        parts[part] = v;
        (self.tell)(json!({"twitch":parts,"try":self.attempt}))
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

    fn soon(&mut self, what: &'static str) {
        self.after(what, Duration::ZERO)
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

    /// Lets go of the connection. The permission stays.
    fn rest(&mut self) {
        self.on = false;
        self.code = None;
        self.me = None;
        self.due.clear();
        self.told.clear();
        self.line = Line::default()
    }

    fn begin(&mut self) {
        self.on = true;
        self.tries.reset();
        self.soon("enter")
    }

    /// Something failed. The rest of the work waits until the connection is back.
    fn failed(&mut self, why: Why) {
        match why {
            Why::Expired => {
                self.rest();
                self.state("expired")
            }
            Why::Offline => {
                self.me = None;
                self.due.clear();
                self.line = Line::default();
                let (wait, away) = self.tries.failed();
                self.state(if away { "stopped" } else { "lost" });
                self.after("enter", wait)
            }
            // One thing that Twitch does not allow says nothing about the others.
            Why::Refused(..) => {}
        }
    }

    /// Does what is due, one thing after the other.
    fn work(&mut self) {
        if self.is_due("code") {
            self.ask_code()
        }
        if self.is_due("enter")
            && self.on
            && let Err(why) = self.enter()
        {
            self.failed(why)
        }
        if self.me.is_none() {
            return;
        }
        if let Err(why) = self.read() {
            self.failed(why)
        }
    }

    /// Whether the person agreed on the page of Twitch.
    fn ask_code(&mut self) {
        let (Some(api), Some(code)) = (&mut self.api, &self.code) else {
            return;
        };
        let state = match api.agreed(code) {
            Ok(true) => {
                self.code = None;
                self.begin();
                return;
            }
            _ if code.until <= Instant::now() => "late",
            Ok(false) | Err(Why::Offline) => {
                let wait = code.every;
                self.after("code", wait);
                return;
            }
            Err(_) => "denied",
        };
        self.rest();
        self.state(state)
    }

    /// Checks the permission and finds out who the person is.
    fn enter(&mut self) -> Result<(), Why> {
        let api = self.api.as_mut().ok_or(Why::Expired)?;
        api.valid()?;
        let v = api.get("users", &[])?;
        let user = &v["data"][0];
        let text = |key: &str| user[key].as_str().unwrap_or_default().to_owned();
        let me = Me {
            id: text("id"),
            login: text("login"),
            partner: !text("broadcaster_type").is_empty(),
        };
        if me.id.is_empty() {
            return Err(Why::Offline);
        }
        let shown =
            json!({"id":me.id,"login":me.login,"name":text("display_name"),"partner":me.partner});
        self.known.insert(me.login.clone(), user.clone());
        self.me = Some(me);
        self.show("me", shown);
        self.state("ready");
        self.after("valid", Duration::from_hours(1));
        self.look();
        Ok(())
    }

    /// Everything that is shown is read now.
    fn look(&mut self) {
        for what in [
            "live", "channels", "mine", "events", "ask", "ads", "topics", "tidy",
        ] {
            self.soon(what)
        }
    }

    fn order(&mut self, m: &Value) {
        if let Some(app) = m["app"].as_str()
            && self.api.is_none()
        {
            self.api = Some(Api::new(app, self.places.clone(), self.store))
        }
        let op = m["op"].as_str().unwrap_or_default();
        if matches!(op, "connect" | "open" | "close" | "forget") {
            self.attempt = m["try"].as_u64().unwrap_or_default()
        }
        if let Ok(wants) = Wants::deserialize(&m["wants"])
            && wants != self.wants
        {
            self.wants = wants;
            if self.me.is_some() {
                self.look()
            }
        }
        match op {
            "connect" => self.connect(),
            "open" => {
                self.rest();
                match self.api.as_mut().map(Api::signed_in) {
                    Some(Ok(true)) => self.begin(),
                    Some(Err(())) => self.state("locked"),
                    _ => self.state("expired"),
                }
            }
            "close" => self.rest(),
            "forget" => {
                self.rest();
                if let Some(api) = &mut self.api {
                    api.forget()
                }
                self.feed = Feed::default();
                self.known.clear();
                self.plans.clear();
                self.follows = 0;
                self.counted = None
            }
            "wants" => {}
            _ if self.me.is_some() => {
                if let Err(why) = self.act(op, m) {
                    self.explain(&why);
                    self.failed(why)
                }
            }
            // Whoever pressed a button should not wait for something that never happens.
            _ => self.explain(&Why::Offline),
        }
    }

    fn connect(&mut self) {
        self.rest();
        let Some(api) = &self.api else {
            return;
        };
        match api.code() {
            Ok(code) => {
                let part = json!({"state":"code","code":code.user,"link":code.link});
                (self.tell)(json!({"twitch":part,"try":self.attempt}));
                self.after("code", code.every);
                self.code = Some(code)
            }
            Err(Why::Offline) => self.state("lost"),
            Err(_) => self.state("denied"),
        }
    }
}
