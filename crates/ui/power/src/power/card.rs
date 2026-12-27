//! Looks for new prices, and tells when it is time to start something.
use super::*;
use margo_ui_kit::power::{Told, Zone};

/// What to start, and for how long that is cheapest.
pub fn says(told: &Told, zone: Zone) -> [String; 2] {
    let (from, until) = (clock(told.at, zone), clock(told.until, zone));
    [
        t!("power-tell", job = NAMES[told.job]),
        t!("power-tell-about", from = from, until = until),
    ]
}

/// Whether the card waits to be seen.
pub fn waits(s: &Deck) -> bool {
    s.power.lock().unwrap().told(now()).is_some()
}

/// The card at the top of the display.
pub fn card(s: &Deck, w: f32, h: f32) -> Option<El> {
    let (told, zone) = {
        let state = s.power.lock().unwrap();
        (*state.told(now())?, state.zone())
    };
    let [title, about] = says(&told, zone);
    let close = |s: &mut Deck| s.power.lock().unwrap().dismiss(now());
    let words = [title.as_str(), &about];
    let icon = NAMES[told.job];
    Some(remind::card(s, [w, h], "power", icon, words, close))
}

/// Look once a second, on the controller. `visible` says whether its window can be seen.
pub fn watch(s: &mut Deck, visible: bool) {
    if s.access.viewer || s.power.lock().unwrap().posed {
        return;
    }
    let here = s.layouts.get(s.page);
    let here = here.is_some_and(|page| page.iter().any(|r| r.kind == kinds::POWER));
    let seen = here && (visible || s.active && !s.strip.still());
    let now = now();
    service::watch(&s.power, telemetry::location(), seen, now);
    service::follow(s);
    let told = s.power.lock().unwrap().remind(now);
    for told in told {
        tell(s, &told)
    }
}

/// A message in the window where there is no display for the card. What came while nobody was
/// there is always a message.
pub fn tell(s: &mut Deck, told: &Told) {
    if s.active && !told.missed {
        return;
    }
    let zone = s.power.lock().unwrap().zone();
    let text = if told.missed {
        let time = clock(told.at, zone);
        t!("power-missed", job = NAMES[told.job], time = time)
    } else {
        let [title, about] = says(told, zone);
        format!("{title} · {about}")
    };
    remind::message(s, text)
}
