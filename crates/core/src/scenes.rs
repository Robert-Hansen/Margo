//! What happens by itself, and the file it is kept in.
pub use margo_profiles::scenes::*;

use super::*;

pub fn keep(s: &mut Deck) -> bool {
    let bytes = serde_json::to_vec(&s.scenes.scenes).unwrap();
    let saved = !profiles::stored() || profiles::write(0, FILE, &bytes).is_ok();
    if !saved {
        s.status = t!("scenes-not-saved").into()
    }
    saved
}

/// Screens of the profile in use have another place now. `to` gives the new one, or nothing for a
/// screen that is gone. Call it after the screens were saved.
pub fn follow_screens(s: &mut Deck, to: impl Fn(usize) -> Option<usize>) {
    let only = s.profiles.book.profiles.len() == 1;
    if s.scenes.screens_moved(s.profile, only, to) {
        keep(s);
    }
}
