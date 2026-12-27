//! The clock of a place. Prices follow it, wherever the computer is.
use super::HOUR;
use chrono::{
    DateTime, Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Timelike,
};
use jiff::{Timestamp, civil, tz};
use std::{str::FromStr, sync::LazyLock};

/// Margo brings the rules of all time zones, as Windows keeps them under other names.
static ALL: LazyLock<tz::TimeZoneDatabase> = LazyLock::new(tz::TimeZoneDatabase::bundled);

/// A time zone by its name, such as `Europe/Oslo`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tz(&'static str);

impl FromStr for Tz {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        let (name, _) = jiff_tzdb::get(name).ok_or(())?;
        Ok(Self(name))
    }
}

impl Tz {
    pub fn name(self) -> &'static str {
        self.0
    }

    fn local(self, at: i64) -> Option<NaiveDateTime> {
        let offset = ALL
            .get(self.0)
            .ok()?
            .to_offset(Timestamp::from_second(at).ok()?);
        Some(DateTime::from_timestamp(at + i64::from(offset.seconds()), 0)?.naive_utc())
    }

    /// The first moment of a day. Where the clock jumps over midnight, it is an hour later.
    fn midnight(self, day: NaiveDate) -> Option<i64> {
        let part = |part: u32| i8::try_from(part).ok();
        let year = i16::try_from(day.year()).ok()?;
        let day = civil::Date::new(year, part(day.month())?, part(day.day())?).ok()?;
        let start = ALL.get(self.0).ok()?;
        let start = start.to_ambiguous_timestamp(day.to_datetime(civil::Time::midnight()));
        Some(start.compatible().ok()?.as_second())
    }
}

/// None is the clock of this computer.
pub type Zone = Option<Tz>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Day {
    Today,
    Tomorrow,
}

impl Day {
    /// Its name in the texts.
    pub fn name(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Tomorrow => "tomorrow",
        }
    }
}

pub fn local(at: i64, zone: Zone) -> NaiveDateTime {
    let here = match zone {
        Some(zone) => zone.local(at),
        None => DateTime::from_timestamp(at, 0).map(|t| t.with_timezone(&Local).naive_local()),
    };
    here.unwrap_or_default()
}

/// Such as 03:00.
pub fn clock(at: i64, zone: Zone) -> String {
    local(at, zone).format("%H:%M").to_string()
}

/// Whether the clock alone could be taken for a time that comes sooner.
pub fn day(at: i64, now: i64, zone: Zone) -> Day {
    let far = at - now > 12 * HOUR && local(at, zone).date() != local(now, zone).date();
    if far { Day::Tomorrow } else { Day::Today }
}

/// The start of a day.
pub fn midnight(day: NaiveDate, zone: Zone) -> i64 {
    let here = || {
        let at = day.and_time(NaiveTime::MIN);
        let find = |at: NaiveDateTime| Some(Local.from_local_datetime(&at).earliest()?.timestamp());
        find(at).or_else(|| find(at + TimeDelta::hours(1)))
    };
    let start = match zone {
        Some(zone) => zone.midnight(day),
        None => here(),
    };
    start.unwrap_or_default()
}

/// Minutes since midnight on that clock.
pub fn minute(at: i64, zone: Zone) -> u32 {
    let at = local(at, zone);
    at.hour() * 60 + at.minute()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn tz(name: &str) -> Tz {
        name.parse().unwrap()
    }

    #[test]
    fn a_far_time_says_that_it_is_tomorrow() {
        let zone = Some(tz("Europe/Copenhagen"));
        // Five in the afternoon.
        let now = 1_798_387_200;
        assert_eq!(clock(now, zone), "17:00");
        let say = |hours| day(now + hours * HOUR, now, zone);
        assert_eq!((say(5), say(10)), (Day::Today, Day::Today));
        assert_eq!((say(13), say(20)), (Day::Tomorrow, Day::Tomorrow));
        // The same moment has another time elsewhere.
        assert_eq!(clock(now, Some(tz("Europe/London"))), "16:00");
        assert_eq!(clock(now, Some(tz("Australia/Adelaide"))), "02:30");
    }

    #[test]
    fn days_with_another_length() {
        let zone = Some(tz("Europe/Berlin"));
        let long = |y, m, d| {
            let day = NaiveDate::from_ymd_opt(y, m, d).unwrap();
            (midnight(day.succ_opt().unwrap(), zone) - midnight(day, zone)) / HOUR
        };
        assert_eq!((long(2026, 3, 29), long(2026, 10, 25)), (23, 25));
        assert_eq!(long(2026, 12, 27), 24);
        // In Beirut the clock jumps from midnight to one.
        let beirut = Some(tz("Asia/Beirut"));
        let day = NaiveDate::from_ymd_opt(2026, 3, 29).unwrap();
        assert_eq!(clock(midnight(day, beirut), beirut), "01:00");
    }
}
