pub use margo_core::appearance::*;

use super::*;
use rune_kit::{ColorInputState, Hsv};

pub fn hue(s: &Deck) -> f32 {
    if let Some(color) = s.custom.color() {
        let [_, a, b, _] = color.to_oklab();
        b.atan2(a).to_degrees().rem_euclid(360.)
    } else {
        HUES[s.theme]
    }
}

pub fn open_widget(s: &mut Deck, p: usize, i: usize, text: bool, color: Color) {
    s.custom.threshold = false;
    s.custom.widget = Some((p, i, text));
    start(s, color)
}

pub fn start(s: &mut Deck, color: Color) {
    let hsv = Hsv::from_color(color);
    s.custom.draft = Some(hsv);
    s.custom.inputs = Some(ColorInputState::new(hsv));
    s.custom.open = true;
}
