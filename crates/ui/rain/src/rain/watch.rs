//! Looks for new forecasts, and tells when it is about to rain.
use super::*;
use margo_ui_kit::rain;

/// Look once a second, on the controller. `visible` says whether its window can be seen.
pub fn watch(s: &mut Deck, visible: bool) {
    if s.access.viewer || s.rain.lock().unwrap().posed {
        return;
    }
    let here = s.layouts.get(s.page);
    let here = here.is_some_and(|page| page.iter().any(|r| r.kind == kinds::RAIN));
    let seen = here && (visible || s.active && !s.strip.still());
    let now = now();
    rain::watch(&s.rain, telemetry::location(), seen, now);
    let told = s.rain.lock().unwrap().remind(now);
    if let Some(told) = told {
        tell(s, &told, now)
    }
}

/// A card on the display, or a message in the window where there is no display. What came while
/// nobody was there is always a message. It stays until somebody closes it.
pub fn tell(s: &mut Deck, told: &rain::Told, now: i64) {
    if s.active && !told.missed {
        return;
    }
    let text = if told.missed {
        let time = clock(told.start);
        t!("weather-rain-missed", city = told.place, time = time)
    } else {
        let [title, about] = card::says(told, now);
        format!("{title} · {about}")
    };
    s.notices.push(notices::check(text), Instant::now());
    if let Some(notice) = s.notices.all.last_mut() {
        notice.until = None
    }
}
