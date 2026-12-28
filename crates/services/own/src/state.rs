//! What came back from the addresses, and when to ask again. The settings window and the touch
//! display share it. Nothing of it is kept in a file.
use super::{Kept, kept::place, number};
use margo_services_player::ytm::Engine;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    io::Write,
    sync::{Arc, Mutex},
    time::Duration,
};

pub type Shared = Arc<Mutex<State>>;

/// The longest graph, in seconds.
const DAY: i64 = 24 * 3600;
/// So many are asked at the same time.
const MOST: usize = 3;
/// After nothing came back, it tries again after this, in seconds, and then later each time.
const AGAIN: i64 = 120;
/// Somebody who keeps touching a widget does not ask more often than this, in seconds.
const CALM: i64 = 10;
/// The player gives up before this.
const PATIENCE: Duration = Duration::from_secs(25);

/// Why there is no value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    /// Nobody answers at the address.
    Reach,
    /// It makes no sense.
    Address,
    /// It is not encrypted, and not at home.
    Plain,
    /// It needs a key, or another one.
    Refused,
    Missing,
    /// It wants to be asked less often.
    Often,
    /// Something is wrong at the other end.
    Broken,
    /// It sends on to another place.
    Moved,
    /// It is a page to read, not data.
    Page,
    Large,
    /// The key cannot be sent as it is.
    Key,
    /// The password store of the system does not open.
    Store,
}

impl Fault {
    /// How long to wait after it happened so many times. `every` is the usual time.
    fn pause(self, fails: u32, every: i64) -> i64 {
        let grown = |first: i64| first << fails.saturating_sub(1).min(8);
        match self {
            // Only the person here can change this.
            Self::Address | Self::Plain | Self::Key => i64::MAX,
            // The same, but a service may also be wrong for a while.
            Self::Refused | Self::Moved => DAY,
            Self::Often => grown(every * 2).min(DAY),
            _ => grown(AGAIN).min(every),
        }
    }

    fn named(name: &str) -> Self {
        match name {
            "address" => Self::Address,
            "plain" => Self::Plain,
            "refused" => Self::Refused,
            "missing" => Self::Missing,
            "often" => Self::Often,
            "broken" => Self::Broken,
            "moved" => Self::Moved,
            "page" => Self::Page,
            "large" => Self::Large,
            "key" => Self::Key,
            "store" => Self::Store,
            _ => Self::Reach,
        }
    }
}

/// The value at one time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point {
    pub at: i64,
    pub number: f64,
}

/// One address. Several widgets can show something of its answer.
#[derive(Default)]
struct Source {
    answer: Option<Value>,
    /// When it came.
    got: i64,
    fault: Option<Fault>,
    /// How often that happened since there was a value.
    fails: u32,
    /// Somebody touched a widget to ask for something newer.
    touched: bool,
    /// When it was asked last.
    asked: i64,
    busy: bool,
    /// Whether the password store has a key for it.
    key: bool,
    /// A key that somebody just typed. An empty one takes the old one out.
    typed: Option<String>,
}

/// What a graph needs to know of one widget.
#[derive(Default)]
struct Past {
    address: String,
    value: String,
    points: Vec<Point>,
}

#[derive(Default)]
pub struct State {
    sources: HashMap<String, Source>,
    past: HashMap<u64, Past>,
    /// Widgets that show their graph because somebody touched them.
    turned: HashSet<u64>,
    /// Made-up answers for a picture. Nothing replaces them.
    pub posed: bool,
}

impl State {
    pub fn answer(&self, address: &str) -> Option<&Value> {
        self.sources.get(address)?.answer.as_ref()
    }

    /// The chosen value. None while nothing came, or when the answer has it no more.
    pub fn value(&self, kept: &Kept) -> Option<&Value> {
        self.answer(&kept.address)?.pointer(kept.value.as_deref()?)
    }

    pub fn fault(&self, address: &str) -> Option<Fault> {
        self.sources.get(address)?.fault
    }

    /// When the answer came. None when there is none.
    pub fn got(&self, address: &str) -> Option<i64> {
        let source = self.sources.get(address)?;
        source.answer.as_ref().map(|_| source.got)
    }

    /// Whether the first answer is on its way.
    pub fn waits(&self, address: &str) -> bool {
        let source = self.sources.get(address);
        source.is_none_or(|s| s.answer.is_none() && s.fault.is_none())
    }

    pub fn busy(&self, address: &str) -> bool {
        self.sources.get(address).is_some_and(|s| s.busy)
    }

    /// Whether somebody waits for the answer to a touch.
    pub fn asks(&self, address: &str) -> bool {
        self.sources.get(address).is_some_and(|s| s.touched)
    }

    pub fn has_key(&self, address: &str) -> bool {
        self.sources.get(address).is_some_and(|s| s.key)
    }

    pub fn points(&self, id: u64) -> &[Point] {
        self.past.get(&id).map_or(&[], |past| &past.points)
    }

    /// Whether a widget shows its graph instead of its usual look.
    pub fn turned(&self, id: u64) -> bool {
        self.turned.contains(&id)
    }

