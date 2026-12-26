pub use margo_profiles::profiles::*;

use super::*;

pub fn busy(s: &Deck) -> bool {
    s.commands.open()
        || s.sidebar.dragging()
        || s.sidebar.rename.is_some()
        || s.remove.is_some()
        || s.backup.open.is_some()
        || ((2..SETUP).contains(&s.panel) && s.edit.busy())
        || s.profiles.drag.is_some()
        || s.profiles.action.is_some()
        || s.profiles.delete_id.is_some()
        || s.profiles.delete_rule.is_some()
        || s.commands.edit.is_some()
}
