//! The card at the top of the display before it rains.
use super::*;
use margo_ui_kit::rain::Told;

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

pub fn card(s: &Deck, w: f32, h: f32) -> Option<El> {
    let now = now();
    let [title, about] = says(s.rain.lock().unwrap().told(now)?, now);
    let close = |s: &mut Deck| s.rain.lock().unwrap().dismiss();
    let card = remind::card(s, [w, h], "rain", "rain", [&title, &about], close);
    Some(card)
}
