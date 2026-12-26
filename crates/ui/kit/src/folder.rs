pub use margo_core::folder::*;

use super::*;

pub fn uses_discord(s: &Deck, r: &layout::Widget) -> bool {
    mentions(s, r, "\"Discord")
}

/// Whether a folder or macro has an action whose name starts like this.
pub fn mentions(s: &Deck, r: &layout::Widget, action: &str) -> bool {
    holds(r.kind) && s.work.config(r.id).is_some_and(|v| v.0.contains(action))
}
