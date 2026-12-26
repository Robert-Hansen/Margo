//! The next events from a calendar address in the iCal format, as Google, Outlook and
//! others offer it. Repeating events and time zones are worked out here.
use super::*;
use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Weekday};
use std::collections::{HashMap, HashSet};

pub const KIND: usize = kinds::EVENTS;
/// Days to look ahead.
pub const AHEAD: i64 = 90;
pub const LIMIT: usize = 40;
/// Hosts of video meetings.
pub const MEETINGS: [&str; 12] = [
    "zoom.us",
    "zoom.com",
    "teams.microsoft.com",
    "teams.live.com",
    "meet.google.com",
    "webex.com",
    "whereby.com",
    "gotomeeting.com",
    "meet.jit.si",
    "discord.gg",
    "around.co",
    "slack.com",
];
/// Name, first second, and "last second|whole day|link|place".
pub type Row = (String, String, String);

pub struct Line {
    pub name: String,
    pub params: Vec<(String, String)>,
    pub value: String,
}

impl Line {
    pub fn param(&self, name: &str) -> Option<&str> {
        let found = self.params.iter().find(|p| p.0 == name)?;
        Some(&found.1)
    }
}

/// One property per line. A line that starts with a space continues the one before.
pub fn lines(body: &str) -> Vec<Line> {
    let mut all: Vec<String> = Vec::new();
    for line in body.lines() {
        match (line.strip_prefix([' ', '\t']), all.last_mut()) {
            (Some(rest), Some(last)) => last.push_str(rest),
            _ => all.push(line.into()),
        }
    }
    all.iter().filter_map(|l| split(l)).collect()
}

pub fn split(line: &str) -> Option<Line> {
    let mut quoted = false;
    let mut parts = vec![String::new()];
    let mut value = None;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => parts.push(String::new()),
            ':' if !quoted => {
                value = Some(line[i + 1..].to_owned());
                break;
            }
            c => parts.last_mut()?.push(c),
        }
    }
    let mut parts = parts.into_iter();
    Some(Line {
        name: parts.next()?.to_uppercase(),
        params: parts
            .filter_map(|p| {
                let (a, b) = p.split_once('=')?;
                Some((a.to_uppercase(), b.into()))
            })
            .collect(),
        value: value?,
    })
}

pub fn words(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next() {
                Some('n' | 'N') | None => ' ',
                Some(c) => c,
            },
            c => c,
        })
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    out.chars().take(160).collect()
}

/// When a moment is, before its time zone is known to be available.
#[derive(Clone, Debug, PartialEq)]
pub enum Zone {
    Utc,
    Named(String),
    /// Whatever the clock of this computer says.
    Here,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub at: NaiveDateTime,
    pub zone: Zone,
    pub whole_day: bool,
}

pub fn moment(value: &str, zone: Option<&str>) -> Option<Moment> {
    let value = value.trim();
    if value.len() == 8 {
        return Some(Moment {
            at: NaiveDate::parse_from_str(value, "%Y%m%d")
                .ok()?
                .and_time(NaiveTime::MIN),
            zone: Zone::Here,
            whole_day: true,
        });
    }
    let (text, utc) = match value.strip_suffix('Z') {
        Some(text) => (text, true),
        None => (value, false),
    };
    Some(Moment {
        at: NaiveDateTime::parse_from_str(text, "%Y%m%dT%H%M%S").ok()?,
        zone: match zone {
            _ if utc => Zone::Utc,
            Some(name) => Zone::Named(name.into()),
            None => Zone::Here,
        },
        whole_day: false,
    })
}

