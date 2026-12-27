//! Made-up weather, for pictures and tests.
use super::*;

/// The usual made-up weather, wherever the widgets are.
pub fn pose(s: &Deck) {
    let mut state = s.rain.lock().unwrap();
    *state = State::sample(now());
    state.posed = true
}

/// Shows this weather in widgets of these sizes. Nobody asks for a real forecast then.
pub fn with(s: &mut Deck, mut state: State, places: &[[i32; 4]]) {
    state.posed = true;
    *s.rain.lock().unwrap() = state;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::RAIN, *x, *y, *w, *h);
    s.layouts[0] = places.iter().map(place).collect();
    s.page = 0
}

/// In the whole screen.
pub fn whole(s: &mut Deck) {
    with(s, State::sample(now()), &[[0, 0, 48, 12]])
}

pub fn sizes(s: &mut Deck) {
    let places = [
        [0, 0, 24, 6],
        [0, 6, 14, 6],
        [14, 6, 10, 6],
        [24, 0, 12, 12],
        [36, 0, 12, 4],
        [36, 4, 6, 4],
        [42, 4, 6, 6],
        [36, 8, 6, 4],
    ];
    with(s, State::sample(now()), &places)
}

/// Somebody touched the button.
pub fn asked(s: &mut Deck) {
    sizes(s);
    s.rain.lock().unwrap().toggle(now())
}

/// It rains and does not stop.
pub fn wet(s: &mut Deck) {
    let rates: Vec<f32> = (0..24).map(|i| 1.5 + (i % 7) as f32 * 0.9).collect();
    let places = [[0, 0, 26, 7], [26, 0, 14, 6], [40, 0, 8, 5], [0, 7, 48, 4]];
    with(s, State::sampled(now(), &rates), &places)
}

pub fn dry(s: &mut Deck) {
    let places = [[0, 0, 26, 12], [26, 0, 14, 6], [26, 6, 8, 6], [40, 0, 8, 4]];
    with(s, State::sampled(now(), &[0.; 24]), &places)
}

const NOTHING: [[i32; 4]; 3] = [[0, 0, 24, 12], [24, 0, 12, 6], [36, 0, 6, 4]];

pub fn silent(s: &mut Deck) {
    with(s, State::silent(now()), &NOTHING)
}

/// The first forecast is on its way.
pub fn soon(s: &mut Deck) {
    with(s, State::soon(), &NOTHING)
}

pub fn no_place(s: &mut Deck) {
    with(s, State::default(), &NOTHING)
}

/// The card that tells it.
pub fn telling(s: &mut Deck) {
    // Asked a quarter of an hour ago, so the rain is ten minutes away.
    let before = now() - 900;
    let mut state = State::sample(before);
    state.toggle(before);
    state.remind(now());
    with(s, state, &[[0, 0, 24, 12], [24, 6, 24, 6]])
}

pub fn settings(s: &mut Deck) {
    sizes(s);
    s.panel = 2;
    layout::select(s, 0)
}
