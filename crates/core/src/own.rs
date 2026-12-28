//! Widgets that people make themselves, and what their settings hold while people type.
pub use margo_services_own::*;

use super::*;

/// The fields in the settings of the widget.
#[derive(Default)]
pub struct Setup {
    pub address: rune::TextEdit,
    pub key: rune::TextEdit,
    pub name: rune::TextEdit,
    pub unit: rune::TextEdit,
    pub every: rune::TextEdit,
    pub low: rune::TextEdit,
    pub high: rune::TextEdit,
}

impl Setup {
    pub fn new(kept: &Kept) -> Self {
        let field = |text: &str| rune::TextEdit::new(text);
        let offered = kept.address.is_empty();
        Self {
            address: field(if offered {
                &kept.offered
            } else {
                &kept.address
            }),
            key: field(""),
            name: field(&kept.name),
            unit: field(&kept.unit),
            every: field(&kept.every.to_string()),
            low: field(&kept.low.to_string()),
            high: field(&kept.high.to_string()),
        }
    }
}

pub fn read(s: &Deck, id: u64) -> Kept {
    let saved = s.work.config(id).unwrap_or_default().0;
    Kept::read(&saved)
}

/// Changes one widget, and keeps it.
pub fn keep(s: &mut Deck, id: u64, change: impl FnOnce(&mut Kept)) {
    let before = read(s, id);
    let mut kept = before.clone();
    change(&mut kept);
    if kept != before {
        s.work.set(id, kept.write(), 0);
        save(s)
    }
}

/// Writes what is kept into the fields.
pub fn select(s: &mut Deck, id: u64) {
    s.own_setup = Setup::new(&read(s, id))
}