/// Seconds in a length such as P1DT2H30M.
pub fn length(value: &str) -> i64 {
    let (mut total, mut number) = (0, 0i64);
    for c in value.chars() {
        let unit = match c {
            '0'..='9' => {
                number = (number * 10 + i64::from(c as u8 - b'0')).min(1_000_000);
                continue;
            }
            'W' => 604_800,
            'D' => 86_400,
            'H' => 3600,
            'M' => 60,
            'S' => 1,
            _ => 0,
        };
        total += number * unit;
        number = 0
    }
    total
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Every {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub every: Every,
    pub interval: u32,
    pub count: Option<u32>,
    pub until: Option<Moment>,
    /// Weekdays, with their place in the month where zero is every one.
    pub days: Vec<(i32, Weekday)>,
    pub month_days: Vec<i32>,
    pub months: Vec<u32>,
    pub places: Vec<i32>,
    pub week_start: Weekday,
}

pub fn weekday(name: &str) -> Option<Weekday> {
    use Weekday::{Fri, Mon, Sat, Sun, Thu, Tue, Wed};

    let all = [
        ("MO", Mon),
        ("TU", Tue),
        ("WE", Wed),
        ("TH", Thu),
        ("FR", Fri),
        ("SA", Sat),
        ("SU", Sun),
    ];
    all.iter().find(|d| d.0 == name).map(|d| d.1)
}

pub fn rule(value: &str) -> Option<Rule> {
    let parts: HashMap<String, String> = value
        .to_uppercase()
        .split(';')
        .filter_map(|p| p.split_once('='))
        .map(|(a, b)| (a.trim().into(), b.trim().into()))
        .collect();
    let get = |name: &str| parts.get(name).map(String::as_str);
    let numbers = |name: &str| -> Vec<i32> {
        get(name)
            .unwrap_or_default()
            .split(',')
            .filter_map(|n| n.parse().ok())
            .collect()
    };
    Some(Rule {
        every: match get("FREQ")? {
            "DAILY" => Every::Day,
            "WEEKLY" => Every::Week,
            "MONTHLY" => Every::Month,
            "YEARLY" => Every::Year,
            _ => return None,
        },
        interval: get("INTERVAL")
            .and_then(|n| n.parse().ok())
            .unwrap_or(1)
            .clamp(1, 1000),
        count: get("COUNT").and_then(|n| n.parse().ok()),
        until: get("UNTIL").and_then(|v| moment(v, None)),
        days: get("BYDAY")
            .unwrap_or_default()
            .split(',')
            .filter_map(|d| {
                let cut = d.len().checked_sub(2).filter(|n| d.is_char_boundary(*n))?;
                let (place, name) = d.split_at(cut);
                Some((place.parse().unwrap_or(0), weekday(name)?))
            })
            .collect(),
        month_days: numbers("BYMONTHDAY"),
        months: numbers("BYMONTH").into_iter().map(|n| n as u32).collect(),
        places: numbers("BYSETPOS"),
        week_start: get("WKST").and_then(weekday).unwrap_or(Weekday::Mon),
    })
}

impl Rule {
    /// The dates in one month that fit.
    pub fn in_month(&self, year: i32, month: u32, day: u32) -> Vec<NaiveDate> {
        let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
            return Vec::new();
        };
        let all: Vec<_> = first
            .iter_days()
            .take_while(|d| d.month() == month)
            .collect();
        let last = all.len() as i32;
        if self.month_days.is_empty() && self.days.is_empty() {
            return all.into_iter().filter(|d| d.day() == day).collect();
        }
        let fits = |d: &NaiveDate| {
            let n = d.day() as i32;
            let number = self.month_days.is_empty()
                || self.month_days.contains(&n)
                || self.month_days.contains(&(n - last - 1));
            let name = self.days.is_empty()
                || self.days.iter().any(|&(place, name)| {
                    name == d.weekday()
                        && (place == 0
                            || place == (n - 1) / 7 + 1
                            || place == -((last - n) / 7 + 1))
                });
            number && name
        };
        all.into_iter().filter(fits).collect()
    }

    /// The dates in the period number `n`, counted from the start. None after the last.
    pub fn period(&self, start: NaiveDate, n: u32) -> Option<(NaiveDate, Vec<NaiveDate>)> {
        let n = n.checked_mul(self.interval)?;
        let (from, mut dates) = match self.every {
            Every::Day => {
                let day = start.checked_add_days(chrono::Days::new(n.into()))?;
                let last = day.iter_days().take_while(|d| d.month() == day.month());
                let back = -(last.count() as i32);
                let fits = (self.days.is_empty() || self.days.iter().any(|d| d.1 == day.weekday()))
                    && (self.month_days.is_empty()
                        || self.month_days.contains(&(day.day() as i32))
                        || self.month_days.contains(&back))
                    && (self.months.is_empty() || self.months.contains(&day.month()));
                (day, if fits { vec![day] } else { Vec::new() })
            }
            Every::Week => {
                let back = start.weekday().days_since(self.week_start);
                let first = start
                    .checked_sub_days(chrono::Days::new(back.into()))?
                    .checked_add_days(chrono::Days::new(u64::from(n) * 7))?;
                let fits = |d: &NaiveDate| {
                    if self.days.is_empty() {
                        d.weekday() == start.weekday()
                    } else {
                        self.days.iter().any(|w| w.1 == d.weekday())
                    }
                };
                let week = first.iter_days().take(7).filter(fits);
                (
                    first,
                    week.filter(|d| self.months.is_empty() || self.months.contains(&d.month()))
                        .collect(),
                )
            }
            Every::Month => {
                let first = start
                    .with_day(1)?
                    .checked_add_months(chrono::Months::new(n))?;
                let dates = if self.months.is_empty() || self.months.contains(&first.month()) {
                    self.in_month(first.year(), first.month(), start.day())
                } else {
                    Vec::new()
                };
                (first, dates)
            }
            Every::Year => {
                let year = start.year().checked_add(n as i32)?;
                let own = [start.month()];
                let months = if self.months.is_empty() {
                    &own[..]
                } else {
                    &self.months
                };
                let mut dates: Vec<_> = months
                    .iter()
                    .flat_map(|m| self.in_month(year, *m, start.day()))
                    .collect();
                dates.sort();
                (NaiveDate::from_ymd_opt(year, 1, 1)?, dates)
            }
        };
        if !self.places.is_empty() {
            let count = dates.len() as i32;
            dates = dates
                .into_iter()
                .enumerate()
                .filter(|(i, _)| {
                    let n = *i as i32;
                    self.places.contains(&(n + 1)) || self.places.contains(&(n - count))
                })
                .map(|(_, d)| d)
                .collect()
        }
        Some((from, dates))
    }
}

