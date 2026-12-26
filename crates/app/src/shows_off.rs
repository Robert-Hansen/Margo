//! Only a debug build makes films.
pub use margo_ui_settings::shows::on;

use super::Deck;

pub fn scene(_: &mut Deck) {}

pub use scene as prefs;
pub use scene as songs;
pub use scene as themes;
