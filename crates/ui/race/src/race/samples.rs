//! Made-up races, for pictures and tests.
use super::*;

/// The usual made-up race, wherever the widgets are.
pub fn pose(s: &Deck) {
    *s.race.lock().unwrap() = State::sample()
}

/// Shows this in widgets of these sizes. Nobody listens to a real game then.
pub fn with(s: &mut Deck, state: State, places: &[[i32; 4]]) {
    *s.race.lock().unwrap() = state;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::RACE, *x, *y, *w, *h);
    s.layouts[0] = places.iter().map(place).collect();
    s.page = 0
}

const WHOLE: [[i32; 4]; 1] = [[0, 0, 48, 12]];
const HALVES: [[i32; 4]; 2] = [[0, 0, 24, 12], [24, 0, 24, 12]];
const SIZES: [[i32; 4]; 7] = [
    [0, 0, 24, 6],
    [0, 6, 14, 6],
    [14, 6, 10, 6],
    [24, 0, 12, 12],
    [36, 0, 12, 6],
    [36, 6, 6, 6],
    [42, 6, 6, 6],
];

fn turned(s: &mut Deck) {
    s.race.lock().unwrap().tyres = true
}

pub fn whole(s: &mut Deck) {
    with(s, State::sample(), &WHOLE)
}

pub fn tyres(s: &mut Deck) {
    whole(s);
    turned(s)
}

pub fn sizes(s: &mut Deck) {
    with(s, State::sample(), &SIZES)
}

pub fn tyre_sizes(s: &mut Deck) {
    sizes(s);
    turned(s)
}

pub fn slower(s: &mut Deck) {
    with(s, State::slower(), &HALVES)
}

/// The first lap of a time trial.
pub fn first(s: &mut Deck) {
    with(s, State::first(), &WHOLE)
}

/// No game sends anything.
pub fn waiting(s: &mut Deck) {
    with(s, State::waiting(), &SIZES)
}

/// Another program listens in the place of Margo.
pub fn taken(s: &mut Deck) {
    with(s, State::taken(), &HALVES)
}

pub fn settings_scene(s: &mut Deck) {
    whole(s);
    s.panel = 2;
    layout::select(s, 0)
}
