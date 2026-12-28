//! What happens by itself: looks at what lasts now, and changes the screen, the sound, the
//! lights and more.
mod form;
#[cfg(test)]
mod tests;
mod words;

pub use form::settings;
pub use margo_ui_profiles::scenes::*;
pub use words::{changes, glyph, missing, sentence};

use super::*;
use chrono::{Datelike, Timelike};
use needs::Need;
use used::Service;

fn set_volume(id: &str, level: f32) {
    if let Some((_, tx)) = FEED.get() {
        let _ = tx.send(telemetry::Change::Level(id.into(), Some(level)));
    }
}

fn show(s: &mut Deck, page: usize) {
    if page >= s.layouts.len() || page == s.page || profiles::busy(s) {
        return;
    }
    if (2..SETUP).contains(&s.panel) {
        s.panel = page + 2
    }
    select_page(s, page)
}

/// What the lines of now want. Where several do, the highest in the list counts.
fn wish(s: &Deck) -> Wish {
    let mut wish = Wish::default();
    let book = &s.profiles.book;
    for line in book.lines() {
        let profiles::Line::Event(i) = line else {
            continue;
        };
        let v = &s.scenes.scenes[i];
        let now = s.scenes.now[i];
        if !now.active {
            continue;
        }
        wish.dim |= v.dim;
        if wish.theme.is_none()
            && let Some(theme) = &v.theme
        {
            wish.theme = themes::all().iter().copied().find(|t| t.slug() == *theme)
        }
        if now.late {
            continue;
        }
        // A rule above it already says what is on the display.
        if !book.above(i, &s.profiles.apps) {
            wish.screen = wish.screen.or(v.screen.map(|p| (p, v.back)))
        }
        wish.volume = wish.volume.or(v.volume.map(|l| (l, v.back)));
        let lights = || v.lights.clone().map(|l| (l, v.back));
        wish.lights = wish.lights.or_else(lights)
    }
    wish
}

/// Changes the lights, and puts the ones back that nothing changes any more.
fn light(s: &mut Deck, old: Option<(Lights, bool)>, new: Option<(Lights, bool)>) {
    let mut hub = s.links.lock().unwrap();
    let lamp = |v: &Option<(Lights, bool)>| v.as_ref().map(|v| v.0.lamp.clone());
    let same = lamp(&old) == lamp(&new);
    if let Some((was, back)) = old.filter(|_| !same) {
        let (lit, level) = s.scenes.before.lights.take().unwrap_or_default();
        if back && (lit || was.level > 0) {
            set(&mut hub, was.lamp.as_deref(), lit, level)
        }
    }
    if let Some((now, _)) = new {
        if !same {
            s.scenes.before.lights = Some(match &now.lamp {
                None => (hub.lit(), hub.lit().then_some(100.)),
                Some(id) => {
                    let mut rows = hub.lamps.rows.iter();
                    rows.find(|l| l.id == *id)
                        .map_or_default(|l| (l.on, l.level))
                }
            })
        }
        let level = f32::from(now.level);
        let on = now.level > 0;
        set(&mut hub, now.lamp.as_deref(), on, on.then_some(level))
    }
}

fn set(hub: &mut links::Hub, lamp: Option<&str>, on: bool, level: Option<f32>) {
    let level = level.filter(|_| on);
    match lamp {
        Some(id) => hub.lamp(id, on, level),
        None => {
            let _ = hub.all(on, level);
        }
    }
}

/// Changes what is different from before, and puts back what nothing changes any more.
fn settle(s: &mut Deck) {
    let new = wish(s);
    let old = std::mem::replace(&mut s.scenes.wish, new.clone());
    if new == old {
        return;
    }
    if new.screen != old.screen {
        if let Some((page, _)) = new.screen {
            if old.screen.is_none() {
                s.scenes.before.page = Some((s.profile, s.page))
            }
            show(s, page)
        } else if let Some((page, back)) = old.screen
            && let Some((profile, before)) = s.scenes.before.page.take()
            // Leave a screen alone that someone chose in the meantime.
            && (back && profile == s.profile && page == s.page)
        {
            show(s, before)
        }
    }
    if new.volume != old.volume {
        if let Some((level, _)) = new.volume {
            if let Some(c) = s.data.channels.iter().find(|c| c.id.starts_with("Output:")) {
                let now = (c.id.clone(), c.level);
                set_volume(&c.id, f32::from(level) / 100.);
                if old.volume.is_none() {
                    s.scenes.before.volume = Some(now)
                }
            }
        } else if let Some((id, level)) = s.scenes.before.volume.take()
            && old.volume.is_some_and(|v| v.1)
        {
            set_volume(&id, level)
        }
    }
    if new.lights != old.lights {
        light(s, old.lights, new.lights)
    }
    if new.dim != old.dim {
        s.strip.forced = new.dim
    }
}

/// The minute of the day of a time such as 07:12.
fn minute(time: &str) -> Option<u16> {
    let (hour, minute) = time.split_once(':')?;
    let minute = hour.parse::<u16>().ok()? * 60 + minute.parse::<u16>().ok()?;
    (minute < DAY).then_some(minute)
}

