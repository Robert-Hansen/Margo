//! What Margo knows about the price of electricity, and when it asks again. The settings window
//! and the touch display share it.
use super::{
    ask::{Answer, Ask, ask},
    kept::Kept,
    *,
};
use chrono::{Days, Timelike};
use std::sync::{Arc, Mutex};

mod sample;

pub type Shared = Arc<Mutex<State>>;

/// How long to wait when the prices for tomorrow are not there yet.
const AGAIN: i64 = 15 * MINUTE;
/// How long to wait after the first failure. Each further one doubles it, up to an hour.
const LOST: i64 = 90;
/// Somebody who keeps touching it does not ask more often than this, in seconds.
const CALM: i64 = 5;
/// Later than this after the time, a reminder comes as a message.
const MISSED: i64 = 10 * MINUTE;

/// What a price has in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Adds {
    Nothing,
    Tax,
    Transport,
    Both,
    /// People typed it themselves.
    Own,
}

/// The prices of today and what is known of tomorrow, with everything that is added to them.
pub struct Prices {
    pub slots: Vec<Slot>,
    pub money: &'static Money,
    pub adds: Adds,
}

/// Why there are no prices.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    NoPlace,
    /// The first answer is on its way.
    Waits,
    /// Nobody publishes them there.
    Outside,
    /// The service does not answer.
    Silent,
    /// Nobody typed them.
    Untyped,
}

/// When to start the chosen thing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Advice {
    pub at: i64,
    pub until: i64,
    /// How much less it costs than now.
    pub less: f64,
}

/// What Margo tells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Told {
    pub job: usize,
    pub at: i64,
    pub until: i64,
    /// Nobody could be told in time.
    pub missed: bool,
}

#[derive(Default)]
pub struct State {
    place: Option<Place>,
    kept: Kept,
    /// Whether the settings of the last time were read.
    loaded: bool,
    /// The prices of an area, as they were published.
    known: Option<(&'static Area, Vec<Slot>)>,
    /// When to ask again, when that was decided, and what failed since it last worked.
    next: i64,
    read: i64,
    fails: u32,
    busy: bool,
    /// The service answered, but without a price for that moment.
    bare: bool,
    /// Somebody touched the widget to ask again.
    touched: bool,
    told: Vec<Told>,
    /// Made-up prices for a picture. Nothing replaces them.
    pub posed: bool,
}

impl State {
    pub fn city(&self) -> Option<&str> {
        self.place.as_ref().map(|p| p.0.as_str())
    }

    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    /// Changes something that is kept.
    pub fn keep(&mut self, change: impl FnOnce(&mut Kept)) {
        self.load();
        let before = self.area();
        change(&mut self.kept);
        if self.area() != before {
            (self.next, self.fails, self.bare) = (0, 0, false)
        }
        self.kept.save()
    }

    /// Asks again now, because somebody touched it.
    pub fn again(&mut self, now: i64) {
        if !self.busy && (now - self.read).abs() >= CALM {
            self.next = 0;
            self.touched = true
        }
    }

    /// The time zone of the place, once that is known.
    fn there(&self) -> Option<&str> {
        let (place, name) = self.kept.zone.as_ref()?;
        (Some(place) == self.place.as_ref()).then_some(name)
    }

    /// Whose prices it shows, unless people type their own.
    pub fn area(&self) -> Option<&'static Area> {
        match &self.kept.choice {
            Choice::Own => None,
            Choice::Area(id) => area(id),
            Choice::Auto => Area::of(self.place.as_ref()?, self.there()?),
        }
    }

    /// The clock that the times are on.
    pub fn zone(&self) -> Zone {
        match &self.kept.choice {
            Choice::Area(id) => area(id)?.zone(),
            _ => self.there()?.parse().ok(),
        }
    }

