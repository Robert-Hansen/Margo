pub use margo_ui_kit::appearance::start;
pub use margo_ui_kit::appearance::*;

use super::*;
use rune_kit::Hsv;

pub fn open_threshold(s: &mut Deck) {
    s.custom.threshold = true;
    s.custom.widget = None;
    start(s, Hsv::from_srgb8(s.edit.thresholds.rgb).to_color())
}
