//! Made-up homes, for pictures and tests.
use super::*;
use margo_ui_kit::{links::Hub, used::Service};

/// This home, in widgets of these sizes.
pub fn with(s: &mut Deck, home: House, widgets: &[[i32; 4]]) {
    let mut hub = Hub::sample();
    hub.loaded = true;
    hub.used.add(Service::Home);
    hub.lamps.hue = Some(false);
    hub.house = home;
    *s.links.lock().unwrap() = hub;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::HOUSE, *x, *y, *w, *h);
    s.layouts[0] = widgets.iter().map(place).collect();
    s.page = 0
}

fn opened(s: &mut Deck, i: usize, id: &str) {
    let widget = s.layouts[0][i].id;
    let open = Open::Thing(id.into());
    s.links.lock().unwrap().house.open.insert(widget, open);
}

pub fn whole(s: &mut Deck) {
    with(s, House::sample(), &[[0, 0, 48, 12]])
}

/// The heating was touched, and set a little warmer.
pub fn heat(s: &mut Deck) {
    whole(s);
    opened(s, 0, "climate.living");
    s.links.lock().unwrap().house.warm("climate.living", true);
}

/// The door asks before it opens, and a scene was chosen.
pub fn door(s: &mut Deck) {
    whole(s);
    let mut hub = s.links.lock().unwrap();
    hub.house.act("lock.front", "unlock");
    hub.house.play("scene.movie");
}

/// The same in little room.
pub fn small(s: &mut Deck) {
    let places = [
        [0, 0, 12, 12],
        [12, 0, 10, 12],
        [22, 0, 10, 7],
        [22, 7, 6, 5],
        [32, 0, 9, 6],
        [32, 6, 9, 6],
        [41, 0, 7, 12],
    ];
    with(s, House::sample(), &places);
    opened(s, 1, "climate.living");
    opened(s, 2, "cover.garage");
    opened(s, 4, "climate.living");
    let rooms = s.layouts[0][6].id;
    let mut hub = s.links.lock().unwrap();
    hub.house.open.insert(rooms, Open::Rooms);
}

/// Home Assistant was not connected.
pub fn unset(s: &mut Deck) {
    with(s, House::default(), &[[0, 0, 16, 12], [16, 0, 6, 4]]);
    s.links.lock().unwrap().used.remove(Service::Home);
}

/// The switches in the main window.
pub fn settings_scene(s: &mut Deck) {
    whole(s);
    s.panel = 2;
    layout::select(s, 0)
}
