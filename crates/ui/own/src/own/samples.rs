//! Made-up answers, for pictures and tests.
use super::*;
use serde_json::{Value, json};

const BRIDGE: &str = "https://api.example.com/bridge/now.json";

fn answer() -> Value {
    json!({
        "station": t!("own-sample-place"),
        "updated": "2026-12-27T20:40:00Z",
        "wind": {"speed": 72, "gusts": 88, "direction": t!("own-sample-west")},
        "open": true,
        "lanes": [{"to": "Malmö", "minutes": 11}, {"to": "København", "minutes": 14}],
    })
}

fn kept(look: Look, value: &str, name: &str, unit: &str) -> Kept {
    Kept {
        address: BRIDGE.into(),
        value: Some(value.into()),
        look,
        name: name.into(),
        unit: unit.into(),
        ..Kept::default()
    }
}

fn wind(look: Look) -> Kept {
    kept(look, "/wind/speed", t!("own-sample-wind"), "km/h")
}

/// Seven hours of wind that grows.
fn hours(now: i64) -> Vec<Point> {
    let point = |i: i64| {
        let t = i as f64 / 42.;
        let wave = (t * 21.).sin() * 5. + (t * 55.).sin() * 2.5;
        let number = if i == 42 {
            72.
        } else {
            (38. + 32. * t * t + wave).round()
        };
        let at = now - (42 - i) * 600;
        Point { at, number }
    };
    (0..=42).map(point).collect()
}

/// The widget in the library, which belongs to no screen.
pub fn library(now: i64) -> (State, Kept) {
    let (mut state, kept) = (State::default(), wind(Look::Graph));
    state.pose(BRIDGE, answer(), now);
    state.pose_points(0, &kept, hours(now));
    (state, kept)
}

/// Shows these widgets, each with what it is made of.
pub fn with(s: &mut Deck, all: Vec<([i32; 4], Kept)>) {
    s.layouts[0].clear();
    s.page = 0;
    for ([x, y, w, h], kept) in all {
        let r = layout::placed(kinds::OWN, x, y, w, h);
        s.layouts[0].push(r);
        s.work.set(r.id, kept.write(), 0)
    }
    let widgets = s.layouts[0].clone();
    for r in widgets {
        pose(s, r)
    }
}

fn lane() -> Kept {
    let name = t!("own-sample-drive");
    let mut kept = kept(Look::Ring, "/lanes/0/minutes", name, "min");
    kept.high = 30.;
    kept
}

fn station() -> Kept {
    kept(Look::Text, "/station", t!("own-sample-bridge"), "")
}

/// The usual made-up answer. A widget that was not made yet shows one of the four looks.
pub fn pose(s: &Deck, r: layout::Widget) {
    if s.work.config(r.id).is_none() {
        let kept = match r.mode {
            0 => wind(Look::Graph),
            1 => lane(),
            2 => wind(Look::Number),
            _ => station(),
        };
        s.work.set(r.id, kept.write(), 0)
    }
    let mut state = s.own.lock().unwrap();
    state.pose(BRIDGE, answer(), now());
    state.pose_points(r.id, &read(s, r.id), hours(now()))
}

/// The four looks beside each other.
pub fn whole(s: &mut Deck) {
    let all = vec![
        ([0, 0, 22, 12], wind(Look::Graph)),
        ([22, 0, 12, 12], lane()),
        ([34, 0, 14, 6], wind(Look::Number)),
        ([34, 6, 14, 6], station()),
    ];
    with(s, all)
}

const SIZES: [[i32; 4]; 8] = [
    [0, 0, 24, 6],
    [0, 6, 14, 6],
    [14, 6, 10, 6],
    [24, 0, 12, 12],
    [36, 0, 12, 4],
    [36, 4, 6, 4],
    [42, 4, 6, 8],
    [36, 8, 6, 4],
];

fn sizes(s: &mut Deck, kept: &Kept) {
    with(s, SIZES.map(|area| (area, kept.clone())).into())
}

pub fn graphs(s: &mut Deck) {
    sizes(s, &wind(Look::Graph))
}

pub fn rings(s: &mut Deck) {
    sizes(s, &wind(Look::Ring))
}

pub fn numbers(s: &mut Deck) {
    sizes(s, &wind(Look::Number))
}

pub fn texts(s: &mut Deck) {
    sizes(s, &station())
}

/// Rings that somebody touched.
pub fn turned(s: &mut Deck) {
    rings(s);
    let mut state = s.own.lock().unwrap();
    for r in &s.layouts[0] {
        state.touch(r.id, BRIDGE, now())
    }
}

/// Before anybody typed an address.
pub fn empty(s: &mut Deck) {
    sizes(s, &Kept::default())
}

/// The service wants a key.
pub fn refused(s: &mut Deck) {
    sizes(s, &wind(Look::Number));
    let mut state = State::default();
    state.pose_fault(BRIDGE, "refused");
    *s.own.lock().unwrap() = state
}

/// The last answer is from before.
pub fn old(s: &mut Deck) {
    graphs(s);
    s.own.lock().unwrap().pose_fault(BRIDGE, "reach")
}

pub fn settings_scene(s: &mut Deck) {
    whole(s);
    s.panel = 2;
    layout::select(s, 0)
}

/// The settings before anything was made.
pub fn start_scene(s: &mut Deck) {
    empty(s);
    s.panel = 2;
    layout::select(s, 0)
}
