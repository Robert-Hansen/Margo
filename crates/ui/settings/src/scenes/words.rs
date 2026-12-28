//! What a line of the list says.
use super::*;

pub fn clock(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// The short name of a sensor, and what stands behind its values.
pub fn sensor(s: &Deck, key: &str) -> Option<(String, &'static str)> {
    let mut all = devices::catalogue(s).into_iter();
    all.find(|v| v.key == key)
        .map(|v| (called(&v).to_owned(), v.unit))
}

/// The long name has the maker of the part in it.
pub fn called(v: &devices::Sensor) -> &str {
    if v.short.is_empty() {
        &v.name
    } else {
        &v.short
    }
}

pub fn level(level: f32, unit: &str) -> String {
    format!("{level:.0} {unit}").trim_end().into()
}

pub fn glyph(when: &When) -> &'static str {
    match when {
        When::Game => "play",
        When::Call => "headphones",
        When::Time(..) => "time",
        When::Night => "moon",
        When::Day => "sun",
        When::Home | When::Away => "home",
        When::App(_) => "maximize",
        When::Sensor { .. } => "temp",
        When::Meeting(_) => "calendar",
    }
}

/// What it waits for, in words.
fn when(s: &Deck, when: &When) -> String {
    match when {
        When::Game => t!("scenes-when-game").into(),
        When::Call => t!("scenes-when-call").into(),
        When::Time(from, to) => t!("scenes-when-time", from = clock(*from), to = clock(*to)),
        When::Night => t!("scenes-when-night").into(),
        When::Day => t!("scenes-when-day").into(),
        When::Home => t!("scenes-when-home").into(),
        When::Away => t!("scenes-when-away").into(),
        When::App(name) if name.is_empty() => t!("scenes-when-app").into(),
        When::App(name) => {
            let what = t!("profiles-is-open", app = profiles::app(name));
            t!("profiles-when", what = what)
        }
        When::Sensor {
            key,
            above,
            level: at,
        } => {
            let (name, unit) = sensor(s, key).unwrap_or_else(|| (t!("scenes-a-sensor").into(), ""));
            let level = level(*at, unit);
            if *above {
                t!("scenes-when-above", name = name, level = level)
            } else {
                t!("scenes-when-below", name = name, level = level)
            }
        }
        When::Meeting(early) => t!("scenes-when-meeting", count = *early),
    }
}

/// What it waits for, and what has to be true besides.
pub fn sentence(s: &Deck, v: &Scene) -> String {
    let all = [
        (v.home, t!("scenes-if-home")),
        (v.weekdays, t!("scenes-if-weekday")),
        (v.calm, t!("scenes-if-calm")),
    ];
    let all = all.into_iter().filter(|c| c.0).map(|c| c.1.to_owned());
    let what = all.reduce(|a, b| t!("profiles-both", a = a, b = b));
    let when = when(s, &v.when);
    match what {
        Some(what) => t!("scenes-if", when = when, what = what),
        None => when,
    }
}

/// The scenes of the house by name, as far as they are known.
pub fn house(s: &Deck) -> Vec<(String, String)> {
    let hub = s.links.lock().unwrap();
    let all = hub.house.scenes().iter();
    all.map(|v| (v.id.clone(), v.name.clone())).collect()
}

/// The Macro buttons on all screens, by name.
pub fn buttons(s: &Deck) -> Vec<(u64, String)> {
    let all = s.layouts.iter().flatten();
    let all = all.filter(|r| r.kind == kinds::MACRO && r.id != 0);
    all.map(|r| (r.id, folder::Folder::read(s, r.id).name))
        .collect()
}

/// What it changes, each with a symbol.
pub fn changes(s: &Deck, v: &Scene) -> Vec<(&'static str, String)> {
    let mut list = Vec::new();
    if let Some(p) = v.screen.filter(|p| *p < s.layouts.len()) {
        list.push(("screen", t!("scenes-to-screen", name = display_name(s, p))))
    }
    if let Some(level) = v.volume {
        list.push(("speaker", t!("scenes-to-volume", level = level)))
    }
    if v.dim {
        list.push(("moon", t!("scenes-to-dim").into()))
    }
    if let Some(lights) = &v.lights {
        let text = match lights.level {
            0 => t!("folder-lights-off").into(),
            level => t!("scenes-to-lights", level = level),
        };
        list.push(("light", text))
    }
    if let Some(theme) = &v.theme {
        let mut all = themes::all().iter().copied();
        if let Some(theme) = all.find(|t| t.slug() == *theme) {
            list.push(("theme", theme.name().into()))
        }
    }
    if v.tell {
        list.push(("bell", t!("scenes-tell").into()))
    }
    if let Some(id) = v.button {
        let name = buttons(s).into_iter().find(|b| b.0 == id);
        list.push(("bolt", name.map_or(t!("widgets-macro").into(), |b| b.1)))
    }
    if let Some(id) = &v.house {
        let name = house(s).into_iter().find(|h| h.0 == *id);
        list.push(("star", name.map_or(t!("scenes-house").into(), |h| h.1)))
    }
    list
}

/// What has to be set up before Margo can tell when it is time.
pub fn missing(s: &Deck, v: &Scene) -> Option<&'static str> {
    if matches!(v.when, When::Night | When::Day) && s.data.weather.is_none() {
        let city = &s.data.city;
        if city.is_empty() {
            return Some(t!("scenes-needs-place"));
        }
        if s.scenes.last_sun(city).is_none() {
            return Some(t!("scenes-needs-sun"));
        }
    }
    if v.home || matches!(v.when, When::Home | When::Away) {
        let hub = s.links.lock().unwrap();
        if !hub.used.on(Service::Unifi) || hub.unifi.kept.people.is_empty() {
            return Some(t!("scenes-needs-people"));
        }
    }
    let meeting = matches!(v.when, When::Meeting(_));
    let calendar = !s.work.calendar().is_empty() || s.work.own_calendar(&s.layouts);
    (meeting && !calendar).then(|| t!("scenes-needs-calendar"))
}
