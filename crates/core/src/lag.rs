//! Where the internet is slow, and what the settings of that widget hold while people type.
pub use margo_services_lag::*;

use super::*;

/// The fields in the settings of the widget.
#[derive(Default)]
pub struct Setup {
    pub server: rune::TextEdit,
    pub slow: rune::TextEdit,
}

/// Writes what is kept into the fields.
pub fn select(s: &mut Deck) {
    let mut state = s.lag.lock().unwrap();
    state.load();
    let kept = state.kept();
    s.lag_setup = Setup {
        server: rune::TextEdit::new(kept.server.clone()),
        slow: rune::TextEdit::new(kept.slow.to_string()),
    }
}
