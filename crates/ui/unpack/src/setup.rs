pub use margo_ui_board::setup::*;

use super::*;

pub fn refresh_keys(s: &mut Deck) {
    s.setup.extra = s.profiles.keys();
    if let Some(send) = &s.setup.send {
        let _ = send.send(
            s.setup
                .keys
                .into_iter()
                .chain(s.setup.extra.iter().copied())
                .collect(),
        );
    }
}
