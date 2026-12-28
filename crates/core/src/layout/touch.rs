pub use margo_layout::layout::touch::*;

use super::*;

pub fn cancel(s: &mut Deck) {
    if let Some(draft) = s.edit.touch.take() {
        s.layouts[s.page] = draft.base;
        s.edit.moving = None;
        s.edit.ghost = None;
        s.edit.limit = "";
    }
}

// Periodic telemetry sync must not undo in-progress edits. A screen change
// or a competing edit on the controller invalidates the draft.
pub fn reconcile(s: &mut Deck, profile: u64, page: usize, names: &[usize], layouts: &mut Layouts) {
    if let Some(draft) = &s.edit.touch {
        if s.profile == profile
            && s.page == page
            && names.get(page) == s.names.get(page)
            && layouts
                .get(page)
                .is_some_and(|list| same(list, &draft.base))
            && !s.access.viewer
        {
            std::mem::swap(&mut layouts[page], &mut s.layouts[page]);
        } else {
            cancel(s)
        }
    }
}