    pub fn money(&self) -> &'static Money {
        if let Some(area) = self.area() {
            return money(area.currency).unwrap_or(&money::NONE);
        }
        let chosen = self.kept.own.currency.as_deref().and_then(money);
        let there = || Money::at(self.zone());
        chosen.or_else(there).unwrap_or(&money::NONE)
    }

    /// None when it is not known what electricity costs now.
    pub fn prices(&self, now: i64) -> Option<Prices> {
        let money = self.money();
        let (slots, adds) = if self.kept.choice == Choice::Own {
            (self.kept.own.slots(now, self.zone()), Adds::Own)
        } else {
            let here = self.area()?;
            let (_, slots) = self.known.as_ref().filter(|(a, _)| *a == here)?;
            let fees = self.kept.fees(here).cloned().unwrap_or_default();
            let adds = match (fees.add != 0., fees.tax != 0.) {
                _ if here.source == Source::Octopus => Adds::Both,
                (true, true) => Adds::Both,
                (true, false) => Adds::Transport,
                (false, true) => Adds::Tax,
                (false, false) => Adds::Nothing,
            };
            let paid = |s: &Slot| Slot {
                price: fees.on(s.price),
                ..*s
            };
            (slots.iter().map(paid).collect(), adds)
        };
        let known = slots.iter().any(|s| s.at <= now && s.until > now);
        known.then_some(Prices { slots, money, adds })
    }

    pub fn why(&self) -> Why {
        match self.kept.choice {
            Choice::Own => Why::Untyped,
            Choice::Auto if self.place.is_none() => Why::NoPlace,
            Choice::Auto if self.there().is_some() && self.area().is_none() => Why::Outside,
            _ if (self.fails > 0 || self.bare) && !self.touched => Why::Silent,
            _ => Why::Waits,
        }
    }

    pub fn job(&self) -> usize {
        self.kept.job
    }

    /// When to start the chosen thing. None when the prices are not known for long enough. The
    /// time of a reminder stays, whatever the prices do.
    pub fn advice(&self, prices: &Prices, now: i64) -> Option<Advice> {
        if let Some(&Reminder { at, until, .. }) = self.reminder() {
            let cost = |from, to| average(&prices.slots, from, to);
            let less = || Some(cost(now, now + until - at)? - cost(at, until)?);
            let less = less().unwrap_or_default() * self.kept.jobs[self.kept.job].kwh;
            let less = if prices.money.nothing(less) { 0. } else { less };
            return Some(Advice { at, until, less });
        }
        let job = self.kept.jobs[self.kept.job];
        let long = i64::from(job.minutes) * MINUTE;
        let best = cheapest(&prices.slots, long, now)?;
        let less = best.less * job.kwh;
        Some(if prices.money.nothing(less) {
            Advice {
                at: now,
                until: now + long,
                less: 0.,
            }
        } else {
            Advice {
                at: best.at,
                until: best.until,
                less,
            }
        })
    }

    /// The reminder for the chosen thing.
    pub fn reminder(&self) -> Option<&Reminder> {
        self.kept.reminders.iter().find(|r| r.job == self.kept.job)
    }

    /// Whether the time to start is one that a reminder could tell.
    pub fn can_remind(&self, now: i64) -> bool {
        let advice = || self.advice(&self.prices(now)?, now);
        advice().is_some_and(|a| a.at > now)
    }

    /// Sets the reminder, or takes it back.
    pub fn toggle(&mut self, now: i64) {
        self.load();
        let job = self.kept.job;
        let before = self.kept.reminders.len();
        self.kept.reminders.retain(|r| r.job != job);
        if self.kept.reminders.len() == before {
            let advice = self.prices(now).and_then(|p| self.advice(&p, now));
            let Some(Advice { at, until, .. }) = advice.filter(|a| a.at > now) else {
                return;
            };
            self.kept.reminders.push(Reminder { job, at, until })
        }
        self.kept.save()
    }

    /// What the card on the display says.
    pub fn told(&self, now: i64) -> Option<&Told> {
        self.told.iter().find(|t| now < t.until)
    }

    /// Closes the card that shows now.
    pub fn dismiss(&mut self, now: i64) {
        let shown = self.told(now).copied();
        self.told.retain(|t| now < t.until && Some(*t) != shown)
    }

    /// What there is to tell now. Each is told once.
    pub fn remind(&mut self, now: i64) -> Vec<Told> {
        self.load();
        let (due, rest): (Vec<Reminder>, _) = self.kept.reminders.iter().partition(|r| r.at <= now);
        if due.is_empty() {
            return Vec::new();
        }
        self.kept.reminders = rest;
        self.kept.save();
        let tell = |Reminder { job, at, until }| Told {
            job,
            at,
            until,
            missed: at + MISSED <= now,
        };
        let told: Vec<Told> = due.into_iter().map(tell).collect();
        self.told.extend(told.iter().filter(|t| !t.missed));
        told
    }

    /// Reads what was kept, once.
    pub fn load(&mut self) {
        if !self.loaded {
            self.loaded = true;
            self.kept = Kept::load()
        }
    }

    /// Whether a price is missing that could be known by now.
    fn lacks(&self, area: &'static Area, now: i64) -> bool {
        let known = self.known.as_ref().filter(|(a, _)| *a == area);
        let Some((_, slots)) = known else {
            return true;
        };
        if !slots.iter().any(|s| s.at <= now && s.until > now) {
            return true;
        }
        let zone = area.zone();
        let here = time::local(now, zone);
        let after = time::midnight(here.date() + Days::new(2), zone);
        // The day of the market ends an hour sooner or later than the one on the clock.
        let ends = slots.last().map_or(0, |s| s.until);
        here.hour() >= area.source.ready() && ends < after - 2 * HOUR
    }

    /// Whom to ask now, if anybody. `seen` says whether the widget is on screen. A reminder has
    /// its time, so it needs nobody.
    fn plan(&mut self, place: Option<Place>, seen: bool, now: i64) -> Option<Ask> {
        self.load();
        if self.place != place {
            self.place = place;
            // An answer that is still on its way is about the place before.
            (self.next, self.fails, self.busy) = (0, 0, false);
            self.bare = false
        }
        // A clock that was set back must not stop it for hours.
        let waits = now < self.next && now >= self.read;
        if !seen || self.busy || waits {
            return None;
        }
        let area = self.area();
        let ask = if let Some(area) = area {
            let zone = area.zone();
            let here = time::local(now, zone);
            self.lacks(area, now).then(|| Ask::Prices {
                area,
                today: here.date(),
                tomorrow: here.hour() >= area.source.ready(),
            })
        } else if matches!(self.kept.choice, Choice::Area(_)) || self.there().is_some() {
            None
        } else {
            self.place.clone().map(Ask::Zone)
        };
        self.busy = ask.is_some();
        ask
    }

    fn take(&mut self, answer: Answer, now: i64) {
        self.touched = false;
        let worked = match answer {
            // Somebody chose another place or area meanwhile.
            Answer::Zone(place, _) if Some(&place) != self.place.as_ref() => return,
            Answer::Prices(area, _) if Some(area) != self.area() => {
                self.busy = false;
                return;
            }
            Answer::Zone(place, Some(name)) => {
                self.kept.zone = Some((place, name));
                self.kept.save();
                (self.next, self.read) = (now, now);
                true
            }
            Answer::Prices(area, Some(slots)) => {
                self.bare = !slots.iter().any(|s| s.at <= now && s.until > now);
                self.known = Some((area, slots));
                (self.next, self.read) = (now + AGAIN, now);
                true
            }
            Answer::Zone(_, None) | Answer::Prices(_, None) => false,
        };
        self.busy = false;
        let before = self.fails;
        if worked {
            self.fails = 0
        } else {
            (self.next, self.read) = (now + (LOST << before.min(5)).min(HOUR), now);
            self.fails += 1
        }
        match (before, self.fails) {
            (0, 1) => margo_log::warning("connections", "The prices of power are not available"),
            (1.., 0) => margo_log::info("connections", "The prices of power are available again"),
            _ => {}
        }
    }
}

/// Asks for prices when it is time for that. `seen` says whether the widget is on screen.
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
