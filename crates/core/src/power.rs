//! The price of power, and what its settings hold while people type.
pub use margo_services_power::*;

use super::*;

/// The menus and fields in the settings of the widget.
#[derive(Default)]
pub struct Setup {
    pub form: Form,
    pub source: rune_kit::ComboboxState,
    pub currency: rune_kit::ComboboxState,
    /// The currency that the prices in the fields are in.
    code: &'static str,
}

/// Writes what is kept into the fields.
pub fn select(s: &mut Deck) {
    let mut state = s.power.lock().unwrap();
    state.load();
    let money = state.money();
    s.power_setup = Setup {
        form: Form::new(state.kept(), money),
        code: money.code,
        ..Setup::default()
    }
}

/// Another place, area or currency has other fees and units.
pub fn follow(s: &mut Deck) {
    let code = s.power.lock().unwrap().money().code;
    if code != s.power_setup.code {
        select(s)
    }
}