/// From this moment on, clocks in a time zone are this many seconds ahead of UTC.
pub struct Shift {
    pub start: NaiveDateTime,
    pub ahead: i64,
    pub rule: Option<Rule>,
}

impl Shift {
    /// The last time this shift began, up to `at`.
    pub fn latest(&self, at: NaiveDateTime) -> Option<NaiveDateTime> {
        let Some(rule) = &self.rule else {
            return (self.start <= at).then_some(self.start);
        };
        let now = at.year() - self.start.year();
        (0..=1)
            .filter_map(|back| rule.period(self.start.date(), u32::try_from(now - back).ok()?))
            .flat_map(|(_, dates)| dates)
            .map(|d| d.and_time(self.start.time()))
            .filter(|t| *t >= self.start && *t <= at)
            .filter(|t| rule.until.as_ref().is_none_or(|u| t.date() <= u.at.date()))
            .max()
    }
}

#[derive(Default)]
pub struct Zones(pub HashMap<String, Vec<Shift>>);

impl Zones {
    pub fn ahead(&self, name: &str, at: NaiveDateTime) -> Option<i64> {
        let shifts = self.0.get(name)?;
        shifts
            .iter()
            .filter_map(|s| Some((s.latest(at)?, s.ahead)))
            .max()
            .map(|v| v.1)
            .or_else(|| shifts.first().map(|s| s.ahead))
    }

