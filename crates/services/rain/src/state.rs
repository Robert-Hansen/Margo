//! What Margo knows about the rain, and when it asks again. The settings window and the touch
//! display share it.
use super::{
    ask::{Answer, Ask, LOST, Said, ask, nordic},
    remind::{STAYS, load, save},
    *,
};
use std::sync::{Arc, Mutex};

mod sample;

pub type Shared = Arc<Mutex<State>>;

/// An older forecast says too little about the next minutes.
const OLD: i64 = 30 * MINUTE;
/// A forecast that ends sooner is of no use.
const SHORT: i64 = 15 * MINUTE;
/// How often Open-Meteo is asked.
const QUARTER: i64 = 15 * MINUTE;
/// How often a reminder looks while nobody sees the widget: when rain is far away, or near.
const FAR: i64 = 15 * MINUTE;
const NEAR: i64 = 5 * MINUTE;

/// The last answer of a service, and when to ask it again.
pub struct Slot<T> {
    value: Option<T>,
    read: i64,
    next: i64,
    /// How often it failed since it last worked.
    fails: u32,
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Self::later(0)
    }
}

impl<T> Slot<T> {
    pub fn read(value: T, now: i64) -> Self {
        Self {
            value: Some(value),
            read: now,
            next: now + QUARTER,
            fails: 0,
        }
    }

    pub fn later(next: i64) -> Self {
        Self {
            value: None,
            read: 0,
            next,
            fails: 0,
        }
    }

    /// Nothing came. The next try is after `wait`, and later each time.
    fn lost(&mut self, wait: i64, now: i64) {
        self.next = now + (wait << self.fails.min(4)).min(QUARTER.max(wait));
        self.fails += 1
    }

    fn fresh(&self, now: i64) -> Option<&T> {
        self.value.as_ref().filter(|_| now - self.read < OLD)
    }

    /// Whether to ask, at most so often.
    fn due(&self, rest: i64, now: i64) -> bool {
        // A clock that was set back must not stop it for hours.
        now >= self.next.max(self.read + rest) || now < self.read
    }
}

#[derive(Default)]
pub struct State {
    place: Option<Place>,
    met: Slot<Rain>,
    wide: Slot<Wide>,
    /// The date of the last answer of MET Norway.
    changed: Option<String>,
    /// MET Norway does not know this place.
    outside: bool,
    busy: bool,
    /// Whether there was an answer about this place, good or not.
    tried: bool,
    failing: bool,
    /// Whether the reminder of the last time was read.
    loaded: bool,
    reminder: Option<Reminder>,
    told: Option<Told>,
    /// Made-up weather for a picture. Nothing replaces it.
    pub posed: bool,
}

fn useful(rain: &Rain, now: i64) -> bool {
    rain.end() >= now + SHORT
}

impl State {
    pub fn city(&self) -> Option<&str> {
        self.place.as_ref().map(|p| p.0.as_str())
    }

    /// The best forecast there is.
    pub fn rain(&self, now: i64) -> Option<&Rain> {
        let wide = self.wide.fresh(now).map(|w| &w.rain);
        let mut all = [self.met.fresh(now), wide].into_iter().flatten();
        all.find(|rain| useful(rain, now))
    }

    /// The full hours that come.
    pub fn hours(&self, now: i64) -> impl Iterator<Item = &Hour> {
        let all = self.wide.value.iter().flat_map(|w| &w.hours);
        all.filter(move |h| h.at > now)
    }

    pub fn story(&self, now: i64) -> Option<Story> {
        let rain = self.rain(now)?;
        Some(story(rain, self.snow(rain), now))
    }

    fn snow(&self, rain: &Rain) -> bool {
        let wide = || self.wide.value.as_ref()?.rain.snow;
        let cold = || {
            self.wide
                .value
                .as_ref()?
                .hours
                .first()
                .map(|h| h.temp < 0.5)
        };
        rain.snow.or_else(wide).or_else(cold).unwrap_or(false)
    }

    /// Whether the first forecast is still on its way.
    pub fn waits(&self, now: i64) -> bool {
        // After a failure the reason stays while it tries again. A forecast that just got too
        // old is replaced in a moment.
        self.rain(now).is_none() && !(self.tried && self.failing)
    }

    pub fn reminder(&self) -> Option<&Reminder> {
        self.reminder.as_ref()
    }

    /// Whether there is something that a reminder could tell.
    pub fn can_remind(&self, now: i64) -> bool {
        let story = self.story(now);
        story.is_some_and(|story| Reminder::new(&story, now).is_some())
    }

