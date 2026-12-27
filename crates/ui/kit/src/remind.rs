//! What the widgets that remind of something share: the button and the message.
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

/// A message in the window, which stays until somebody closes it.
pub fn message(s: &mut Deck, text: String) {
    s.notices.push(notices::check(text), Instant::now());
    if let Some(notice) = s.notices.all.last_mut() {
        notice.until = None
    }
}