    /// Somebody touched a widget: it turns, and asks for something newer.
    pub fn touch(&mut self, id: u64, address: &str, now: i64) {
        if !self.turned.remove(&id) {
            self.turned.insert(id);
        }
        if let Some(source) = self.sources.get_mut(address)
            && now - source.asked >= CALM
        {
            source.asked = 0;
            source.touched = true
        }
    }

    /// Asks soon, whenever it was asked last. A key goes to the password store first.
    pub fn renew(&mut self, address: &str, key: Option<String>) {
        let source = self.sources.entry(address.into()).or_default();
        source.asked = 0;
        source.fault = None;
        source.fails = 0;
        if key.is_some() {
            source.typed = key
        }
    }

    /// The addresses to ask now. `wanted` are the widgets on screen.
    fn plan(&mut self, wanted: &[(u64, Kept)], now: i64) -> Vec<(String, Option<String>)> {
        let mut going = self.sources.values().filter(|s| s.busy).count();
        let mut orders = Vec::new();
        for (id, kept) in wanted.iter().filter(|(_, kept)| !kept.address.is_empty()) {
            self.follow(*id, kept);
            let source = self.sources.entry(kept.address.clone()).or_default();
            let every = i64::from(kept.every) * 60;
            let every = source.fault.map_or(every, |f| f.pause(source.fails, every));
            // A clock that was set back must not stop it for hours.
            let asked = source.asked != 0 && now >= source.asked;
            let waits = asked && now - source.asked < every;
            if source.busy || waits || going >= MOST {
                continue;
            }
            going += 1;
            source.busy = true;
            source.asked = now;
            orders.push((kept.address.clone(), source.typed.take()))
        }
        orders
    }

    /// A graph starts again when it shows something else.
    fn follow(&mut self, id: u64, kept: &Kept) {
        let value = kept.value.as_deref().unwrap_or_default();
        let past = self.past.entry(id).or_default();
        if past.address == kept.address && past.value == value {
            return;
        }
        *past = Past {
            address: kept.address.clone(),
            value: value.into(),
            points: Vec::new(),
        };
        if let Some(source) = self.sources.get(&kept.address)
            && let Some(answer) = &source.answer
        {
            past.add(answer, source.got)
        }
    }

    fn receive(&mut self, address: &str, said: &Value, now: i64) {
        let source = self.sources.entry(address.into()).or_default();
        source.busy = false;
        source.touched = false;
        source.key = said["key"] == true;
        let Some(value) = said.get("value") else {
            let name = said["fault"].as_str().unwrap_or_default();
            source.fault = Some(Fault::named(name));
            source.fails += 1;
            return;
        };
        source.fault = None;
        source.fails = 0;
        source.got = now;
        source.answer = Some(value.clone());
        for past in self.past.values_mut().filter(|p| p.address == address) {
            past.add(value, now)
        }
    }

    /// Shows this as the answer of an address, and never asks for a real one.
    pub fn pose(&mut self, address: &str, answer: Value, now: i64) {
        self.posed = true;
        self.receive(address, &json!({"value": answer}), now)
    }

    /// Shows this as why an address has no answer.
    pub fn pose_fault(&mut self, address: &str, name: &str) {
        self.posed = true;
        self.receive(address, &json!({"fault": name}), 0)
    }

    /// Shows these as the graph of a widget.
    pub fn pose_points(&mut self, id: u64, kept: &Kept, points: Vec<Point>) {
        self.follow(id, kept);
        if let Some(past) = self.past.get_mut(&id) {
            past.points = points
        }
    }
}

impl Past {
    fn add(&mut self, answer: &Value, now: i64) {
        self.points.retain(|p| p.at > now - DAY && p.at < now);
        if let Some(number) = answer.pointer(&self.value).and_then(number) {
            self.points.push(Point { at: now, number })
        }
    }
}

/// Looks whether an address has to be asked, once a second. `wanted` are the widgets on screen.
pub fn watch(state: &Shared, wanted: &[(u64, Kept)], now: fn() -> i64) {
    let mut open = state.lock().unwrap();
    if open.posed {
        return;
    }
    for (address, key) in open.plan(wanted, now()) {
        let state = state.clone();
        std::thread::spawn(move || {
            let said = ask(&address, key).unwrap_or_default();
            state.lock().unwrap().receive(&address, &said, now())
        });
    }
}

