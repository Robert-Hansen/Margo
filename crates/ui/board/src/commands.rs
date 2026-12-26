pub use margo_ui_tasks::commands::*;

use super::*;

pub fn hint(s: &Deck, i: usize) -> String {
    let key = s.commands.binding(i);
    if key.1 == 0 {
        String::new()
    } else {
        setup::describe(key)
    }
}

pub fn tip(s: &Deck, i: usize) -> String {
    format!("{}   {}", name(i), hint(s, i))
}

pub fn clicked(s: &mut Deck, i: usize) {
    s.commands.clicks[i] = s.commands.clicks[i].saturating_add(1);
    if s.commands.clicks[i] == 4 && s.status.is_empty() && !hint(s, i).is_empty() {
        s.status = notices::tip(t!("commands-tip", tip = tip(s, i)))
    }
}

pub fn move_screen(s: &mut Deck, p: usize, tx: &mut Tx) {
    s.edit.close_menu();
    s.commands.show(Mode::Screen(p));
    tx.announce(
        t!("editor-move-choose", screen = display_name(s, p)),
        rune::LiveRegion::Polite,
    )
}

pub fn move_widget(s: &mut Deck, i: usize, tx: &mut Tx) {
    s.edit.close_menu();
    let positions = layout::positions(s, i);
    if positions.is_empty() {
        s.status = notices::check(t!("editor-resize-space"));
        return;
    }
    s.commands.show(Mode::Widget(i));
    s.commands.positions = positions;
    tx.announce(t!("editor-choose-position"), rune::LiveRegion::Polite)
}
