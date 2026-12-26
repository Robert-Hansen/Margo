//! What happens by itself when a game starts or a call begins: another screen, another
//! volume, a dark display and the lights at home.
pub use margo_ui_calls::scenes::*;

use super::*;

pub fn uses_lights(s: &Deck) -> bool {
    s.scenes.scenes.iter().any(|v| v.on && v.lights.is_some())
}
