//! Preferences and the window with all widgets, on top of the main window. `Deck::panel` says
//! which page is open; a number from 2 up to `SETUP` is a screen, so then both are closed.
use super::*;

/// Opens the window with all widgets.
pub fn library(s: &mut Deck) {
    s.tools.browsing = false;
    s.search = rune::TextEdit::new("");
    s.finder.clear();
    s.edit.choice.place = layout::Place::Here;
    s.edit.tags.clear();
    if s.edit.category == library::FITS {
        s.edit.category = library::OFTEN
    }
    s.panel = WIDGETS
}

/// Opens it to choose another widget for this place.
pub fn swap(s: &mut Deck, i: usize) {
    library(s);
    s.edit.choice.place = layout::Place::Instead(i)
}

/// Chooses a widget that shares the place of another one.
pub fn beside(s: &mut Deck, i: usize) {
    library(s);
    s.edit.choice.place = layout::Place::Beside(i)
}

pub fn close(s: &mut Deck) {
    s.commands.edit = None;
    s.font_menu.close();
    s.finder.clear();
    s.search = rune::TextEdit::new("");
    s.panel = s.page + 2
}
