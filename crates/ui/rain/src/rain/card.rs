//! What the card says before it rains.
use super::*;
use margo_ui_kit::rain::Told;
use needs::Need;

/// What it is, and where and when.
pub fn says(told: &Told, now: i64) -> [String; 2] {
    let kind = if told.snow { "snow" } else { "rain" };
    let title = match told.start - now {
        ..=0 => t!("weather-rain-now", kind = kind),
        left => t!("weather-rain-in", kind = kind, count = (left + 59) / 60),
    };
    [title, format!("{}  ·  {}", told.place, clock(told.start))]
}

/// Whether the card waits to be seen.
pub fn waits(s: &Deck) -> bool {
    s.rain.lock().unwrap().told(now()).is_some()
}

pub fn need(s: &Deck) -> Option<Need> {
    let now = now();
    let words = says(s.rain.lock().unwrap().told(now)?, now);
    let close = |s: &mut Deck| s.rain.lock().unwrap().dismiss();
    Some(Need::new("rain", "rain", words).main("rain-dismiss", t!("prefs-dismiss"), close))
}
