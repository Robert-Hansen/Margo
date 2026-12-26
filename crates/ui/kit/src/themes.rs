//! Display themes. Every screen can have its own: a background, a palette, a card and its own
//! drawing for the sensors and the clock. A screen without one keeps the look from Appearance.
pub use margo_core::themes::*;
pub use margo_core::themes::{accent, shows};
pub use motion::moving;

use super::*;

/// Where the themes of a screen move, if they do. `preview` is the one in this window.
pub fn place(s: &Deck, preview: bool) -> Option<motion::Place> {
    // Nor behind the clock or the screensaver of a dimmed display.
    let hidden = !preview && s.strip.still();
    if s.chart_settings.still || hidden || REST.get() {
        None
    } else if preview {
        Some(motion::Place::Window)
    } else {
        Some(motion::Place::Display)
    }
}

/// The space the theme of a screen leaves between widgets.
pub fn gap(s: &Deck, page: usize) -> Option<f32> {
    Some(of(s, page)?.design().gap())
}

pub fn to_list(s: &Deck) -> Vec<&'static str> {
    (0..s.layouts.len())
        .map(|p| s.looks.get(&s.names[p]).map_or("", |t| t.name()))
        .collect()
}
