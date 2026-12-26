//! A button that copies, and turns green for a moment to say so.
use super::*;
use rune::Live;
use support::{Told, What};
use themes::motion;

/// Seconds until the button is green, and until it is not again.
const GREEN: [f32; 2] = [0.16, 0.28];
/// What a button has beside its words.
const AROUND: f32 = 28.;
const CHECK: f32 = 14.;

pub fn button(
    s: &Deck,
    k: &Kit,
    key: &str,
    name: &str,
    what: What,
    act: impl Fn(&mut Deck, &mut Tx) + 'static,
) -> El {
    let width = |t: &str| rune_text::measure(t, &[], TextStyle::new(13.5, 550.), None).0;
    let said = t!("support-copied");
    // Room for both, so that nothing beside it moves.
    let w = (width(name).max(width(said) + CHECK + 6.) + AROUND).ceil();
    let button = report::button(k, key, name).w(w).on_press(act);
    el().child(button).children(green(s, what, w))
}

/// What covers the button after it was pressed.
fn green(s: &Deck, what: What, w: f32) -> Option<El> {
    let is = |told: &Told| told.what == what;
    let on = s.support.copied.filter(is);
    let told = on.or(s.support.faded.filter(is))?;
    let on = on.is_some();
    let level = move || {
        let part = flair::ease(told.part(GREEN[usize::from(!on)]));
        if on { part } else { 1. - part }
    };
    let moves = motion::lively();
    if !on && (!moves || level() <= 0.) {
        return None;
    }
    let shown = Live::new(if moves { level() } else { 1. });
    let seen = shown.clone();
    let clock = motion::brief(move |_, shape| {
        let now = level();
        shown.set(now);
        (shape, now != if on { 1. } else { 0. })
    });
    let c = notices::Level::Success.color();
    let over = controls::on_mark();
    let cover = row()
        .absolute(0., 0.)
        .w(w)
        .h_full()
        .center()
        .gap(6.)
        .radius(8.)
        .fill(c)
        .inert()
        .live_opacity(&seen)
        .key("log-copied")
        .child(icons::symbol("check", CHECK, over))
        .child(body(t!("support-copied")).color(over));
    // Beside the cover: nothing inside it is drawn while it is clear, and it would never start.
    let clock = moves.then_some(clock);
    Some(
        el().absolute(0., 0.)
            .w(w)
            .h_full()
            .inert()
            .children(clock)
            .child(cover),
    )
}

/// Puts a text on the clipboard and says so on the button that was pressed.
pub fn take(s: &mut Deck, tx: &mut Tx, what: What, (text, rows): (String, usize)) {
    if clipboard::write(&text) {
        s.support.copied = Some(Told::now(what, rows));
        s.support.faded = None;
        tx.wake_after(support::COPIED)
    } else {
        s.status = t!("clipboard-not-copied").into()
    }
}
