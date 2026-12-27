//! The card at the top of the display before it rains.
use super::*;
use margo_ui_kit::rain::Told;

/// What it is, and where and when.
pub fn says(told: &Told, now: i64) -> [String; 2] {
    let kind = if told.snow { "snow" } else { "rain" };
    let title = match told.start - now {
        ..=0 => t!("weather-rain-now", kind = kind),
        left => t!("weather-rain-in", kind = kind, count = (left + 59) / 60),
    };
    [title, format!("{}  ·  {}", told.place, clock(told.start))]
}

/// Whether the card waits to be seen.
pub fn waits(s: &Deck) -> bool {
    s.rain.lock().unwrap().told(now()).is_some()
}

pub fn card(s: &Deck, w: f32, h: f32) -> Option<El> {
    let now = now();
    let [title, about] = says(s.rain.lock().unwrap().told(now)?, now);
    let u = layout::unit(w, h).max(0.5);
    let name = t!("prefs-dismiss");
    let close = el()
        .key("rain-dismiss")
        .size(220. * u, 96. * u)
        .center()
        .radius(28. * u)
        .fill(blue())
        .hover(ink(0.6).alpha(0.14))
        .press(ink(0.6).alpha(0.3))
        .role("button")
        .label(name)
        .cursor(rune::Cursor::Pointer)
        .child(label(name, 32. * u, themes::over(blue())))
        .on_press(|s: &mut Deck, tx: &mut Tx| {
            s.rain.lock().unwrap().dismiss();
            tx.animated()
        });
    let cw = (w - 44. * u).min(1000. * u);
    // Beside the icon, the button and the space around them.
    let room = cw - 418. * u;
    let text = col()
        .w(room)
        .gap(6. * u)
        .child(fitted(&title, 38. * u, room, ink(1.)))
        .child(fitted(&about, 27. * u, room, dim()));
    let icon = icons::symbol("rain", 56. * u, tint(s));
    Some(
        row()
            .center_y()
            .key("rain-alert")
            .absolute((w - cw) / 2., 22. * u)
            .size(cw, 150. * u)
            .px(30. * u)
            .gap(18. * u)
            .radius(40. * u)
            .fill(ink(0.18).alpha(1.))
            .border(2. * u, ink(0.42))
            .transition(rune::Transition::opacity())
            .child(el().size(80. * u, 80. * u).center().child(icon))
            .child(text)
            .child(el().grow(1.))
            .child(close),
    )
}