    /// Sets the reminder, or takes it back.
    pub fn toggle(&mut self, now: i64) {
        self.reminder = match self.reminder {
            Some(_) => None,
            None => self.story(now).and_then(|s| Reminder::new(&s, now)),
        };
        save(self.reminder.as_ref())
    }

    /// What the card on the display says.
    pub fn told(&self, now: i64) -> Option<&Told> {
        let told = self.told.as_ref();
        told.filter(|t| !t.missed && now < t.start + STAYS)
    }

    pub fn dismiss(&mut self) {
        self.told = None
    }

    /// What there is to tell now. It is told once.
    pub fn remind(&mut self, now: i64) -> Option<Told> {
        if !self.loaded {
            self.loaded = true;
            self.reminder = load()
        }
        let story = self.story(now);
        let before = self.reminder.clone();
        let reminder = self.reminder.as_mut()?;
        let missed = reminder.missed(now);
        if !missed && let Some(story) = &story {
            reminder.follow(story, now)
        }
        if !missed && !reminder.due(now) {
            if self.reminder != before {
                save(self.reminder.as_ref())
            }
            return None;
        }
        let told = Told {
            start: reminder.start.unwrap_or(now),
            snow: story.is_some_and(|s| s.snow),
            place: self.city().unwrap_or_default().into(),
            missed,
        };
        self.reminder = None;
        self.told = Some(told.clone());
        save(None);
        Some(told)
    }

    /// Whom to ask now, if anybody. `seen` says whether the widget is on screen.
    fn plan(&mut self, place: Option<Place>, seen: bool, now: i64) -> Option<Ask> {
        if self.place != place {
            // It rains at another time there.
            if let Some(reminder) = self.reminder.as_mut().filter(|_| self.place.is_some()) {
                reminder.start = None
            }
            *self = Self {
                place,
                reminder: self.reminder.take(),
                told: self.told.take(),
                loaded: self.loaded,
                ..Self::default()
            }
        }
        let place = self.place.clone()?;
        if self.busy || !seen && self.reminder.is_none() {
            return None;
        }
        let start = self.reminder.as_ref().and_then(|r| r.start);
        let rest = match start {
            _ if seen => 0,
            Some(start) if start - now < 3 * FAR => NEAR,
            _ => FAR,
        };
        let nordic = !self.outside && nordic(&place);
        // Nobody sees the hours, so a reminder only needs one of the two.
        let covered = nordic && self.met.fresh(now).is_some_and(|r| useful(r, now));
        let met = nordic && self.met.due(rest, now);
        let wide = self.wide.due(rest, now) && (seen || !covered);
        if !met && !wide {
            return None;
        }
        self.busy = true;
        let known = self.met.value.as_ref().and(self.changed.clone());
        Some(Ask {
            place,
            met: met.then_some(known),
            wide,
        })
    }

    fn take(&mut self, answer: Answer, now: i64) {
        // Somebody chose another place meanwhile.
        if self.place.as_ref() != Some(&answer.place) {
            return;
        }
        self.busy = false;
        self.tried = true;
        if let Some(met) = answer.met {
            if met.said == Said::Failed {
                self.met.lost(met.wait, now)
            } else {
                self.met.next = now + met.wait;
                self.met.fails = 0
            }
            match met.said {
                Said::Rain(rain) => {
                    self.met.value = Some(rain);
                    self.met.read = now;
                    self.changed = met.changed
                }
                Said::Same => self.met.read = now,
                Said::Outside => self.outside = true,
                Said::Failed => {}
            }
        }
        match answer.wide {
            Some(Some(wide)) => self.wide = Slot::read(wide, now),
            Some(None) => self.wide.lost(LOST, now),
            None => {}
        }
        let failing = self.rain(now).is_none();
        if std::mem::replace(&mut self.failing, failing) == failing {
            return;
        }
        if failing {
            margo_log::warning("weather", "There is no forecast for rain")
        } else {
            margo_log::info("weather", "There is a forecast for rain again")
        }
    }
}

/// Asks for a new forecast when it is time for that. `seen` says whether the widget is on screen.
pub fn watch(shared: &Shared, place: Option<Place>, seen: bool, now: i64) {
    let wanted = shared.lock().unwrap().plan(place, seen, now);
    if let Some(wanted) = wanted {
        let shared = shared.clone();
        std::thread::spawn(move || {
            let answer = ask(wanted);
            let now = chrono::Utc::now().timestamp();
            shared.lock().unwrap().take(answer, now)
        });
    }
}

#[cfg(test)]
mod tests;