/// None when the player did not answer.
fn ask(address: &str, key: Option<String>) -> Option<Value> {
    // Tests must not reach the internet or the password store.
    if cfg!(any(test, feature = "testing")) {
        return None;
    }
    let mut order = json!({"address": address});
    if let Some(key) = key.filter(|_| place(address).is_some()) {
        order["key"] = json!(key)
    }
    let mut engine = Engine::launch("own", ["--own"]).ok()?;
    writeln!(engine.input, "{order}").ok()?;
    engine.input.flush().ok()?;
    engine.events.recv_timeout(PATIENCE).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "https://a.com";

    fn kept(value: &str) -> Kept {
        Kept {
            address: AT.into(),
            value: Some(value.into()),
            ..Kept::default()
        }
    }

    fn told(answer: Value) -> Value {
        json!({"value": answer, "key": false})
    }

    #[test]
    fn one_question_serves_all_widgets_of_an_address() {
        let mut state = State::default();
        let wanted = [(1, kept("/a")), (2, kept("/b"))];
        assert_eq!(state.plan(&wanted, 1000).len(), 1);
        state.receive(AT, &told(json!({"a": 1, "b": "two"})), 1001);
        assert_eq!(state.value(&wanted[0].1), Some(&json!(1)));
        assert_eq!(state.value(&wanted[1].1), Some(&json!("two")));
        assert_eq!([1, 2].map(|id| state.points(id).len()), [1, 0]);
        // Ten minutes is the usual time.
        assert_eq!(state.plan(&wanted, 1500).len(), 0);
        assert_eq!(state.plan(&wanted, 1600).len(), 1);
    }

    #[test]
    fn the_last_value_stays_when_nothing_comes_back() {
        let mut state = State::default();
        let wanted = [(1, kept("/a"))];
        state.plan(&wanted, 1000);
        state.receive(AT, &told(json!({"a": 1})), 1000);
        state.receive(AT, &Value::Null, 1600);
        assert_eq!(state.fault(AT), Some(Fault::Reach));
        assert_eq!(state.got(AT), Some(1000));
        assert!(state.value(&wanted[0].1).is_some());
        // It tries again sooner than usual.
        assert_eq!(state.plan(&wanted, 1000 + AGAIN).len(), 1);
    }

    #[test]
    fn the_tries_get_fewer() {
        let mut state = State::default();
        let wanted = [(1, kept("/a"))];
        let mut now = 1_000_000;
        // Ten minutes is the usual time.
        for rest in [120, 240, 480, 600, 600] {
            assert_eq!(state.plan(&wanted, now).len(), 1);
            state.receive(AT, &json!({"fault": "broken"}), now);
            assert_eq!(state.plan(&wanted, now + rest - 1).len(), 0);
            now += rest
        }
        // A wrong key does not get right by itself.
        assert_eq!(state.plan(&wanted, now).len(), 1);
        state.receive(AT, &json!({"fault": "refused"}), now);
        assert_eq!(state.plan(&wanted, now + 3600).len(), 0);
        state.touch(1, AT, now + 3600);
        assert!(state.asks(AT));
        assert_eq!(state.plan(&wanted, now + 3600).len(), 1);
        state.receive(AT, &told(json!({"a": 1})), now + 3601);
        assert!(!state.asks(AT));
    }

    #[test]
    fn a_typed_key_is_sent_once() {
        let mut state = State::default();
        let wanted = [(1, kept("/a"))];
        state.plan(&wanted, 1000);
        state.receive(AT, &json!({"fault": "refused"}), 1000);
        state.renew(AT, Some("abc".into()));
        let orders = state.plan(&wanted, 1001);
        assert_eq!(orders, [(AT.to_owned(), Some("abc".to_owned()))]);
        state.receive(AT, &json!({"value": 1, "key": true}), 1002);
        assert!(state.has_key(AT));
        assert_eq!(state.plan(&wanted, 2000), [(AT.to_owned(), None)]);
    }

    #[test]
    fn a_graph_is_about_one_value() {
        let mut state = State::default();
        state.plan(&[(1, kept("/a"))], 1000);
        state.receive(AT, &told(json!({"a": 1, "b": 5})), 1000);
        state.receive(AT, &told(json!({"a": 2, "b": 6})), 1600);
        assert_eq!(state.points(1).len(), 2);
        state.plan(&[(1, kept("/b"))], 1601);
        let point = Point {
            at: 1600,
            number: 6.,
        };
        assert_eq!(state.points(1), [point]);
        // Yesterday is forgotten.
        state.receive(AT, &told(json!({"b": 7})), 1600 + DAY);
        assert_eq!(state.points(1).len(), 1);
    }

    #[test]
    fn a_touch_turns_it_and_asks_again() {
        let mut state = State::default();
        let wanted = [(1, kept("/a"))];
        state.plan(&wanted, 1000);
        state.receive(AT, &told(json!({"a": 1})), 1001);
        state.touch(1, AT, 1005);
        assert!(state.turned(1));
        assert_eq!(state.plan(&wanted, 1005).len(), 0);
        state.touch(1, AT, 1020);
        assert!(!state.turned(1));
        assert_eq!(state.plan(&wanted, 1020).len(), 1);
    }

    #[test]
    fn only_a_few_are_asked_together() {
        let mut state = State::default();
        let wanted: Vec<_> = (0..9)
            .map(|i| {
                let mut kept = kept("/a");
                kept.address = format!("https://a.com/{i}");
                (i, kept)
            })
            .collect();
        assert_eq!(state.plan(&wanted, 1000).len(), MOST);
        assert_eq!(state.plan(&wanted, 1001).len(), 0);
    }
}
