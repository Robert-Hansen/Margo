//! What a racing game tells, and what the settings of its widget hold while people type.
pub use margo_services_race::*;

use super::*;

/// The fields in the settings of the widget.
#[derive(Default)]
pub struct Setup {
    pub port: rune::TextEdit,
    pub hot: rune::TextEdit,
}

/// Writes what is kept into the fields.
pub fn select(s: &mut Deck) {
    let mut state = s.race.lock().unwrap();
    state.load();
    let kept = state.kept();
    s.race_setup = Setup {
        port: rune::TextEdit::new(kept.port.to_string()),
        hot: rune::TextEdit::new(kept.hot.to_string()),
    }
}
