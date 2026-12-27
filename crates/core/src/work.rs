pub use margo_content::work::*;

use super::*;

pub fn select(s: &mut Deck, r: layout::Widget) {
    let source = s
        .work
        .config(r.id)
        .map_or_else(|| spec(r.kind).2.to_owned(), |v| v.0);
    // The messages of a chat have fields of their own.
    let source = if r.kind == kinds::TWITCH_CHAT {
        twitch::Kept::read(&source).channel
    } else {
        source
    };
    s.work_input = rune::TextEdit::new(source);
}
