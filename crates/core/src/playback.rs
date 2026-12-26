pub use margo_content::playback::*;

use super::*;

/// Whether this window shows a copy of the pictures instead of driving the player. Only one
/// window may drive it: the player can hand its pictures to a single place in one window, and
/// all others then stand still. While the display is on it is the display, and everything in the
/// main window is a copy, the preview as well as the small pictures of the screens.
pub fn borrows(s: &Deck) -> bool {
    s.active && s.controller.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_window_leaves_the_player_to_the_display() {
        let mut s = init();
        assert!(!borrows(&s));
        s.active = true;
        assert!(borrows(&s));
    }
}
