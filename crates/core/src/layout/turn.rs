use super::*;

/// All screens, and what can be taken back, follow the display.
pub fn turn_all(s: &mut Deck, tall: bool) {
    s.tall = tall;
    let undo = s.edit.undo.values_mut().flatten();
    let redo = s.edit.redo.values_mut().flatten();
    for list in s.layouts.iter_mut().chain(undo).chain(redo) {
        turn_list(list, tall)
    }
}

/// Turns the grid if the chosen display was turned.
pub fn follow(s: &mut Deck) {
    let tall = s
        .displays
        .get(s.selected)
        .map_or(s.tall, |d| d.size.1 > d.size.0);
    if tall != s.tall {
        s.edit.moving = None;
        s.edit.ghost = None;
        s.edit.landing = None
    }
    turn_all(s, tall)
}
