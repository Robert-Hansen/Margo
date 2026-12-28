//! Made-up moments, for pictures and tests.
use super::*;

/// These messages, in widgets of these sizes that are turned on.
pub fn with(s: &mut Deck, m: Messages, widgets: &[[i32; 4]]) {
    *s.messages.lock().unwrap() = m;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::MESSAGES, *x, *y, *w, *h);
    s.layouts[0] = widgets.iter().map(place).collect();
    s.page = 0;
    for r in &s.layouts[0] {
        s.work.set(r.id, String::new(), 1)
    }
}

/// For films. The real messages are not read.
pub fn pose(s: &Deck, id: u64) {
    s.work.set(id, String::new(), 1);
    *s.messages.lock().unwrap() = Messages::sample()
}

pub fn whole(s: &mut Deck) {
    with(s, Messages::sample(), &[[0, 0, 48, 12]])
}

/// One came since it is quiet, and joined the list only.
pub fn quiet(s: &mut Deck) {
    let mut m = Messages::sample();
    m.hush();
    m.arrive("Noa", "Messenger", "Did you see the game?");
    with(s, m, &[[0, 0, 48, 12]])
}

/// In little room: the list, a message, and the smallest ones of both.
pub fn small(s: &mut Deck) {
    let places = [
        [0, 0, 11, 12],
        [11, 0, 14, 12],
        [25, 0, 7, 5],
        [25, 5, 7, 7],
        [32, 0, 16, 6],
        [32, 6, 16, 6],
    ];
    with(s, Messages::sample(), &places);
    let mut m = s.messages.lock().unwrap();
    for i in [1, 3, 5] {
        m.open(s.layouts[0][i].id, 3)
    }
}

/// Many of them, with names and texts that need all the room.
pub fn long(s: &mut Deck) {
    let mut m = Messages::sample();
    let text = "Here is everything for Saturday. We meet at ten at the station, on the side of the \
                buses, and take the train at a quarter past. Bring something warm, because it is \
                windy by the sea.\nThe address is https://example.com/a-very-long-address-without-\
                any-space/that-goes-on-and-on/and-does-not-fit-in-a-line-of-a-small-widget.\n";
    for name in ["Kim", "Alexandra from the summer house by the lake", "Noa"] {
        m.arrive(name, "An app with a rather long name", &text.repeat(3))
    }
    let places = [[0, 0, 28, 12], [28, 0, 11, 12], [39, 0, 9, 12]];
    with(s, m, &places);
    let mut m = s.messages.lock().unwrap();
    let id = m.list()[1].id;
    m.open(s.layouts[0][2].id, id)
}

/// Nothing came, and nothing came while it is quiet.
pub fn empty(s: &mut Deck) {
    let mut m = Messages::sample();
    m.clear();
    with(s, m, &[[0, 0, 30, 12], [30, 0, 11, 12], [41, 0, 7, 5]])
}

/// Before they were read the first time, and when that does not work.
pub fn unread(s: &mut Deck) {
    with(s, Messages::failed(0), &[[0, 0, 24, 12], [24, 0, 7, 5]])
}

pub fn lost(s: &mut Deck) {
    with(s, Messages::failed(9), &[[0, 0, 24, 12], [24, 0, 7, 5]])
}

/// Nobody turned it on so far.
pub fn off(s: &mut Deck) {
    let m = Messages::without(Reach::Unknown);
    with(s, m, &[[0, 0, 16, 12], [16, 0, 7, 5]]);
    for r in &s.layouts[0] {
        s.work.set(r.id, String::new(), 0)
    }
}

/// Windows does not let any program read them.
pub fn refused(s: &mut Deck) {
    let m = Messages::without(Reach::Refused);
    with(s, m, &[[0, 0, 16, 12], [16, 0, 7, 5]])
}

/// A system without a way to read them.
pub fn missing(s: &mut Deck) {
    let m = Messages::without(Reach::Missing);
    with(s, m, &[[0, 0, 16, 12], [16, 0, 7, 5]])
}

/// The switch in the main window.
pub fn settings_scene(s: &mut Deck) {
    whole(s);
    s.panel = 2;
    layout::select(s, 0)
}
