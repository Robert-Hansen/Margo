//! What the widgets that remind of something share: the button, the card and the message.
use super::*;
use pen::Pen;

/// How high the button is.
pub const BUTTON: f32 = 84.;

/// Asks Margo to tell, or says that it will. A small one is only a bell.
pub fn button(p: &Pen, [x, y, w, h]: [f32; 4], small: bool, on: bool, name: &str) -> El {
    let fill = if on { blue() } else { ink(0.32) };
    let color = if on { pen::over(fill) } else { ink(1.) };
    let glyph = if on { "check" } else { "bell" };
    let mut inside = Pen::part(p, w, h);
    let icon = 36.;
    let left = if small { (w - icon) / 2. } else { 22. };
    inside.symbol([left, (h - icon) / 2.], icon, glyph, color);
    if !small {
        inside.fit([74., 0., w - 92., h], name, 28., color)
    }
    p.area(x, y, w, h)
        .radius(24. * p.u)
        .fill(fill)
        .label(name.to_owned())
        .child(inside.done())
}

/// The card at the top of the display. `key` names it and its button.
pub fn card(
    s: &Deck,
    [w, h]: [f32; 2],
    key: &str,
    icon: &str,
    [title, about]: [&str; 2],
    dismiss: impl Fn(&mut Deck) + 'static,
) -> El {
    let u = layout::unit(w, h).max(0.5);
    let name = t!("prefs-dismiss");
    let close = el()
        .key(format!("{key}-dismiss"))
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
        .on_press(move |s: &mut Deck, tx: &mut Tx| {
            dismiss(s);
            tx.animated()
        });
    let cw = (w - 44. * u).min(1000. * u);
    // Beside the icon, the button and the space around them.
    let room = cw - 418. * u;
    let text = col()
        .w(room)
        .gap(6. * u)
        .child(fitted(title, 38. * u, room, ink(1.)))
        .child(fitted(about, 27. * u, room, sheet::dim()));
    let icon = icons::symbol(icon, 56. * u, tint(s));
    row()
        .center_y()
        .key(format!("{key}-alert"))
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
        .child(close)
}

/// A message in the window, which stays until somebody closes it.
pub fn message(s: &mut Deck, text: String) {
    s.notices.push(notices::check(text), Instant::now());
    if let Some(notice) = s.notices.all.last_mut() {
        notice.until = None
    }
}
