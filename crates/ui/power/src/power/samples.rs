//! Made-up prices, for pictures and tests.
use super::*;
use margo_ui_kit::power::{Choice, Fees};

/// The usual made-up prices, wherever the widgets are.
pub fn pose(s: &Deck) {
    let mut state = s.power.lock().unwrap();
    *state = State::sample(now());
    state.posed = true
}

/// Shows these prices in widgets of these sizes. Nobody asks for real ones then.
pub fn with(s: &mut Deck, mut state: State, places: &[[i32; 4]]) {
    state.posed = true;
    *s.power.lock().unwrap() = state;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::POWER, *x, *y, *w, *h);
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
        [42, 4, 6, 8],
        [36, 8, 6, 4],
    ];
    with(s, State::sample(now()), &places)
}

/// Low and wide ones, and high and narrow ones. Somebody asked to be told.
pub fn low(s: &mut Deck) {
    let places = [
        [0, 0, 30, 4],
        [0, 4, 18, 4],
        [0, 8, 24, 4],
        [30, 0, 6, 12],
        [36, 0, 12, 12],
    ];
    with(s, State::sample(now()), &places);
    s.power.lock().unwrap().toggle(now())
}

/// The longest texts: only transport is in the price, and the best time is tomorrow.
pub fn far(s: &mut Deck) {
    sizes(s);
    let price = |i: i32| 0.4 + f64::from((i - 20).abs()) * 0.1;
    let prices: Vec<f64> = (0..30).map(price).collect();
    let mut state = State::sampled(now(), 3600, &prices);
    state.keep(|kept| {
        kept.fees = Fees {
            currency: "DKK".into(),
            add: 0.8,
            tax: 0.,
        }
    });
    state.posed = true;
    *s.power.lock().unwrap() = state
}

/// Somebody touched the button.
pub fn asked(s: &mut Deck) {
    whole(s);
    s.power.lock().unwrap().toggle(now())
}

/// A sunny day with prices below zero, each for a quarter of an hour, and nothing added.
pub fn below(s: &mut Deck) {
    let price = |i: i32| {
        let away = f64::from((i - 40).abs()) / 40.;
        (away * 0.21 - 0.06) + f64::from(i % 3) * 0.004
    };
    let prices: Vec<f64> = (0..100).map(price).collect();
    let state = State::priced("DE", now(), 900, &prices);
    with(s, state, &[[0, 0, 30, 12], [30, 0, 18, 12]])
}

const NOTHING: [[i32; 4]; 3] = [[0, 0, 24, 12], [24, 0, 12, 6], [36, 0, 6, 4]];

/// Where nobody publishes prices, with those that somebody typed.
pub fn typed(s: &mut Deck) {
    with(s, State::typed(), &NOTHING)
}

pub fn outside(s: &mut Deck) {
    with(s, State::outside(), &NOTHING)
}

pub fn silent(s: &mut Deck) {
    with(s, State::silent(), &NOTHING)
}

/// The first answer is on its way.
pub fn soon(s: &mut Deck) {
    with(s, State::soon(), &NOTHING)
}

pub fn no_place(s: &mut Deck) {
    with(s, State::default(), &NOTHING)
}

/// The card that tells it.
pub fn telling(s: &mut Deck) {
    // Asked ten hours ago, so it was time at the full hour.
    let before = now() - 10 * 3600;
    let mut state = State::sample(before);
    state.toggle(before);
    let at = state.reminder().map_or(before, |r| r.at);
    state.remind(at);
    with(s, state, &[[0, 0, 24, 12], [24, 6, 24, 6]])
}

fn chosen(s: &mut Deck, state: State) {
    with(s, state, &[[0, 0, 48, 12]]);
    s.panel = 2;
    layout::select(s, 0)
}

pub fn settings_scene(s: &mut Deck) {
    // An area whose prices may only be used privately.
    let mut state = State::sample(now());
    state.keep(|kept| kept.choice = Choice::Area("FI".into()));
    chosen(s, state)
}

pub fn own_settings_scene(s: &mut Deck) {
    chosen(s, State::typed())
}

pub fn outside_settings_scene(s: &mut Deck) {
    chosen(s, State::outside())
}