    pub fn stamp(&self, at: NaiveDateTime, zone: &Zone) -> i64 {
        let utc = at.and_utc().timestamp();
        let ahead = match zone {
            Zone::Utc => Some(0),
            Zone::Named(name) => self.ahead(name, at),
            Zone::Here => None,
        };
        match ahead {
            Some(ahead) => utc - ahead,
            // An hour that the clock skips in spring counts from the hour after.
            None => Local
                .from_local_datetime(&at)
                .earliest()
                .or_else(|| {
                    Local
                        .from_local_datetime(&(at + chrono::Duration::hours(1)))
                        .earliest()
                })
                .map_or(utc, |t| t.timestamp()),
        }
    }
}

/// The first web address in a text. Without `any` it has to be a known meeting service.
pub fn address(text: &str, any: bool) -> Option<String> {
    let text = text
        .replace("\\n", "\n")
        .replace("\\N", "\n")
        .replace("\\,", ",")
        .replace("\\;", ";");
    text.match_indices("https://").find_map(|(i, _)| {
        let end = |c: char| c.is_whitespace() || c.is_control() || "<>\"'|\\^`{}[]()".contains(c);
        let url = text[i..]
            .split(end)
            .next()?
            .trim_end_matches(['.', ',', ';']);
        let host = url[8..].split(['/', '?', '#']).next()?.to_lowercase();
        // A name before an @ could pass for the host.
        if host.is_empty() || host.contains('@') || !host.contains('.') || url.len() > 1000 {
            return None;
        }
        let known = MEETINGS
            .iter()
            .any(|m| host == *m || host.strip_suffix(m).is_some_and(|h| h.ends_with('.')));
        (any || known).then(|| url.to_owned())
    })
}

pub fn join_link(all: &[Line]) -> String {
    let get = |name: &str, any| {
        all.iter()
            .filter(|l| l.name == name)
            .find_map(|l| address(&l.value, any))
    };
    get("X-GOOGLE-CONFERENCE", true)
        .or_else(|| get("X-MICROSOFT-SKYPETEAMSMEETINGURL", true))
        .or_else(|| get("CONFERENCE", true))
        .or_else(|| get("LOCATION", false))
        .or_else(|| get("DESCRIPTION", false))
        .or_else(|| get("URL", false))
        .unwrap_or_default()
}

pub struct Event {
    pub id: String,
    pub title: String,
    pub place: String,
    pub link: String,
    pub start: Moment,
    pub length: i64,
    pub rule: Option<Rule>,
    pub skipped: Vec<Moment>,
    /// The repetition that this event replaces.
    pub replaces: Option<Moment>,
    pub cancelled: bool,
}

impl Event {
    pub fn read(all: &[Line], zones: &Zones) -> Option<Self> {
        let find = |name: &str| all.iter().find(|l| l.name == name);
        let time = |l: &Line| moment(&l.value, l.param("TZID"));
        let start = time(find("DTSTART")?)?;
        let from = zones.stamp(start.at, &start.zone);
        let length = match (find("DTEND").and_then(time), find("DURATION")) {
            (Some(end), _) => zones.stamp(end.at, &end.zone) - from,
            (_, Some(l)) => length(&l.value),
            _ if start.whole_day => 86_400,
            _ => 0,
        };
        let text = |name: &str| find(name).map_or_default(|l| words(&l.value));
        Some(Self {
            id: text("UID"),
            title: text("SUMMARY"),
            place: text("LOCATION"),
            link: join_link(all),
            length: length.max(0),
            rule: find("RRULE").and_then(|l| rule(&l.value)),
            skipped: all
                .iter()
                .filter(|l| l.name == "EXDATE")
                .flat_map(|l| {
                    l.value
                        .split(',')
                        .filter_map(|v| moment(v, l.param("TZID")))
                })
                .collect(),
            replaces: find("RECURRENCE-ID").and_then(time),
            cancelled: find("STATUS").is_some_and(|l| l.value.trim() == "CANCELLED"),
            start,
        })
    }

