//! Several named timers and daily alarms in one widget. They keep running on other
//! screens and after a restart, and ring until someone taps them.
use super::*;
use chrono::TimeZone;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

pub const KIND: usize = kinds::TIMERS;
pub const LIMIT: usize = 8;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Timer {
    pub name: String,
    /// Rings each day at a time instead of after a while.
    pub alarm: bool,
    /// The length of a timer, or the time of day of an alarm.
    pub seconds: u32,
    /// When it rings, in milliseconds since 1970.
    pub until: Option<i64>,
    /// What was left when it was paused.
    pub left: Option<i64>,
}

impl Timer {
    pub fn new(name: &str, seconds: u32) -> Self {
        Self {
            name: name.into(),
            seconds,
            ..Default::default()
        }
    }

    pub fn next_alarm(&self, now: i64) -> i64 {
        let today = moment(now).date_naive();
        let time = chrono::NaiveTime::from_num_seconds_from_midnight_opt(self.seconds % 86_400, 0)
            .unwrap_or_default();
        (0..3)
            .filter_map(|n| {
                let day = today + chrono::Duration::days(n);
                let at = Local.from_local_datetime(&day.and_time(time)).earliest()?;
                Some(at.timestamp_millis())
            })
            .find(|at| *at > now)
            .unwrap_or(now + 86_400_000)
    }

    pub fn rings(&self, now: i64) -> bool {
        self.until.is_some_and(|t| t <= now)
    }

    pub fn stop(&mut self, now: i64) {
        self.left = None;
        self.until = self.alarm.then(|| self.next_alarm(now))
    }

    pub fn press(&mut self, now: i64) {
        if self.rings(now) {
            self.stop(now)
        } else if self.alarm {
            self.until = match self.until {
                Some(_) => None,
                None => Some(self.next_alarm(now)),
            }
        } else if let Some(until) = self.until.take() {
            self.left = Some(until - now)
        } else {
            let left = self.left.take().unwrap_or(i64::from(self.seconds) * 1000);
            self.until = Some(now + left)
        }
    }

    pub fn extend(&mut self) {
        for t in [&mut self.until, &mut self.left].into_iter().flatten() {
            *t += 60_000
        }
    }

    pub fn reset(&mut self) {
        self.until = None;
        self.left = None
    }

    pub fn active(&self) -> bool {
        !self.alarm && (self.until.is_some() || self.left.is_some())
    }

    pub fn time(&self, now: i64) -> String {
        if self.alarm {
            return format!(
                "{:02}:{:02}",
                self.seconds / 3600 % 24,
                self.seconds / 60 % 60
            );
        }
        let ms = match (self.until, self.left) {
            (Some(until), _) => until - now,
            (_, Some(left)) => left,
            _ => i64::from(self.seconds) * 1000,
        };
        let s = (ms.max(0) + 999) / 1000;
        if s >= 3600 {
            format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        } else {
            format!("{:02}:{:02}", s / 60, s % 60)
        }
    }
}

pub fn moment(ms: i64) -> chrono::DateTime<Local> {
    Local
        .timestamp_millis_opt(ms)
        .earliest()
        .unwrap_or_else(Local::now)
}

/// Timers of the profiles that are not open. They ring all the same.
#[derive(Default)]
pub struct Bells {
    pub away: HashMap<u64, Vec<Timer>>,
    /// Rings that were stopped while their profile was not open.
    pub done: HashSet<i64>,
    /// Meetings whose announcement was dismissed.
    pub seen: HashSet<(String, i64)>,
}

pub type Shared = Arc<Mutex<Bells>>;

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_780_000_000_000;

    #[test]
    fn a_timer_starts_pauses_and_rings() {
        let mut t = Timer::new("Tea", 180);
        t.press(NOW);
        assert_eq!(t.time(NOW + 60_000), "02:00");
        t.press(NOW + 60_000);
        assert_eq!((t.until, t.time(NOW + 900_000)), (None, "02:00".into()));
        t.extend();
        t.press(NOW + 900_000);
        assert!(!t.rings(NOW + 1_079_999) && t.rings(NOW + 1_080_000));
        t.press(NOW + 1_081_000);
        assert_eq!(t, Timer::new("Tea", 180));
        t.press(NOW);
        t.reset();
        assert_eq!(t, Timer::new("Tea", 180));
    }

    #[test]
    fn an_alarm_returns_the_next_day() {
        let mut t = Timer {
            alarm: true,
            seconds: 7 * 3600,
            ..Timer::new("Up", 0)
        };
        t.press(NOW);
        let first = t.until.unwrap();
        assert!(first > NOW && first <= NOW + 90_000_000);
        assert_eq!(moment(first).format("%H:%M").to_string(), "07:00");
        t.press(first + 500);
        let days = moment(t.until.unwrap()).date_naive() - moment(first).date_naive();
        assert_eq!(days.num_days(), 1);
        t.press(first + 1000);
        assert!(t.until.is_none());
    }
}
