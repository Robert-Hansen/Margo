//! The search of Preferences: its field, what it finds, and the way to a setting.
pub use margo_ui_profiles::finder::*;

use super::*;
use rune::{Key, Tx};

/// The field above the pages. The room around it belongs to it, so a finger finds it.
pub fn field(s: &Deck, k: &Kit, found: &[Entry]) -> El {
    let places: Vec<Place> = found.iter().map(|e| e.place.clone()).collect();
    let mut input = controls::field(t!("prefs-search"), &s.finder.field(s.panel))
        .placeholder(t!("prefs-search"))
        .leading(icons::symbol("search", 16., ui(0.76)))
        .height(36.)
        .on_edit(|s: &mut Deck| s.finder.edit(s.panel))
        .on_change(|s: &mut Deck, tx| {
            s.finder.index = 0;
            s.finder.found = None;
            tx.scroll_into_view("found-0")
        })
        .on_key_preview(move |s: &mut Deck, ev, tx| key(s, ev, tx, &places));
    if s.finder.on(s.panel) {
        input = controls::clearable(input, t!("common-clear-search"), "prefs-search", |s| {
            s.finder.clear()
        });
    }
    row()
        .w_full()
        .h(68.)
        .center_y()
        .key("prefs-search-room")
        .on_press(|_: &mut Deck, tx: &mut Tx| tx.focus("prefs-search", false))
        .child(input.build(k).key("prefs-search"))
}

fn key(s: &mut Deck, ev: &rune::KeyEvent, tx: &mut Tx, places: &[Place]) -> bool {
    let count = places.len();
    if !s.finder.on(s.panel) {
        return false;
    }
    let step = match ev.key {
        Key::Escape => {
            s.finder.clear();
            return true;
        }
        // The field would take the keyboard back after its own handler for this key.
        Key::Enter => {
            if let Some(place) = places.get(s.finder.index) {
                open(s, place, tx)
            }
            return true;
        }
        Key::Up => count.saturating_sub(1),
        Key::Down => 1,
        _ => return false,
    };
    if count > 0 {
        s.finder.index = (s.finder.index + step) % count;
        tx.scroll_into_view(format!("found-{}", s.finder.index))
    }
    true
}

/// Shows the page of a setting, with the setting in view.
fn open(s: &mut Deck, place: &Place, tx: &mut Tx) {
    prefs::go(s, place.page);
    if place.page == SHORTCUTS {
        shortcuts::reveal(s, &place.key)
    }
    prefs::unfold(s, place);
    if !place.key.is_empty() {
        // The scrolling part is the page itself, around `above`.
        let page = prefs::root(place.page);
        let key = if place.above == page {
            place.key.clone()
        } else {
            format!("{}/{}", place.above, place.key)
        };
        tx.scroll_center_in_instant(page, key);
        tx.focus_in(&place.above, &place.key, true);
        s.finder.found = Some(place.clone())
    }
}

/// What was found, one line each with the page it is on.
pub fn results(s: &Deck, found: &[Entry], w: f32, k: &Kit) -> El {
    if found.is_empty() {
        let text = s.finder.text(s.panel).trim();
        return col()
            .w(w)
            .gap(12.)
            .child(
                body(t!("prefs-search-nothing", text = text))
                    .w_full()
                    .wrap(),
            )
            .child(muted(t!("prefs-search-help")).w_full().wrap())
            .child(
                row().child(
                    controls::button(t!("prefs-show-widgets"))
                        .control_size(rune_kit::ControlSize::Large)
                        .on_press(prefs::library)
                        .build(k)
                        .clickable()
                        .h(68.),
                ),
            );
    }
    let mut list = col()
        .w(w)
        .h_full()
        .min_h(0.)
        .gap(4.)
        .scroll(rune::ScrollSpec::default());
    for (i, entry) in found.iter().enumerate() {
        let (title, glyph) = prefs::page_name(entry.place.page);
        let place = if entry.place.key.is_empty() {
            t!("prefs-page").to_owned()
        } else if entry.section.is_empty() {
            title.to_owned()
        } else {
            format!("{title} › {}", entry.section)
        };
        let line = row()
            .w_full()
            .min_h(68.)
            .px(14.)
            .py(10.)
            .gap(14.)
            .center_y();
        let target = entry.place.clone();
        list = list.child(
            controls::navigation(line, i == s.finder.index)
                .key(format!("found-{i}"))
                .role("button")
                .label(format!("{}, {place}", entry.name))
                .child(icons::symbol(glyph, 18., ui(0.76)))
                .child(
                    col()
                        .gap(3.)
                        .min_w(0.)
                        .shrink()
                        .child(body(&entry.name).wrap())
                        .child(muted(place).wrap()),
                )
                .on_press(move |s: &mut Deck, tx: &mut Tx| open(s, &target, tx)),
        )
    }
    list.child(el().h(16.))
}
