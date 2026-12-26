//! Which widgets run actions.
pub use margo_music::folder::*;

/// The widget that runs all of its actions with one tap.
pub const MACRO: usize = crate::kinds::MACRO;

/// Widgets that keep a list of actions.
pub fn holds(kind: usize) -> bool {
    matches!(kind, crate::kinds::FOLDER | MACRO)
}
