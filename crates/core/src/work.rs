pub use margo_content::work::*;

use super::*;

pub fn select(s: &mut Deck, r: layout::Widget) {
    let source = s
        .work
        .config(r.id)
        .map_or_else(|| spec(r.kind).2.to_owned(), |v| v.0);
    s.work_input = rune::TextEdit::new(source);
}
