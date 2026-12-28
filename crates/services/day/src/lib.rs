//! How long each program was in front, and when. All of it is private: only the name of a program
//! and its times are kept, in a file on this computer, and the log never gets any of it.
mod kept;
mod sample;
#[cfg(test)]
mod tests;

pub use kept::{Block, COLORS, Day, Kept, MINUTES, Program};

use chrono::{DateTime, Days, Local, NaiveDate, Timelike};
use margo_platform::front::{self, Seen};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub type Shared = Arc<Mutex<Time>>;

/// Margo looks once a second. After a longer pause the computer slept.
const ASLEEP: i64 = 10;
/// New time is written this often, so that a power cut costs little and the disk rests.
const WRITE: Duration = Duration::from_mins(5);
/// So long a widget shows what somebody opened, then it shows the whole of today again.
const LOOK: Duration = Duration::from_mins(2);
/// How many minutes make a break, for those who never count as away.
const BREAK: u32 = 5;

/// What somebody opened on a widget.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Open {
    /// How many days ago.
    pub back: u32,
    pub program: Option<String>,
}

/// Some seconds with one program in front.
struct Span {
    program: String,
    from: i64,
    to: i64,
}

/// It has no `Debug`, so that it cannot end up in the log by accident.
#[derive(Default)]
pub struct Time {
    kept: Kept,
    /// The system does not tell which program is in front.
    missing: bool,
    /// Since the last key or touch. Nobody knows yet whether somebody is still there.
    recent: Vec<Span>,
    /// The last look.
    last: Option<i64>,
    /// Whether some widget wants it.
    on: bool,
    /// The day for which the file was read or cleaned up.
    today: Option<NaiveDate>,
    /// Since when something is not written yet.
    unsaved: Option<Instant>,
    open: HashMap<u64, (Open, Instant)>,
    /// The time that a picture shows.
    fixed: Option<DateTime<Local>>,
}

impl Time {
    pub fn now(&self) -> DateTime<Local> {
        self.fixed.unwrap_or_else(Local::now)
    }

    pub fn missing(&self) -> bool {
        self.missing
    }

    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    /// Changes the settings and writes them at once.
    pub fn keep(&mut self, change: impl FnOnce(&mut Kept)) {
        change(&mut self.kept);
        self.kept.clean(self.now().date_naive());
        self.save()
    }

    /// Stops counting a program, and forgets the time it has.
    pub fn leave_out(&mut self, program: &str) {
        self.recent.retain(|span| span.program != program);
        self.open.clear();
        self.keep(|kept| kept.leave_out(program))
    }

    /// Forgets all times, and says whether the file could be erased too. Which programs are left
    /// out stays, or they would be counted again.
    pub fn erase(&mut self) -> bool {
        self.recent.clear();
        self.open.clear();
        self.unsaved = None;
        self.kept.erase()
    }

    /// The day that was so many days ago.
    pub fn date(&self, back: u32) -> NaiveDate {
        let today = self.now().date_naive();
        let day = today.checked_sub_days(Days::new(back.into()));
        day.unwrap_or(today)
    }

    /// What is known of that day.
    pub fn day(&self, back: u32) -> Option<&Day> {
        self.kept.day(self.date(back))
    }

    /// How many days ago the first day is of which something is known.
    pub fn first(&self) -> u32 {
        let today = self.now().date_naive();
        let first = self.kept.days().first();
        first.map_or(0, |day| (today - day.date).num_days().max(0) as u32)
    }

    /// The longest time of a day without a break, as its first minute and the one after it.
    pub fn longest(&self, day: &Day) -> Option<[u32; 2]> {
        let away = self.kept.away;
        day.longest(if away == 0 { BREAK } else { away })
    }

    pub fn opened(&self, widget: u64) -> Open {
        let open = self.open.get(&widget);
        let open = open.filter(|(_, at)| self.fixed.is_some() || at.elapsed() < LOOK);
        open.map(|(open, _)| open.clone()).unwrap_or_default()
    }

    pub fn open(&mut self, widget: u64, open: Open) {
        self.open.insert(widget, (open, Instant::now()));
    }

    /// Runs once a second, also while the widget is on a screen that nobody sees, or the day
    /// would have holes. Without a widget that wants it, only the date is compared.
    pub fn follow(&mut self, on: bool, idle: impl FnOnce() -> Duration) {
        let now = Local::now();
        let today = now.date_naive();
        if self.today != Some(today) {
            if self.today.is_none() {
                self.kept = Kept::load()
            }
            self.today = Some(today);
            // Old days go at the promised time, also when it is turned off.
            if self.kept.clean(today) {
                self.save()
            }
        }
        if !on {
            if std::mem::take(&mut self.on) {
                self.finish()
            }
            return;
        }
        self.on = true;
        if cfg!(any(test, feature = "testing")) {
            return;
        }
        let seen = front::look();
        self.missing = seen == Seen::Missing;
        let program = match seen {
            Seen::Program(name) => Some(name),
            Seen::Nothing | Seen::Missing => None,
        };
        self.second(now.timestamp(), idle().as_secs() as i64, program);
        if self.unsaved.is_some_and(|since| since.elapsed() >= WRITE) {
            self.save()
        }
    }

    /// Counts the time since the last look for the program in front. `idle` are the seconds
    /// since the last key or touch.
    fn second(&mut self, now: i64, idle: i64, front: Option<String>) {
        let from = self.last.replace(now).unwrap_or(now);
        let here = now - idle.max(0);
        let away = i64::from(self.kept.away) * 60;
        if away > 0 && idle >= away {
            // What came after the last key does not count, although it looked so before.
            self.settle(here);
            self.recent.clear();
            return;
        }
        // The clock may also have been put back.
        let awake = (1..=ASLEEP).contains(&(now - from));
        if let Some(program) = front.filter(|name| awake && !self.kept.without.contains(name)) {
            match self.recent.last_mut() {
                Some(span) if span.to == from && span.program == program => span.to = now,
                _ => self.recent.push(Span {
                    program,
                    from,
                    to: now,
                }),
            }
        }
        // For those who are never away, everything counts at once.
        self.settle(if away > 0 { here } else { now })
    }

    /// Counts what happened before this moment, because somebody was there.
    fn settle(&mut self, until: i64) {
        for span in &mut self.recent {
            let to = span.to.min(until);
            if span.from < to {
                self.kept.add(&span.program, span.from, to);
                self.unsaved.get_or_insert_with(Instant::now);
                span.from = to
            }
        }
        self.recent.retain(|span| span.from < span.to)
    }

    /// Counts and writes what is left, before Margo closes or when nobody wants it any more.
    pub fn finish(&mut self) {
        self.settle(i64::MAX);
        self.last = None;
        if self.unsaved.is_some() {
            self.save()
        }
    }

    fn save(&mut self) {
        self.unsaved = None;
        // Made-up times are never written.
        if self.fixed.is_none() {
            self.kept.save();
        }
    }
}

/// The minute of its day.
pub fn minute(at: DateTime<Local>) -> u32 {
    at.hour() * 60 + at.minute()
}
