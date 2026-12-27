//! Made-up moments, for pictures and tests.
use super::*;

/// These agents, in widgets of these sizes.
pub fn with(s: &mut Deck, a: Agents, widgets: &[[i32; 4]]) {
    *s.agents.lock().unwrap() = a;
    let place = |[x, y, w, h]: &[i32; 4]| layout::placed(kinds::AGENTS, *x, *y, *w, *h);
    s.layouts[0] = widgets.iter().map(place).collect();
    s.page = 0
}

/// One of them asks.
pub fn busy(s: &mut Deck) {
    with(s, Agents::sample(), &[[0, 0, 48, 12]])
}

/// Another one was touched.
pub fn opened(s: &mut Deck) {
    busy(s);
    let id = s.layouts[0][0].id;
    let mut a = s.agents.lock().unwrap();
    a.open.insert(id, "website".into());
}

/// The same in little room: a question, the list and an agent that is done.
pub fn small(s: &mut Deck) {
    let places = [
        [0, 0, 11, 12],
        [11, 0, 11, 12],
        [22, 0, 11, 7],
        [33, 0, 15, 12],
        [22, 7, 7, 5],
    ];
    with(s, Agents::sample(), &places);
    let ids: Vec<_> = s.layouts[0].iter().map(|r| r.id).collect();
    let mut a = s.agents.lock().unwrap();
    a.open.insert(ids[1], String::new());
    a.open.insert(ids[2], "prices".into());
    a.open.insert(ids[3], String::new());
}

/// A change that has to be read to its end first.
pub fn long(s: &mut Deck) {
    let mut a = Agents::sample();
    let lines = (1..40).map(|i| format!("\n+ <li>Opening hours of shop {i}</li>"));
    a.asks[0].act = Act::Write;
    a.sessions[1].state = State::Waiting;
    a.sessions[2].state = State::Failed;
    a.asks[0].what = lines.fold("website/hours.html".into(), |all, line| all + &line);
    with(s, a, &[[0, 0, 11, 12], [11, 0, 7, 5], [18, 0, 30, 12]])
}

/// No agent tells anything so far.
pub fn unset(s: &mut Deck) {
    let mut a = Agents::default();
    a.loaded = true;
    with(s, a, &[[0, 0, 16, 12], [16, 0, 7, 5]])
}

/// The switches in the main window.
pub fn settings_scene(s: &mut Deck) {
    busy(s);
    s.agents.lock().unwrap().fault = Some(Fault::Taken);
    s.panel = 2;
    layout::select(s, 0)
}
