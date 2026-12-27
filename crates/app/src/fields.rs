//! The x in every field that has one.
use super::*;
use rune::{Key, KeyEvent, Runtime};

fn settle(rt: &mut Runtime<Deck>) {
    for _ in 0..12 {
        rt.frame(0.05);
    }
}

fn press(rt: &mut Runtime<Deck>, key: Key) {
    let mut ev = KeyEvent {
        key,
        mods: Default::default(),
    };
    ev.mods.cmd = matches!(ev.key, Key::Command(_));
    rt.key(ev);
    settle(rt)
}

/// Types into the field, clicks its x, and goes on typing.
fn empties(s: Deck, field: &str, text: fn(&Deck) -> &str) {
    let mut rt = Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    settle(&mut rt);
    testing::reach(&mut rt, field);
    press(&mut rt, Key::Text("zebra".into()));
    assert_eq!(text(&rt.state), "zebra", "{field}");
    let [x, y, w, h] = rt.presented(field).unwrap().0;
    let inside = |r: [f32; 4]| r[0] >= x && r[1] >= y && r[0] < x + w && r[1] < y + h;
    let mut all = rt.elements().into_iter();
    let cross = all.find(|e| e.key.as_deref() == Some("action") && inside(e.rect));
    let [x, y, w, h] = cross.expect(field).rect;
    rt.pointer_down(x + w / 2., y + h / 2.);
    rt.pointer_up(x + w / 2., y + h / 2.);
    settle(&mut rt);
    assert_eq!(text(&rt.state), "", "{field}");
    press(&mut rt, Key::Text("a".into()));
    assert_eq!(text(&rt.state), "a", "{field} keeps the keyboard");
}

#[test]
fn the_x_in_a_field_empties_it() {
    let at = |page| {
        let mut s = init();
        prefs::go(&mut s, page);
        s
    };
    empties(init(), "widget-search", |s| &s.search.text);
    empties(at(PREFS), "prefs-search", |s| s.finder.text(PREFS));
    empties(at(SHORTCUTS), "shortcuts-search", |s| {
        &s.commands.search.text
    });
    empties(at(LOG), "log-search", |s| &s.support.search.text);
    let mut s = at(CONNECTIONS);
    s.link_form.picking = true;
    empties(s, "connections-search", |s| &s.link_form.query.text);
    let mut s = init();
    layout::sensors_scene(&mut s);
    layout::select(&mut s, 0);
    s.panel = 2;
    empties(s, "sensor-label-0", |s| &s.edit.labels[0].text);
}
