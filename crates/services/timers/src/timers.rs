//! Several named timers and daily alarms in one widget. They keep running on other
//! screens and after a restart, and ring until someone taps them, or for two minutes.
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
        next_at(&Local, self.seconds, now)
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

/// The next time that the clocks of `zone` show this second of the day.
fn next_at(zone: &impl TimeZone, second: u32, now: i64) -> i64 {
    let time = chrono::NaiveTime::from_num_seconds_from_midnight_opt(second % 86_400, 0)
        .unwrap_or_default();
    let today = zone.timestamp_millis_opt(now).earliest();
    let today = today.map(|t| t.date_naive());
    (0..3)
        .filter_map(|n| {
            let at = (today? + chrono::Duration::days(n)).and_time(time);
            // An hour that the clock skips in spring counts from the hour after.
            let at = zone.from_local_datetime(&at).earliest().or_else(|| {
                let after = at + chrono::Duration::hours(1);
                zone.from_local_datetime(&after).earliest()
            })?;
            Some(at.timestamp_millis())
        })
        .find(|at| *at > now)
        .unwrap_or(now + 86_400_000)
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
    /// When Margo last looked at the clock, or 0. What was due later has not rung yet.
    pub last: i64,
    /// Meetings whose announcement was dismissed.
    pub seen: HashSet<(String, i64)>,
}

pub type Shared = Arc<Mutex<Bells>>;

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, LocalResult, NaiveDate, NaiveDateTime, NaiveTime};

    const NOW: i64 = 1_780_000_000_000;

    /// Clocks that change once, at this moment in UTC. They are so many hours ahead before and
    /// after it.
    #[derive(Clone)]
    struct Clocks(NaiveDateTime, i32, i32);

    impl Clocks {
        /// Denmark in 2026: from 02:00 to 03:00 on 29 March.
        fn spring() -> Self {
            Self(utc(3, 29, 1, 0), 1, 2)
        }

        /// And from 03:00 back to 02:00 on 25 October.
        fn autumn() -> Self {
            Self(utc(10, 25, 1, 0), 2, 1)
        }

        /// The next ring of an alarm, as the clock on the wall shows it, and in UTC.
        fn next(&self, hour: u32, minute: u32, now: NaiveDateTime) -> (String, NaiveDateTime) {
            let now = now.and_utc().timestamp_millis();
            let at = next_at(self, hour * 3600 + minute * 60, now);
            let at = self.timestamp_millis_opt(at).unwrap();
            (at.format("%d %H:%M").to_string(), at.naive_utc())
        }
    }

    fn ahead(hours: i32) -> FixedOffset {
        FixedOffset::east_opt(hours * 3600).unwrap()
    }

    impl TimeZone for Clocks {
        type Offset = FixedOffset;

        fn from_offset(_: &FixedOffset) -> Self {
            unreachable!("only for times that change their zone")
        }

        fn offset_from_local_date(&self, day: &NaiveDate) -> LocalResult<FixedOffset> {
            self.offset_from_local_datetime(&day.and_time(NaiveTime::MIN))
        }

        fn offset_from_local_datetime(&self, at: &NaiveDateTime) -> LocalResult<FixedOffset> {
            let (before, after) = (ahead(self.1), ahead(self.2));
            match (*at - before < self.0, *at - after >= self.0) {
                (true, true) => LocalResult::Ambiguous(before, after),
                (true, false) => LocalResult::Single(before),
                (false, true) => LocalResult::Single(after),
                (false, false) => LocalResult::None,
            }
        }

        fn offset_from_utc_date(&self, day: &NaiveDate) -> FixedOffset {
            self.offset_from_utc_datetime(&day.and_time(NaiveTime::MIN))
        }

        fn offset_from_utc_datetime(&self, at: &NaiveDateTime) -> FixedOffset {
            ahead(if *at < self.0 { self.1 } else { self.2 })
        }
    }

    fn utc(month: u32, day: u32, hour: u32, minute: u32) -> NaiveDateTime {
        let day = NaiveDate::from_ymd_opt(2026, month, day).unwrap();
        day.and_hms_opt(hour, minute, 0).unwrap()
    }

    #[test]
    fn an_alarm_in_the_hour_that_spring_skips_rings_an_hour_later() {
        let clocks = Clocks::spring();
        // The evening before.
        let (shown, at) = clocks.next(2, 30, utc(3, 28, 20, 0));
        assert_eq!((shown.as_str(), at), ("29 03:30", utc(3, 29, 1, 30)));
        // It has rung, so the next one is the day after, at its usual time.
        assert_eq!(clocks.next(2, 30, at).0, "30 02:30");
    }

    #[test]
    fn an_alarm_in_the_hour_that_autumn_repeats_rings_once() {
        let clocks = Clocks::autumn();
        let (shown, at) = clocks.next(2, 30, utc(10, 24, 20, 0));
        assert_eq!((shown.as_str(), at), ("25 02:30", utc(10, 25, 0, 30)));
        assert_eq!(clocks.next(2, 30, at).0, "26 02:30");
    }

    #[test]
    fn an_alarm_at_midnight_is_a_second_away() {
        let midnight = utc(6, 10, 22, 0);
        let before = midnight - chrono::Duration::seconds(1);
        let (shown, at) = Clocks::spring().next(0, 0, before);
        assert_eq!((shown.as_str(), at), ("11 00:00", midnight));
        assert_eq!(Clocks::spring().next(0, 0, at).0, "12 00:00");
    }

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