    /// Every start between `from`, counting events still going on, and `to`.
    pub fn starts(&self, zones: &Zones, from: i64, to: i64) -> Vec<i64> {
        let mut found = Vec::new();
        let first = self.start.at;
        let mut add = |at: i64| {
            if at + self.length.max(1) > from && at <= to {
                found.push(at)
            }
        };
        let Some(rule) = &self.rule else {
            add(zones.stamp(first, &self.start.zone));
            return found;
        };
        let mut count = 0;
        for n in 0..60_000 {
            let Some((begin, dates)) = rule.period(first.date(), n) else {
                break;
            };
            if begin.and_time(NaiveTime::MIN).and_utc().timestamp() > to + 86_400 {
                break;
            }
            for date in dates.into_iter().filter(|d| *d >= first.date()) {
                let at = date.and_time(first.time());
                let stamp = zones.stamp(at, &self.start.zone);
                let late = match &rule.until {
                    Some(u) if u.whole_day => date > u.at.date(),
                    Some(u) if u.zone == Zone::Utc => stamp > zones.stamp(u.at, &u.zone),
                    Some(u) => at > u.at,
                    None => false,
                };
                count += 1;
                if late || rule.count.is_some_and(|c| count > c) {
                    return found;
                }
                add(stamp)
            }
        }
        found
    }
}

