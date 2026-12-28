//! Made-up days, for pictures and tests.
use super::*;
use chrono::NaiveTime;

const EDITOR: &str = "Code editor";
const MODEL: &str = "Blender";
const WEB: &str = "Browser";
const GAME: &str = "Space Racer";

/// The hours and minutes at which something began and ended.
type Part = ([u32; 2], [u32; 2], &'static str);

const TODAY: [Part; 7] = [
    ([9, 0], [10, 28], EDITOR),
    ([10, 28], [10, 50], WEB),
    ([10, 50], [12, 15], EDITOR),
    ([13, 0], [13, 43], WEB),
    ([13, 43], [15, 28], MODEL),
    ([16, 5], [16, 50], GAME),
    ([16, 50], [16, 55], WEB),
];

const YESTERDAY: [Part; 5] = [
    ([8, 40], [11, 30], EDITOR),
    ([11, 30], [12, 5], WEB),
    ([13, 10], [13, 40], EDITOR),
    ([13, 40], [14, 45], MODEL),
    ([19, 30], [20, 50], GAME),
];

fn fill(day: &mut Day, parts: &[Part]) {
    for (from, to, program) in parts {
        let at = |[hours, minutes]: &[u32; 2]| (hours * 60 + minutes) as usize;
        for minute in at(from)..at(to) {
            day.add(program, minute, 60)
        }
    }
}

impl Time {
    /// An afternoon with some programs, at a time that stands still.
    pub fn sample() -> Self {
        let mut time = Self::empty();
        let (today, yesterday) = (time.date(0), time.date(1));
        fill(time.kept.day_mut(yesterday), &YESTERDAY);
        time.kept.paint();
        fill(time.kept.day_mut(today), &TODAY);
        time.kept.paint();
        time
    }

    /// The same moment, but nothing was counted so far.
    pub fn empty() -> Self {
        let five = NaiveTime::from_hms_opt(16, 55, 0).unwrap_or_default();
        let now = Local::now();
        Self {
            fixed: Some(now.with_time(five).single().unwrap_or(now)),
            ..Self::default()
        }
    }

    /// A long day with many programs, some of them with names that need a lot of room.
    pub fn long() -> Self {
        let mut time = Self::sample();
        let today = time.date(0);
        let day = time.kept.day_mut(today);
        let names = [
            "Visual Studio Community 2026 Preview",
            "Mail",
            "Notes",
            "Calculator with a rather long name",
            "Photos",
            "Music",
            "Terminal",
            "Maps",
        ];
        for minute in 5..MINUTES - 10 {
            // They take turns, so that many blocks are short.
            let name = names[minute / 7 * 5 % names.len()];
            if minute / 7 % 3 != 0 {
                day.add(name, minute, 60)
            }
        }
        time.kept.paint();
        let late = NaiveTime::from_hms_opt(23, 50, 0).unwrap_or_default();
        time.fixed = time.fixed.and_then(|now| now.with_time(late).single());
        time
    }

    /// A system that does not tell which program is in front.
    pub fn unknown() -> Self {
        Self {
            missing: true,
            ..Self::empty()
        }
    }
}