fn facts(s: &Deck) -> Facts {
    let now = themes::clock();
    let state = &s.scenes;
    let weather = s.data.weather.as_ref();
    // The sun rises whether the weather service answers or not.
    let sun = weather.and_then(|v| Some([minute(&v.rise)?, minute(&v.set)?]));
    let sun = sun.or(state.last_sun(&s.data.city));
    let apps = &s.profiles.apps.names;
    let keys: Vec<_> = state.sensors().collect();
    let sensors = if keys.is_empty() {
        Vec::new()
    } else {
        let all = devices::catalogue(s).into_iter();
        let wanted = all.filter(|v| keys.contains(&v.key.as_str()));
        wanted.filter_map(|v| Some((v.key, v.value?))).collect()
    };
    let meetings = state
        .wants_meetings()
        .then(|| s.work.meetings(&s.layouts, now.timestamp()));
    let hub = s.links.lock().unwrap();
    let console = &hub.unifi;
    let known = console.ready() && console.clients.is_some() && !console.kept.people.is_empty();
    Facts {
        game: state.wants_games() && game::playing(),
        call: hub.call,
        minute: (now.hour() * 60 + now.minute()) as u16,
        weekday: now.weekday().num_days_from_monday() as u8,
        sun,
        home: known.then(|| console.kept.people.iter().any(|p| p.home)),
        apps: (!apps.is_empty()).then(|| apps.clone()),
        sensors,
        meetings: meetings.flatten(),
    }
}

/// Runs once a second on the controller.
pub fn tick(s: &mut Deck) {
    let facts = facts(s);
    s.scenes.keep_sun(&s.data.city, facts.sun);
    follow(s, &facts)
}

pub fn follow(s: &mut Deck, facts: &Facts) {
    for i in s.scenes.follow(facts) {
        begin(s, i, facts)
    }
    settle(s)
}

/// Does what happens once, when a line begins.
fn begin(s: &mut Deck, i: usize, facts: &Facts) {
    let v = s.scenes.scenes[i].clone();
    if v.tell {
        tell(s, i, &v, facts)
    }
    if let Some(id) = v.button.filter(|id| folder::is_macro(s, *id)) {
        folder::start(s, id)
    }
    if let Some(scene) = &v.house {
        let mut hub = s.links.lock().unwrap();
        if hub.used.on(Service::Home) {
            let order = hub.house.start(scene);
            hub.to_house(order)
        }
    }
}

fn tell(s: &mut Deck, i: usize, v: &Scene, facts: &Facts) {
    let time = themes::clock().format("%H:%M").to_string();
    let line = sentence(s, v);
    let value = facts
        .sensors
        .iter()
        .find(|(key, _)| matches!(&v.when, When::Sensor { key: wanted, .. } if wanted == key));
    let sensor =
        value.and_then(|(key, _)| devices::catalogue(s).into_iter().find(|v| v.key == *key));
    let (title, about) = match sensor {
        Some(sensor) => (
            format!("{}: {}", words::called(&sensor), sensor.display()),
            format!("{line}  ·  {time}"),
        ),
        None => (line, time),
    };
    remind::message(s, format!("{title}  ·  {about}"));
    let told = &mut s.scenes.told;
    told.retain(|t| t.line != i);
    told.push(Told {
        line: i,
        title,
        about,
    })
}

/// What a line has to say, on the card at the side of the display.
pub fn need(s: &Deck) -> Option<Need> {
    let told = s.scenes.told.first()?;
    let line = told.line;
    let words = [told.title.clone(), told.about.clone()];
    let close = move |s: &mut Deck| s.scenes.told.retain(|t| t.line != line);
    let need = Need::new(format!("scene-{line}-{}", told.about), "bell", words);
    Some(need.main("scene-dismiss", t!("prefs-dismiss"), close))
}

fn save(s: &mut Deck) -> bool {
    let bytes = serde_json::to_vec(&s.scenes.scenes).unwrap();
    let saved = !profiles::stored() || profiles::write(0, FILE, &bytes).is_ok();
    if !saved {
        s.status = t!("scenes-not-saved").into()
    }
    saved
}

pub fn change(s: &mut Deck, i: usize, edit: impl Fn(&mut Scene)) {
    let v = &mut s.scenes.scenes[i];
    let when = v.when.clone();
    edit(v);
    if v.when != when {
        s.scenes.restart(i)
    }
    save(s);
}

/// Adds a line at the end of the list, and opens it.
pub fn add(s: &mut Deck) {
    let mut book = s.profiles.book.clone();
    let i = s.scenes.scenes.len();
    let mut lines = book.lines();
    lines.push(profiles::Line::Event(i));
    book.order.events.push(0);
    book.arrange(&lines);
    s.scenes.scenes.push(Scene {
        on: true,
        when: When::Time(8 * 60, 16 * 60),
        ..Scene::default()
    });
    s.scenes.now.push(Now::default());
    if save(s) && profiles::commit(s, book) {
        s.scenes.open = Some(i);
        access::audit(s, "add automation", i + 1)
    } else {
        s.scenes.remove(i);
        save(s);
    }
}

pub fn remove(s: &mut Deck, i: usize) {
    let mut book = s.profiles.book.clone();
    book.drop_event(i);
    if profiles::commit(s, book) {
        s.scenes.remove(i);
        save(s);
        settle(s);
        access::audit(s, "remove automation", i + 1)
    }
}
