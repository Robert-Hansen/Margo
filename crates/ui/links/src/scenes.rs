//! What happens by itself: whether it needs the lights.
pub use margo_ui_calls::scenes::*;

use super::*;

pub fn uses_lights(s: &Deck) -> bool {
    let open = s.panel == PROFILES && s.scenes.open.is_some();
    open || s.scenes.wants(|v| v.lights.is_some() || v.house.is_some())
}
