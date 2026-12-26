//! Several named timers and daily alarms in one widget. They keep running on other
//! screens and after a restart, and ring until someone taps them, or for two minutes.
pub use margo_services_timers::timers::*;

use super::*;

pub fn read(s: &Deck, id: u64) -> Vec<Timer> {
    let saved = s
        .work
        .config(id)
        .and_then(|v| serde_json::from_str::<Vec<Timer>>(&v.0).ok());
    let mut all = saved.unwrap_or_else(|| {
        vec![
            Timer::new(t!("timers-tea"), 180),
            Timer::new(t!("timers-break"), 900),
            Timer::new(t!("timers-food"), 1500),
        ]
    });
    all.truncate(LIMIT);
    all
}

pub fn select(s: &mut Deck, id: u64, i: usize) {
    s.timer = i;
    let name = read(s, id).get(i).map(|t| t.name.clone());
    s.work_input = rune::TextEdit::new(name.unwrap_or_default())
}

#[cfg(any(test, feature = "testing"))]
pub fn timer_names(s: &Deck, id: u64) -> Vec<String> {
    read(s, id).into_iter().map(|t| t.name).collect()
}
