//! What tests do with their fingers.
use super::*;

pub fn tap(rt: &mut rune::Runtime<Deck>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

/// Hold a control until it acts.
pub fn hold(rt: &mut rune::Runtime<Deck>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
    rt.pointer_down(x, y);
    for _ in 0..20 {
        rt.frame(0.05);
    }
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

/// Scroll to a control, then tap it.
pub fn reach(rt: &mut rune::Runtime<Deck>, key: &str) {
    let target = key.to_owned();
    rt.update(move |_, tx| tx.scroll_into_view(target));
    // Long enough to get there, in few pictures, as drawing them takes most of the time.
    for _ in 0..13 {
        rt.frame(0.05);
    }
    tap(rt, key)
}

/// Every theme. Tests that go through them need no `init` first.
pub fn every_theme() -> impl Iterator<Item = themes::Theme> {
    margo_themes_gallery::install();
    themes::all().iter().copied()
}
