//! Made-up answers, for pictures and tests.
use super::*;

/// The usual made-up evening, wherever the widgets are.
pub fn pose(s: &Deck) {
    *s.lag.lock().unwrap() = State::sample(now())
}

/// Shows this in widgets of these sizes. Nobody asks for real answers then.
pub fn with(s: &mut Deck, state: State, places: &[[i32; 4]]) {
    *s.lag.lock().unwrap() = state;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::LAG, *x, *y, *w, *h);
    s.layouts[0] = places.iter().map(place).collect();
    s.page = 0
}

const WHOLE: [[i32; 4]; 1] = [[0, 0, 48, 12]];
const HALVES: [[i32; 4]; 2] = [[0, 0, 24, 12], [24, 0, 24, 12]];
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

/// In the whole screen.
pub fn whole(s: &mut Deck) {
    with(s, State::sample(now()), &WHOLE)
}

fn an_hour(s: &mut Deck) {
    s.lag.lock().unwrap().hour = true
}

pub fn hour(s: &mut Deck) {
    whole(s);
    an_hour(s)
}

pub fn sizes(s: &mut Deck) {
    with(s, State::sample(now()), &SIZES)
}

pub fn hour_sizes(s: &mut Deck) {
    sizes(s);
    an_hour(s)
}

pub fn fine(s: &mut Deck) {
    with(s, State::fine(now()), &HALVES)
}

/// A WiFi that loses answers.
pub fn home(s: &mut Deck) {
    let state = State::made(now(), "", |i, _| {
        let some = |took| (i % 7 != 0).then_some(took);
        [some(14.), some(24.), some(31.)]
    });
    with(s, state.over(false, now()), &HALVES)
}

/// A VPN that takes long.
pub fn vpn(s: &mut Deck) {
    let state = State::made(now(), "", |_, _| [Some(0.6), Some(168.), Some(181.)]);
    with(s, state.over(true, now()), &HALVES)
}

/// Neither the router nor the server ever answers.
pub fn quiet(s: &mut Deck) {
    let state = State::made(now(), "eu-central-1.game.example.com", |_, _| {
        [Some(1.), Some(9.), None]
    });
    with(s, state.quiet(now()), &HALVES)
}

pub fn offline(s: &mut Deck) {
    with(s, State::offline(now()), &HALVES)
}

/// The programs that measure are not installed.
pub fn helpless(s: &mut Deck) {
    with(s, State::helpless(now()), &SIZES)
}

/// The first answers are on their way.
pub fn soon(s: &mut Deck) {
    with(s, State::soon(), &SIZES)
}

pub fn settings_scene(s: &mut Deck) {
    whole(s);
    s.panel = 2;
    layout::select(s, 0)
}