/// The events of the coming months, or None when this is not a calendar.
pub fn parse(body: &str, now: i64) -> Option<Vec<Row>> {
    let all = lines(body);
    let starts = |l: &Line, what: &str| l.name == "BEGIN" && l.value.trim() == what;
    if !all.iter().any(|l| starts(l, "VCALENDAR")) {
        return None;
    }
    // The parts between BEGIN and END, without what is nested in them.
    let parts = |what: &'static [&str], all: &[Line]| -> Vec<(String, usize, usize)> {
        let mut open = Vec::new();
        let mut done = Vec::new();
        for (i, l) in all.iter().enumerate() {
            let name = l.value.trim();
            if l.name == "BEGIN" {
                open.push((name.to_owned(), i))
            } else if l.name == "END"
                && let Some((name, from)) = open.pop()
                && what.contains(&name.as_str())
            {
                done.push((name, from, i))
            }
        }
        done
    };
    let mut zones = Zones::default();
    for (_, from, to) in parts(&["VTIMEZONE"], &all) {
        let zone = &all[from..to];
        let Some(name) = zone.iter().find(|l| l.name == "TZID") else {
            continue;
        };
        let shifts = parts(&["STANDARD", "DAYLIGHT"], &all)
            .into_iter()
            .filter(|p| p.1 > from && p.2 < to)
            .filter_map(|p| {
                let get = |name: &str| all[p.1..p.2].iter().find(|l| l.name == name);
                let ahead = get("TZOFFSETTO")?.value.trim();
                let digits = ahead.trim_start_matches(['+', '-']);
                let part = |r: std::ops::Range<usize>| {
                    digits
                        .get(r)
                        .and_then(|d| d.parse::<i64>().ok())
                        .unwrap_or(0)
                };
                let seconds = part(0..2) * 3600 + part(2..4) * 60;
                Some(Shift {
                    start: moment(&get("DTSTART")?.value, None)?.at,
                    ahead: if ahead.starts_with('-') {
                        -seconds
                    } else {
                        seconds
                    },
                    rule: get("RRULE").and_then(|l| rule(&l.value)),
                })
            })
            .collect();
        zones.0.insert(name.value.trim().into(), shifts);
    }
    let nested = parts(&["VALARM"], &all);
    let events: Vec<Event> = parts(&["VEVENT"], &all)
        .into_iter()
        .filter_map(|(_, from, to)| {
            // A reminder inside an event has a description and times of its own.
            let end = nested
                .iter()
                .filter(|a| a.1 > from && a.2 < to)
                .map(|a| a.1)
                .min()
                .unwrap_or(to);
            Event::read(&all[from..end], &zones).or_else(|| Event::read(&all[from..to], &zones))
        })
        .collect();
    let mut gone: HashSet<(&str, i64)> = HashSet::new();
    for e in &events {
        for m in e.skipped.iter().chain(&e.replaces) {
            gone.insert((&e.id, zones.stamp(m.at, &m.zone)));
        }
    }
    let mut rows = Vec::new();
    for e in events.iter().filter(|e| !e.cancelled) {
        for at in e.starts(&zones, now, now + AHEAD * 86_400) {
            if e.replaces.is_none() && gone.contains(&(e.id.as_str(), at)) {
                continue;
            }
            rows.push((at, e))
        }
    }
    rows.sort_by(|a, b| (a.0, &a.1.title).cmp(&(b.0, &b.1.title)));
    rows.truncate(LIMIT);
    Some(
        rows.into_iter()
            .map(|(at, e)| {
                let title = if e.title.is_empty() {
                    t!("calendar-busy")
                } else {
                    &e.title
                };
                let more = format!(
                    "{}|{}|{}|{}",
                    at + e.length,
                    u8::from(e.start.whole_day),
                    e.link,
                    e.place
                );
                (title.into(), at.to_string(), more)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;

    fn at(text: &str) -> i64 {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M")
            .unwrap()
            .and_utc()
            .timestamp()
    }

    fn calendar(events: &str) -> String {
        format!(
            "BEGIN:VCALENDAR\r\nBEGIN:VTIMEZONE\r\nTZID:W. Europe Standard Time\r\nBEGIN:STANDARD\r\nDTSTART:16010101T030000\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=10\r\nEND:STANDARD\r\nBEGIN:DAYLIGHT\r\nDTSTART:16010101T020000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=3\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n{events}END:VCALENDAR\r\n"
        )
    }

    fn starts(events: &str, now: &str) -> Vec<String> {
        parse(&calendar(events), at(now))
            .unwrap()
            .iter()
            .map(|r| {
                DateTime::from_timestamp(r.1.parse().unwrap(), 0)
                    .unwrap()
                    .format("%m-%d %H:%M")
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn meetings_keep_their_hour_when_clocks_change() {
        let event = "BEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=W. Europe Standard Time:20260309T090000\r\nDTEND;TZID=W. Europe Standard Time:20260309T093000\r\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=5\r\nEXDATE;TZID=\"W. Europe Standard Time\":20260316T090000\r\nSUMMARY:Stand-up\\, daily\r\n  team\r\nEND:VEVENT\r\n";
        // Nine in the morning is eight in UTC before the change and seven after it.
        assert_eq!(
            starts(event, "2026-03-01 00:00"),
            ["03-09 08:00", "03-23 08:00", "03-30 07:00", "04-06 07:00"]
        );
        let rows = parse(&calendar(event), at("2026-03-01 00:00")).unwrap();
        assert_eq!(rows[0].0, "Stand-up, daily team");
    }

    #[test]
    fn one_moved_meeting_replaces_its_old_time() {
        let events = "BEGIN:VEVENT\r\nUID:a\r\nDTSTART:20260601T100000Z\r\nDURATION:PT1H\r\nRRULE:FREQ=DAILY;UNTIL=20260603T100000Z\r\nSUMMARY:X\r\nBEGIN:VALARM\r\nDESCRIPTION:Reminder\r\nDURATION:PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20260602T100000Z\r\nDTSTART:20260602T150000Z\r\nDTEND:20260602T160000Z\r\nSUMMARY:X\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\nSTATUS:CANCELLED\r\nDTSTART:20260602T110000Z\r\nEND:VEVENT\r\n";
        // The first one still goes on at half past ten.
        assert_eq!(
            starts(events, "2026-06-01 10:30"),
            ["06-01 10:00", "06-02 15:00", "06-03 10:00"]
        );
        assert_eq!(starts(events, "2026-06-01 11:00").len(), 2);
    }

    #[test]
    fn monthly_and_yearly_rules() {
        let event = |rule: &str, start: &str| {
            format!("BEGIN:VEVENT\r\nUID:a\r\nDTSTART:{start}\r\nRRULE:{rule}\r\nEND:VEVENT\r\n")
        };
        let last_friday = event("FREQ=MONTHLY;BYDAY=-1FR", "20200131T120000Z");
        assert_eq!(
            starts(&last_friday, "2026-01-01 00:00"),
            ["01-30 12:00", "02-27 12:00", "03-27 12:00"]
        );
        let workday = event(
            "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=1",
            "20260101T080000Z",
        );
        assert_eq!(
            starts(&workday, "2026-01-15 00:00"),
            ["02-02 08:00", "03-02 08:00", "04-01 08:00"]
        );
        // A month without the 31st is left out.
        let end = event("FREQ=MONTHLY", "20260131T080000Z");
        assert_eq!(starts(&end, "2026-02-01 00:00"), ["03-31 08:00"]);
        let birthday = event("FREQ=YEARLY", "19900615T080000Z");
        assert_eq!(starts(&birthday, "2026-06-01 00:00"), ["06-15 08:00"]);
        let second_week = event(
            "FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,TH;COUNT=3",
            "20260106T080000Z",
        );
        assert_eq!(
            starts(&second_week, "2026-01-01 00:00"),
            ["01-06 08:00", "01-08 08:00", "01-20 08:00"]
        );
    }

    #[test]
    fn one_meeting_of_a_series_can_be_cancelled() {
        let events = "BEGIN:VEVENT\r\nUID:a\r\nDTSTART:20260601T100000Z\r\nDURATION:PT1H\r\nRRULE:FREQ=DAILY;COUNT=3\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20260602T100000Z\r\nSTATUS:CANCELLED\r\nDTSTART:20260602T100000Z\r\nEND:VEVENT\r\n";
        assert_eq!(
            starts(events, "2026-06-01 00:00"),
            ["06-01 10:00", "06-03 10:00"]
        );
    }

    #[test]
    fn a_zone_west_of_utc_changes_its_clocks_too() {
        let events = "BEGIN:VTIMEZONE\r\nTZID:America/New_York\r\nBEGIN:DAYLIGHT\r\nTZOFFSETFROM:-0500\r\nTZOFFSETTO:-0400\r\nDTSTART:20070311T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=2SU\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:-0400\r\nTZOFFSETTO:-0500\r\nDTSTART:20071104T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=America/New_York:20260302T090000\r\nRRULE:FREQ=WEEKLY;COUNT=2\r\nEND:VEVENT\r\n";
        assert_eq!(
            starts(events, "2026-03-01 00:00"),
            ["03-02 14:00", "03-09 13:00"]
        );
    }

    #[test]
    fn whole_days_begin_at_midnight_here_and_can_be_left_out() {
        let event = "BEGIN:VEVENT\r\nUID:a\r\nDTSTART;VALUE=DATE:20260601\r\nDTEND;VALUE=DATE:20260602\r\nRRULE:FREQ=DAILY;COUNT=3\r\nEXDATE;VALUE=DATE:20260602\r\nEND:VEVENT\r\n";
        let rows = parse(&calendar(event), at("2026-05-30 00:00")).unwrap();
        let days: Vec<_> = rows
            .iter()
            .map(|row| {
                let start = DateTime::from_timestamp(row.1.parse().unwrap(), 0).unwrap();
                let start = start.with_timezone(&Local);
                let whole = row.2.split('|').nth(1) == Some("1");
                (start.format("%m-%d %H:%M").to_string(), whole)
            })
            .collect();
        let expected = ["06-01 00:00", "06-03 00:00"].map(|day| (day.to_owned(), true));
        assert_eq!(days, expected);
    }
}
