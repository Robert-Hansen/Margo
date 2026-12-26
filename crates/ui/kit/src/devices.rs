pub use margo_core::devices::*;

use super::*;

pub fn ensure(s: &mut Deck) -> u64 {
    let r = &mut s.layouts[s.page][s.edit.selected];
    if r.id == 0 {
        r.id = layout::fresh_id()
    }
    r.id
}
