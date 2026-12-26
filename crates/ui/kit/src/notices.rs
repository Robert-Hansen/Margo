pub use margo_core::notices::*;

use super::*;

pub fn critical(msg: &str) -> El {
    row()
        .center_y()
        .gap(8.)
        .child(Level::Critical.icon())
        .child(body(msg))
}

pub fn poll(s: &mut Deck, tx: &mut Tx) -> bool {
    let now = Instant::now();
    let before = s.notices.all.len();
    let read = s.notices.over.is_some();
    s.notices
        .all
        .retain(|v| read || v.until.is_none_or(|t| t > now));
    let mut changed = !s.status.is_empty() || before != s.notices.all.len();
    if let Some(t) = s.notices.left {
        if t.elapsed() < LEAVE {
            tx.wake_after(LEAVE.checked_sub(t.elapsed()).unwrap())
        } else {
            s.notices.left = None;
            changed = true
        }
    }
    if !s.status.is_empty() {
        tx.announce(s.status.text.clone(), rune::LiveRegion::Polite);
        if profiles::stored() || cfg!(test) {
            log(&s.status)
        }
        s.notices.push(std::mem::take(&mut s.status), now)
    }
    if let Some(t) = s.notices.all.iter().filter_map(|v| v.until).min()
        && !read
    {
        tx.wake_after(t.saturating_duration_since(now))
    }
    changed
}

/// In English and without what filled the text in, as people send the log to strangers.
fn log(status: &Status) {
    let text = language::source(&status.text);
    let text = text
        .as_deref()
        .unwrap_or("A message that is not in locales");
    match status.level {
        Level::Error | Level::Critical => margo_log::error("app", text),
        Level::Warning => margo_log::warning("app", text),
        Level::Info | Level::Success => margo_log::info("app", text),
    }
}

const WIDTH: f32 = 456.;
const GAP: f32 = 9.;
/// How far a message on the pile looks out behind the one before it.
const PEEK: f32 = 9.;

fn card(n: &Notice, shut: bool, k: &Kit) -> El {
    let icon = if n.level == Level::Success {
        flair::ticked(n.at, 21., n.level.color())
    } else {
        n.level.icon()
    };
    let msg = n.msg.clone();
    let mut r = row()
        .w_full()
        .h_full()
        .center_y()
        .gap(9.)
        .child(icon.ml(12.))
        .child(body(&n.msg).w(text_width()).wrap());
    if n.count > 1 {
        r = r.child(muted(format!("×{}", n.count)))
    }
    r = r
        .child(el().grow(1.))
        .child(
            controls::button("×")
                .on_press(move |s: &mut Deck| s.notices.dismiss(&msg))
                .build(k)
                .label(t!("window-dismiss"))
                .help(t!("window-dismiss"))
                .clickable(),
        )
        .child(el().w(2.));
    if shut {
        r.opacity(0.).inert().a11y_hidden()
    } else {
        r.opacity(1.)
    }
}

/// The room for the words beside the sign, the count and the button.
fn text_width() -> f32 {
    WIDTH - 128.
}

/// A message is as high as its words need.
fn height(msg: &str) -> f32 {
    let font = rune::TextStyle::new(13.5, 500.);
    (rune_text::measure(msg, &[], font, Some(text_width())).1 + 26.).max(48.)
}

pub fn layer(s: &Deck, mut frame: El, w: f32, h: f32, k: &Kit) -> El {
    let q = &s.notices;
    let open = q.open();
    let newest = q.all.last().map_or(0., |n| height(&n.msg));
    let mut top = h - 16.;
    let mut cards = Vec::new();
    for (i, n) in q
        .all
        .iter()
        .rev()
        .take(if open { 6 } else { 3 })
        .enumerate()
    {
        let shut = !open && i > 0;
        let tall = if shut { newest } else { height(&n.msg) };
        let y = if open {
            top -= tall + if i > 0 { GAP } else { 0. };
            top
        } else {
            h - 16. - newest - PEEK * i as f32
        };
        let msg = n.msg.clone();
        let light = 0.29 + if open { 0. } else { 0.02 * i as f32 };
        cards.push(
            el().key(format!("toast-{}", n.msg))
                .absolute(w - WIDTH - 18., 0.)
                .size(WIDTH, tall)
                .offset(0., y)
                .offset_motion(rune::Spring::new(0.3, 0.14))
                .scale(if shut { 1. - 0.045 * i as f32 } else { 1. })
                .scale_motion(rune::Spring::new(0.3, 0.14))
                .origin(0.5, 0.)
                .radius(13.)
                .fill(ui(light))
                .border(1., ink(if LIGHT.get() { 0. } else { 1. }).alpha(0.13))
                .shadow(5., 16., Color::BLACK.alpha(0.24))
                .on_hover_change(move |s: &mut Deck, on, tx| {
                    s.notices.point(&msg, on, Instant::now());
                    tx.animated();
                    tx.wake_after(LEAVE)
                })
                .child(card(n, shut, k)),
        )
    }
    // The newest one lies on top.
    for card in cards.into_iter().rev() {
        frame = frame.child(card)
    }
    frame
}

#[test]
fn long_messages_are_whole() {
    let one = height("Save failed");
    let long = "Tip: hold a widget on the display to move it without opening this window";
    assert!(one == 48. && height(long) > one);
}

#[test]
fn notices_are_logged_in_english_without_names() {
    language::choose("da-DK");
    let mut s = init();
    let mut log = |status: Status| {
        s.status = status;
        poll(&mut s, &mut Tx::default());
        margo_log::lines().pop().unwrap()
    };
    let line = log(t!("installer-not-written", name = "Min sang.mp3").into());
    assert_eq!(line.level, margo_log::Level::Error);
    assert_eq!(line.part, "app");
    assert!(line.text.contains("<name>"), "{}", line.text);
    assert!(!line.text.contains("sang"), "{}", line.text);
    let line = log(check("Min sang.mp3"));
    assert_eq!(line.level, margo_log::Level::Warning);
    assert_eq!(line.text, "A message that is not in locales");
    let line = log(done(t!("screens-moved")));
    assert_eq!(line.level, margo_log::Level::Info);
    assert_eq!(line.text, language::english("screens-moved"));
}
