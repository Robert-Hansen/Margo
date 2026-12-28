//! Made-up days, for pictures and tests.
use super::*;

/// These times, in widgets of these sizes that are turned on.
pub fn with(s: &mut Deck, time: Time, widgets: &[[i32; 4]]) {
    *s.day.lock().unwrap() = time;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::DAY, *x, *y, *w, *h);
    s.layouts[0] = widgets.iter().map(place).collect();
    s.page = 0;
    for r in &s.layouts[0] {
        s.work.set(r.id, String::new(), 1)
    }
}

/// For films. The real programs are not read.
pub fn pose(s: &Deck, id: u64) {
    s.work.set(id, String::new(), 1);
    *s.day.lock().unwrap() = Time::sample()
}

fn choose(s: &Deck, widget: usize, back: u32, program: &str) {
    let program = Some(program.to_owned());
    let id = s.layouts[0][widget].id;
    s.day.lock().unwrap().open(id, Open { back, program })
}

pub fn whole(s: &mut Deck) {
    with(s, Time::sample(), &[[0, 0, 48, 12]])
}

/// Somebody touched a program.
pub fn chosen(s: &mut Deck) {
    whole(s);
    choose(s, 0, 0, "Blender")
}

/// The day before, of which nothing before it is known.
pub fn yesterday(s: &mut Deck) {
    whole(s);
    choose(s, 0, 1, "Space Racer")
}

const SIZES: [[i32; 4]; 6] = [
    [0, 0, 11, 12],
    [11, 0, 8, 6],
    [11, 6, 6, 4],
    [19, 0, 29, 4],
    [19, 4, 20, 8],
    [39, 4, 9, 8],
];

/// In little room.
pub fn small(s: &mut Deck) {
    with(s, Time::sample(), &SIZES)
}

/// The same with a program that somebody touched.
pub fn small_chosen(s: &mut Deck) {
    small(s);
    for i in 0..SIZES.len() {
        choose(s, i, 0, "Browser")
    }
}

/// From midnight to midnight, with many programs and long names.
pub fn long(s: &mut Deck) {
    with(s, Time::long(), &[[0, 0, 37, 12], [37, 0, 11, 12]])
}

/// It was just turned on.
pub fn empty(s: &mut Deck) {
    let places = [[0, 0, 30, 12], [30, 0, 11, 12], [41, 0, 7, 4]];
    with(s, Time::empty(), &places)
}

/// Nobody turned it on so far.
pub fn off(s: &mut Deck) {
    with(s, Time::empty(), &[[0, 0, 16, 12], [16, 0, 6, 4]]);
    for r in &s.layouts[0] {
        s.work.set(r.id, String::new(), 0)
    }
}

/// A system that does not tell which program is in front.
pub fn missing(s: &mut Deck) {
    with(s, Time::unknown(), &[[0, 0, 16, 12], [16, 0, 6, 4]])
}

pub fn settings_scene(s: &mut Deck) {
    whole(s);
    s.day.lock().unwrap().leave_out("Browser");
    s.panel = 2;
    layout::select(s, 0)
}
